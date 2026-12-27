#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod analysis;
mod balance;
mod dsp;
mod ffmpeg;
mod format;
mod i18n;
#[cfg(test)]
mod i18n_scan;
mod logs;
mod pipeline;
mod report;
mod separate;
mod settings;
mod stft;
mod thumbs;
mod tracks;
mod tracks_ui;
mod ui;
mod work;

/// Version from the VERSION file (bumped by build-deb.sh).
/// Version: the VERSION file, or BOOST_VOICES_VERSION at build time (the
/// packaging scripts set it to the version being built).
pub fn version() -> &'static str {
    match option_env!("BOOST_VOICES_VERSION") {
        Some(v) if !v.is_empty() => v,
        _ => include_str!("../../VERSION").trim(),
    }
}

use anyhow::{Result, anyhow, bail};
use i18n::{t, tf};
pub use pipeline::Progress;
use std::path::PathBuf;
use std::sync::OnceLock;

pub fn hms(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    format!("{}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60)
}

/// Folders where the program's files may be: next to the executable, inside
/// an AppImage ($APPDIR/share/boost-voices) and the .deb layout.
pub fn resource_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(d) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.to_path_buf()))
    {
        v.push(d.clone());
        v.push(d.join("lib"));
    }
    if let Some(a) = std::env::var_os("APPDIR") {
        let a = PathBuf::from(a);
        v.push(a.join("share/boost-voices"));
        v.push(a.join("share/boost-voices/lib"));
    }
    if !cfg!(windows) {
        v.push(PathBuf::from("/usr/lib/boost-voices"));
        v.push(PathBuf::from("/usr/share/boost-voices"));
    }
    v
}

/// Finds the ONNX Runtime library (next to the program, or ORT_DYLIB_PATH).
pub fn ort_library() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("ORT_DYLIB_PATH") {
        return Some(PathBuf::from(p));
    }
    let names: &[&str] = if cfg!(windows) {
        &["onnxruntime.dll"]
    } else {
        &["libonnxruntime.so"]
    };
    for d in resource_dirs() {
        for n in names {
            if d.join(n).exists() {
                return Some(d.join(n));
            }
        }
        if !cfg!(windows) {
            if let Ok(rd) = std::fs::read_dir(&d) {
                for e in rd.flatten() {
                    let name = e.file_name().to_string_lossy().to_string();
                    if name.starts_with("libonnxruntime.so") {
                        return Some(e.path());
                    }
                }
            }
        }
    }
    None
}

pub fn ensure_ort() -> Result<()> {
    static INIT: OnceLock<Result<(), String>> = OnceLock::new();
    INIT.get_or_init(|| {
        let lib = ort_library()
            .ok_or_else(|| t("ONNX Runtime library not found next to the program").to_string())?;
        separate::ort_init(&lib).map_err(|e| e.to_string())
    })
    .clone()
    .map_err(|e| anyhow!(e))
}

/// "audio:2=English": which track (`new` for the track with the boosted
/// voices), and what to give it.
fn track_value(text: &str) -> Result<(tracks::Kind, usize, String)> {
    let wrong = || anyhow!(tf("unknown argument: {arg}", &[("arg", &text)]));
    let (track, value) = text.split_once('=').ok_or_else(wrong)?;
    let (kind, number) = track.split_once(':').unwrap_or((track, "1"));
    let kind = match kind {
        "new" => tracks::Kind::New,
        "video" => tracks::Kind::Video,
        "audio" => tracks::Kind::Audio,
        "subtitle" => tracks::Kind::Subtitle,
        _ => return Err(wrong()),
    };
    let number: usize = number.parse().map_err(|_| wrong())?;
    let index = number.checked_sub(1).ok_or_else(wrong)?;
    Ok((kind, index, value.to_string()))
}

fn cli(args: Vec<String>) -> Result<()> {
    let mut input = None;
    let mut out = None;
    let mut track: Option<usize> = None;
    let mut preview: Option<f64> = None;
    let mut excerpt: Option<f64> = None;
    let mut format: Option<format::FileFormat> = None;
    let mut edits: Vec<tracks::Edit> = Vec::new();
    let mut auto = false;
    let mut set = settings::Settings::default();
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        let mut val = || {
            it.next()
                .ok_or_else(|| anyhow!(tf("missing value after {arg}", &[("arg", &a)])))
        };
        match a.as_str() {
            "--out" => out = Some(PathBuf::from(val()?)),
            "--track" => track = Some(val()?.parse::<usize>()?.saturating_sub(1)),
            "--model" => set.model_path = PathBuf::from(val()?),
            "--work" => set.work_dir = PathBuf::from(val()?),
            "--ambiance" => set.ambiance_db = val()?.parse()?,
            "--auto" => auto = true,
            "--raise-quiet" => set.raise_quiet = val()?.parse()?,
            "--lower-loud" => set.lower_loud = val()?.parse()?,
            "--overlap" => set.overlap = val()?.parse()?,
            "--cpu" => set.use_gpu = false,
            "--precision" => {
                set.precision = match val()?.as_str() {
                    "auto" => settings::Precision::Auto,
                    "fp32" => settings::Precision::Fp32,
                    "fp16" => settings::Precision::Fp16,
                    "fp16-gru32" => settings::Precision::Fp16Gru32,
                    v => bail!(tf("unknown argument: {arg}", &[("arg", &v)])),
                }
            }
            "--format" => {
                let v = val()?;
                format = Some(
                    format::FileFormat::from_extension(&v)
                        .ok_or_else(|| anyhow!(tf("unknown argument: {arg}", &[("arg", &v)])))?,
                );
            }
            "--channels" => {
                set.channels = match val()?.as_str() {
                    "source" => settings::Channels::Source,
                    "stereo" => settings::Channels::Stereo,
                    "5.1" => settings::Channels::C51,
                    "7.1" => settings::Channels::C71,
                    v => bail!(tf("unknown argument: {arg}", &[("arg", &v)])),
                }
            }
            "--codec" => {
                set.codec = match val()?.as_str() {
                    "ac3" => settings::Codec::Ac3,
                    "eac3" => settings::Codec::Eac3,
                    "flac" => settings::Codec::Flac,
                    c => bail!(tf("unknown codec: {c}", &[("c", &c)])),
                }
            }
            "--bitrate" => {
                set.bitrate = match val()?.as_str() {
                    "source" => settings::Bitrate::Source,
                    "640" => settings::Bitrate::K640,
                    "448" => settings::Bitrate::K448,
                    v => bail!(tf("unknown argument: {arg}", &[("arg", &v)])),
                }
            }
            "--subtitles" => {
                (set.forced_subtitles, set.keep_other_subtitles) = match val()?.as_str() {
                    "forced" => (true, true),
                    "forced-only" => (true, false),
                    "unchanged" => (false, true),
                    v => bail!(tf("unknown argument: {arg}", &[("arg", &v)])),
                }
            }
            "--track-name" => {
                let (kind, index, name) = track_value(&val()?)?;
                edits.push(tracks::Edit {
                    kind,
                    index,
                    name: Some(name),
                    language: None,
                });
            }
            "--track-language" => {
                let (kind, index, code) = track_value(&val()?)?;
                edits.push(tracks::Edit {
                    kind,
                    index,
                    name: None,
                    language: Some(code),
                });
            }
            "--preview" => preview = Some(val()?.parse()?),
            "--export-excerpt" => excerpt = Some(val()?.parse()?),
            "--excerpt-length" => set.excerpt_seconds = val()?.parse()?,
            "--language" => {
                val()?;
            }
            _ if input.is_none() => input = Some(PathBuf::from(a)),
            _ => bail!(tf("unknown argument: {arg}", &[("arg", &a)])),
        }
    }
    let input = input.ok_or_else(|| anyhow!(t("usage: boost-voices --cli FILE [--out OUTPUT] [--track N] [--format mkv|mp4|mov|mka|flac|wav|m4a|ogg|mp3] [--channels source|stereo|5.1|7.1] [--auto] [--ambiance dB] [--raise-quiet PERCENT] [--lower-loud PERCENT] [--overlap 4|2] [--codec ac3|eac3|flac] [--bitrate source|640|448] [--subtitles forced|forced-only|unchanged] [--track-name TRACK=NAME] [--track-language TRACK=CODE] [--cpu] [--precision auto|fp32|fp16|fp16-gru32] [--preview SECONDS] [--export-excerpt SECONDS] [--excerpt-length SECONDS] [--language en|fr|de|es]")))?;
    ffmpeg::check_tools()?;
    let info = ffmpeg::probe(&input)?;
    for a in &info.audio {
        eprintln!("{}", a.describe());
    }
    let stream = match track {
        Some(t) => info
            .audio
            .get(t)
            .cloned()
            .ok_or_else(|| anyhow!(tf("track {n} does not exist", &[("n", &(t + 1))])))?,
        None => info
            .best_track()
            .and_then(|i| info.audio.get(i))
            .cloned()
            .ok_or_else(|| anyhow!(t("no 7.1, 5.1, stereo or mono track in this file")))?,
    };
    let mut output = out.unwrap_or_else(|| pipeline::default_output(&input, info.has_video, &set));
    if let Some(f) = format {
        output = f.apply_to(&output);
    }
    let mut job = pipeline::Job {
        input,
        info,
        stream,
        output,
        settings: set,
        tracks: Vec::new(),
    };
    let rows = tracks::rows(&job, i18n::language());
    for e in edits {
        if !rows.iter().any(|r| r.kind == e.kind && r.index == e.index) {
            bail!(tf("track {n} does not exist", &[("n", &(e.index + 1))]));
        }
        let same = |o: &&mut tracks::Edit| o.kind == e.kind && o.index == e.index;
        match job.tracks.iter_mut().find(same) {
            Some(o) => {
                o.name = e.name.or(o.name.take());
                o.language = e.language.or(o.language.take());
            }
            None => job.tracks.push(e),
        }
    }
    let progress = Progress::default();
    eprintln!(
        "{}",
        tf("Work folder: {dir}", &[("dir", &job.work_dir().display())])
    );
    // An excerpt needs only its own stretch of the film to be separated.
    let whole = preview.is_none() && excerpt.is_none();
    let len = job.settings.excerpt_seconds as f64;
    let _in_use = work::hold(&job);
    if auto {
        ensure_ort()?;
        let found = pipeline::analyse(&job, &progress)?;
        let suggested = analysis::suggest(&found, &job.settings);
        eprintln!(
            "\n{}\n",
            analysis::explain(&found, &job.settings, suggested.as_ref())
        );
        job.settings = suggested.unwrap_or(job.settings);
    }
    if whole {
        pipeline::check_format(&job)?;
        pipeline::extract_centre(&job, &progress)?;
    }
    ensure_ort()?;
    if whole {
        pipeline::separate(&job, &progress)?;
    }
    if let Some(t0) = preview {
        let (a, b) = pipeline::preview(&job, t0, len, &progress)?;
        eprintln!(
            "\n{}",
            tf(
                "Excerpts: {a} and {b}",
                &[("a", &a.display()), ("b", &b.display())]
            )
        );
    } else {
        let out = match excerpt {
            Some(t0) => pipeline::export_excerpt(&job, t0, len, &progress)?,
            None => pipeline::export(&job, &progress)?,
        };
        eprintln!("\n{}", tf("Finished: {file}", &[("file", &out.display())]));
    }
    Ok(())
}

mod envfix {
    pub fn verbose() {
        if std::env::var_os("BOOST_VOICES_VERBOSE").is_none() {
            // SAFETY: called at start-up of the command-line mode, before any thread is spawned.
            unsafe { std::env::set_var("BOOST_VOICES_VERBOSE", "1") };
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("boost-voices {}", version());
        return;
    }
    let cli_mode = args.first().map(|a| a == "--cli").unwrap_or(false);
    // Language: --language, else the Preferences, else the system language.
    let lang_arg = args
        .iter()
        .position(|a| a == "--language")
        .and_then(|i| args.get(i + 1).cloned());
    let pref = lang_arg.unwrap_or_else(|| {
        if cli_mode {
            "system".into()
        } else {
            settings::Settings::load().language
        }
    });
    let (language, unsupported) = i18n::init(&pref);
    if pref != "system" {
        // GTK writes some texts itself (the file chooser): in the language
        // chosen too, not in that of the system. No thread is running yet.
        unsafe { std::env::set_var("LANGUAGE", language) };
    }
    if cli_mode {
        envfix::verbose();
        if let Err(e) = cli(args[1..].to_vec()) {
            eprintln!("\n{} {e:#}", t("ERROR:"));
            std::process::exit(1);
        }
        return;
    }
    // Film given on the command line (or by "Open with" in the file manager).
    let mut film = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--language" {
            it.next();
        } else if !a.starts_with("--") && film.is_none() {
            film = Some(std::path::PathBuf::from(a));
        }
    }
    if let Err(e) = ui::run(film, unsupported) {
        eprintln!("{} {e:#}", t("ERROR:"));
        std::process::exit(1);
    }
}
