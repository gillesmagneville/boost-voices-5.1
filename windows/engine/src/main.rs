// SPDX-License-Identifier: GPL-3.0-only
//! Engine of Boost voices 5.1 for Windows.
//!
//! The window (app/, C# WinUI 3) never processes sound itself: it starts this
//! program for each task and reads what it writes on its standard output, one
//! JSON event per line (see `events.rs` and the commands below). The audio
//! processing (`pipeline.rs`, `separate.rs`, `dsp.rs`, `stft.rs`,
//! `ffmpeg.rs`, `tracks.rs`, `work.rs`, `report.rs`, `analysis.rs`) is the same code as in linux/src (Linux version): a change there
//! must be carried over here, and the other way round.
//!
//! Commands:
//!
//! ```text
//! boost-voices-engine --version
//! boost-voices-engine info     [--language L]
//! boost-voices-engine strings  --language L
//! boost-voices-engine probe    FILM [--language L]
//! boost-voices-engine tracks   FILM --track N [--out FILE] [--settings FILE] [--track-edits FILE] [--language L]
//! boost-voices-engine analyse  FILM --track N [--settings FILE] [--language L]
//! boost-voices-engine preview  FILM --track N --start SECONDS [--settings FILE] [--language L]
//! boost-voices-engine export-excerpt FILM --track N --start SECONDS [--out FILE] [--settings FILE] [--track-edits FILE] [--language L]
//! boost-voices-engine export   FILM --track N [--out FILE] [--settings FILE] [--track-edits FILE] [--language L]
//! boost-voices-engine clean    FILM [--language L]
//! boost-voices-engine work-files       [--language L]
//! boost-voices-engine clean-work-files --dir FOLDER... [--language L]
//! ```
//!
//! Without `--language`, the language is the one saved in the Preferences; when
//! that is "system", the one given by `--system-language L` (the window always
//! gives it, since Windows does not put it in the environment).
//!
//! Once `export` has begun on a film, the settings it began with
//! are used whatever `--settings` says, until its work files are cleaned up
//! (see `work.rs`); `probe` gives them to the window.
//!
//! `tracks` lists the tracks of the output file with their names and
//! languages; `--track-edits` is a JSON file with those the user changed (a
//! list of `tracks::Edit`). Without it, those of the last processing of the
//! film are used: `probe` gives them to the window too.
//!
//! `analyse` changes no setting: it answers with those it suggests and the text
//! that explains them (see `analysis.rs`); the window asks the user.
//!
//! The length of the excerpt is a setting (`excerpt_seconds`); `--out` is the
//! output file of the whole film, the excerpt goes in the same folder.
//!
//! While `analyse`, `preview`, `export-excerpt` or `export` run, a question may be asked
//! (`{"event":"question",...}`, e.g. the separation would run on the
//! processor): the window answers with a line `yes` or `no` on the standard
//! input of the engine.

mod analysis;
mod balance;
mod dsp;
mod events;
mod ffmpeg;
mod format;
mod i18n;
#[cfg(test)]
mod i18n_scan;
mod pipeline;
mod report;
mod separate;
mod settings;
mod stft;
mod tracks;
mod work;

use anyhow::{Context, Result, anyhow, bail};
use i18n::{t, tf};
pub use pipeline::Progress;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The version of the VERSION file at the root of the repository.
pub fn version() -> &'static str {
    match option_env!("BOOST_VOICES_VERSION") {
        Some(v) if !v.is_empty() => v,
        _ => include_str!("../../../VERSION").trim(),
    }
}

pub fn hms(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    format!("{}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60)
}

/// Folders where the files shipped with the engine are looked for: its own
/// folder (`engine\` of the installation: ffmpeg, ONNX Runtime, the model),
/// then its `lib` subfolder.
pub fn resource_dirs() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(d) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.to_path_buf()))
    {
        v.push(d.clone());
        v.push(d.join("lib"));
    }
    v
}

/// Finds the ONNX Runtime library (next to the engine, or ORT_DYLIB_PATH).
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

/// Options shared by the commands.
#[derive(Default)]
struct Options {
    film: Option<PathBuf>,
    track: Option<usize>,
    out: Option<PathBuf>,
    start: f64,
    settings: Option<PathBuf>,
    /// Replaces the setting for this run (answer to `bitrate_questions`).
    bitrate: Option<settings::Bitrate>,
    /// JSON file with the names and languages of tracks that were changed.
    track_edits: Option<PathBuf>,
    /// Folders of work files to delete (`clean-work-files`).
    dirs: Vec<PathBuf>,
}

fn parse_options(args: &[String]) -> Result<Options> {
    let mut o = Options::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut val = || {
            it.next()
                .cloned()
                .ok_or_else(|| anyhow!(tf("missing value after {arg}", &[("arg", &a)])))
        };
        match a.as_str() {
            "--track" => o.track = Some(val()?.parse::<usize>()?.saturating_sub(1)),
            "--out" => o.out = Some(PathBuf::from(val()?)),
            "--dir" => o.dirs.push(PathBuf::from(val()?)),
            "--start" => o.start = val()?.parse()?,
            "--bitrate" => {
                o.bitrate = Some(match val()?.as_str() {
                    "source" => settings::Bitrate::Source,
                    "640" => settings::Bitrate::K640,
                    "448" => settings::Bitrate::K448,
                    v => bail!(tf("unknown argument: {arg}", &[("arg", &v)])),
                })
            }
            "--track-edits" => o.track_edits = Some(PathBuf::from(val()?)),
            "--settings" => o.settings = Some(PathBuf::from(val()?)),
            // Read in `main`, before anything else.
            "--language" | "--system-language" => {
                val()?;
            }
            _ if o.film.is_none() && !a.starts_with("--") => o.film = Some(PathBuf::from(a)),
            _ => bail!(tf("unknown argument: {arg}", &[("arg", &a)])),
        }
    }
    Ok(o)
}

/// The settings of a run: the file given by the window, else the saved ones.
fn load_settings(path: Option<&Path>) -> Result<settings::Settings> {
    let mut set = match path {
        Some(p) => {
            let text = std::fs::read_to_string(p)
                .with_context(|| tf("cannot read {file}", &[("file", &p.display())]))?;
            serde_json::from_str::<settings::Settings>(&text)
                .with_context(|| tf("cannot read {file}", &[("file", &p.display())]))?
        }
        None => settings::Settings::load(),
    };
    set.use_supplied_model(settings::default_model_path());
    if set.work_dir.as_os_str().is_empty() {
        set.work_dir = settings::default_work_dir();
    }
    Ok(set)
}

fn job_for(o: &Options) -> Result<pipeline::Job> {
    let input = o
        .film
        .clone()
        .ok_or_else(|| anyhow!(t("Choose the file to process")))?;
    ffmpeg::check_tools()?;
    let info = ffmpeg::probe(&input)?;
    let stream = match o.track {
        Some(n) => info
            .audio
            .get(n)
            .cloned()
            .ok_or_else(|| anyhow!(tf("track {n} does not exist", &[("n", &(n + 1))])))?,
        None => info
            .best_track()
            .and_then(|i| info.audio.get(i))
            .cloned()
            .ok_or_else(|| anyhow!(t("no 7.1, 5.1, stereo or mono track in this file")))?,
    };
    if !stream.usable() {
        bail!(t(
            "This track cannot be used: choose a 7.1, 5.1, stereo or mono track."
        ));
    }
    let settings = load_settings(o.settings.as_deref())?;
    let output = o
        .out
        .clone()
        .unwrap_or_else(|| pipeline::default_output(&input, info.has_video, &settings));
    let mut job = pipeline::Job {
        input,
        info,
        stream,
        output,
        settings,
        tracks: Vec::new(),
    };
    job.tracks = match &o.track_edits {
        Some(file) => std::fs::read_to_string(file)
            .map_err(anyhow::Error::from)
            .and_then(|text| Ok(serde_json::from_str(&text)?))
            .with_context(|| tf("cannot read {file}", &[("file", &file.display())]))?,
        None => work::track_edits(&job.work_dir()),
    };
    if let Some(locked) = work::remembered(&job.work_dir(), &job.settings) {
        job.settings = locked;
    }
    if let Some(b) = o.bitrate {
        job.settings.bitrate = b;
    }
    Ok(job)
}

fn format_labels(formats: &[format::FileFormat]) -> serde_json::Value {
    formats
        .iter()
        .map(|f| json!({"extension": f.extension(), "label": f.label()}))
        .collect()
}

fn info() -> Result<()> {
    let defaults = settings::Settings::default();
    let current = load_settings(None)?;
    events::emit(json!({
        "event": "info",
        "version": version(),
        "language": i18n::language(),
        "settings_file": settings::settings_file(),
        "settings": current,
        "defaults": defaults,
        // The user's own defaults (null while none are saved) and the file
        // where the window writes them.
        "user_defaults": settings::Settings::user_defaults(),
        "user_defaults_file": settings::user_defaults_file(),
        "channels": settings::channel_names(),
        "codecs": settings::Codec::ALL.iter().map(|c| c.label()).collect::<Vec<_>>(),
        "bitrates": settings::Bitrate::ALL.iter().map(|b| b.label()).collect::<Vec<_>>(),
        "channel_choices": settings::Channels::ALL.iter().map(|c| c.label()).collect::<Vec<_>>(),
        // By extension, the formats offered for a film and for a sound file.
        "video_formats": format_labels(format::FileFormat::choices(true)),
        "sound_formats": format_labels(format::FileFormat::choices(false)),
        // Said when 7.1 decides the audio format.
        "channels_note": format::channels_note(None, 8),
        // By number of channels of the new track.
        "default_track_titles": json!({
            "1": settings::Settings::default_title(1),
            "2": settings::Settings::default_title(2),
            "6": settings::Settings::default_title(6),
            "8": settings::Settings::default_title(8),
        }),
        // Said in the log when a saved model path is not used (null otherwise).
        "model_note": current.ignored_model_note(),
        // Shown read-only in the advanced settings.
        "model": current.model_path,
        "model_found": current.model_path.exists(),
        // Where the window writes the logs the user chooses to save.
        "logs_folder": settings::logs_folder(),
        // Calculation precision (☰ → Preferences): ids as saved in the
        // settings, their labels, and the last speed test.
        "precision_ids": settings::Precision::ALL.iter().map(|p| format!("{p:?}")).collect::<Vec<_>>(),
        "precisions": settings::Precision::ALL.iter().map(|p| p.label()).collect::<Vec<_>>(),
        "speed_test_file": settings::speed_test_file(),
        "speed_test": settings::speed_test_file()
            .and_then(|f| std::fs::read_to_string(f).ok())
            .and_then(|c| {
                let l: Vec<&str> = c.lines().collect();
                (l.len() >= 3).then(|| tf(
                    "Last speed test: {list}. Kept: {precision}.",
                    &[("list", &l[2]), ("precision", &l[1])],
                ))
            }),
        "onnxruntime_found": ort_library().is_some(),
    }));
    Ok(())
}

fn probe(o: &Options) -> Result<()> {
    let input = o
        .film
        .clone()
        .ok_or_else(|| anyhow!(t("Choose the file to process")))?;
    ffmpeg::check_tools()?;
    let info = ffmpeg::probe(&input)?;
    // The first 5.1 track, else stereo, else mono.
    let first_usable = info.best_track();
    // What the work folder keeps of each track.
    let settings = load_settings(None)?;
    let dirs: Vec<PathBuf> = info
        .audio
        .iter()
        .map(|a| {
            pipeline::Job {
                input: input.clone(),
                info: info.clone(),
                stream: a.clone(),
                output: PathBuf::new(),
                settings: settings.clone(),
                tracks: Vec::new(),
            }
            .work_dir()
        })
        .collect();
    // Whether the separation of the first usable track is already done.
    let prepared = first_usable.is_some_and(|i| work::separated(&dirs[i]));
    events::emit(json!({
        "event": "probe",
        "duration": info.duration,
        "duration_text": hms(info.duration),
        "has_video": info.has_video,
        // The forced subtitles in the language of the window, if any, and
        // what to say next to the choices about the subtitles.
        "forced_subtitles": info.forced_subtitles(i18n::language()).is_some(),
        "subtitles_note": info.subtitles_note(i18n::language()),
        // By extension, what each format does not keep of this film.
        "format_notes": format::FileFormat::VIDEO
            .iter()
            .chain(&format::FileFormat::SOUND)
            .map(|f| (f.extension().to_string(), json!(f.notes(&info))))
            .collect::<serde_json::Map<_, _>>(),
        "tracks": info.audio.iter().zip(&dirs).map(|(a, dir)| json!({
            "index": a.audio_index,
            "description": a.describe(),
            "usable": a.usable(),
            "channels": a.channels,
            // The settings its processing began with: the window locks its
            // own on them until the clean-up (null: not begun).
            "locked_settings": work::remembered(dir, &settings),
            // The names and languages of tracks changed when it was last
            // processed: not locked.
            "track_edits": work::track_edits(dir),
            // Shown when the track is chosen: a 5.1 track is built from it.
            "note": match a.channels {
                1 => t("Mono track: for a 5.1 or 7.1 output, the missing channels will be built from it."),
                2 => t("Stereo track: for a 5.1 or 7.1 output, the missing channels will be built from it."),
                _ => "",
            },
            // By codec, what to ask before an export at the bit rate of the
            // track when it is too high (null: nothing to ask).
            "bitrate_questions": settings::Codec::ALL.iter().map(|&codec| {
                settings::Settings { codec, bitrate: settings::Bitrate::Source, ..Default::default() }
                    .bitrate_question(a)
            }).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "first_usable": first_usable,
        "default_output": pipeline::default_output(&input, info.has_video, &settings),
        "prepared": prepared,
    }));
    Ok(())
}

/// The tracks of the output file, for the window that changes their names.
fn tracks(o: &Options) -> Result<()> {
    let job = job_for(o)?;
    let format = format::FileFormat::of(&job.output);
    let rows = tracks::rows(&job, i18n::language());
    events::emit(json!({
        "event": "tracks",
        "editable": tracks::editable(format),
        "note": tracks::format_note(format),
        "languages": tracks::languages(&rows)
            .iter()
            .map(|(code, label)| json!({"code": code, "label": label}))
            .collect::<Vec<_>>(),
        "tracks": rows,
    }));
    Ok(())
}

/// analyse, preview, export and export-excerpt: the work runs on a thread while this one
/// reports its progress as events.
fn run_task(command: &str, o: &Options) -> Result<()> {
    let job = job_for(o)?;
    let progress = Progress::default();
    progress.state.lock().unwrap().interactive = true;
    events::listen_for_answers(&progress);
    let worker_progress = progress.clone();
    let command = command.to_string();
    let start = o.start;
    let worker = std::thread::spawn(move || -> Result<serde_json::Value> {
        let p = &worker_progress;
        // A quick listen separates only its excerpt when the whole film is
        // not separated yet (see `pipeline::preview`).
        let full = command == "export";
        let _in_use = work::hold(&job);
        let action = match command.as_str() {
            "analyse" => t("Analyse and adjust"),
            "preview" => t("Listen to the excerpt"),
            "export-excerpt" => t("Export the excerpt"),
            _ => t("Start the export"),
        };
        let excerpt = matches!(command.as_str(), "preview" | "export-excerpt").then_some(start);
        report::log_start(&job, action, excerpt, p);
        p.log(&tf(
            "Work folder: {dir}",
            &[("dir", &job.work_dir().display())],
        ));
        let len = job.settings.excerpt_seconds as f64;
        if full {
            pipeline::check_format(&job)?;
            pipeline::extract_centre(&job, p)?;
        }
        ensure_ort()?;
        if full {
            pipeline::separate(&job, p)?;
        }
        match command.as_str() {
            "analyse" => {
                let found = pipeline::analyse(&job, p)?;
                let suggested = analysis::suggest(&found, &job.settings);
                let text = analysis::explain(&found, &job.settings, suggested.as_ref());
                p.log(&text);
                // Nothing to choose when nothing changes.
                let suggested = suggested.filter(|s| *s != job.settings);
                Ok(json!({"event": "analysis", "text": text, "settings": suggested}))
            }
            "preview" => {
                let (a, b) = pipeline::preview(&job, start, len, p)?;
                Ok(json!({"event": "preview", "original": a, "processed": b}))
            }
            "export-excerpt" => {
                let output = pipeline::export_excerpt(&job, start, len, p)?;
                Ok(json!({"event": "done", "output": output}))
            }
            // The file really written: it can differ from the one chosen
            // when its folder cannot be written to.
            _ => {
                let output = pipeline::export(&job, p)?;
                Ok(json!({"event": "done", "output": output}))
            }
        }
    });
    let result = events::pump(&progress, worker);
    match result {
        Ok(event) => {
            events::emit(event);
            Ok(())
        }
        Err(e) => Err(e),
    }
}

fn clean(o: &Options) -> Result<()> {
    let job = job_for(o)?;
    pipeline::clean(&job)?;
    events::emit(json!({"event": "done"}));
    Ok(())
}

/// The films that still have files in the work folder, for the window to
/// offer their clean-up, when it closes or at any time.
fn work_files() -> Result<()> {
    let films = work::list(&work::folders(&load_settings(None)?));
    events::emit(json!({
        "event": "work_files",
        "total": work::total(&films),
        "films": films.iter().map(|f| json!({
            "dir": f.dir,
            "description": f.describe(),
            "finished": f.finished(),
            "in_use": f.in_use,
        })).collect::<Vec<_>>(),
    }));
    Ok(())
}

fn clean_work_files(o: &Options) -> Result<()> {
    work::clean(&work::folders(&load_settings(None)?), &o.dirs)?;
    events::emit(json!({"event": "done"}));
    Ok(())
}

fn strings() {
    events::emit(json!({
        "event": "strings",
        "language": i18n::language(),
        "strings": i18n::table(),
    }));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("boost-voices-engine {}", version());
        return;
    }
    let value_of = |option: &str| {
        args.iter()
            .position(|a| a == option)
            .and_then(|i| args.get(i + 1).cloned())
    };
    // Without `--language`: the choice saved in the Preferences, so that no
    // command answers in English to a window in another language.
    let lang = value_of("--language").unwrap_or_else(|| settings::Settings::load().language);
    i18n::init(&lang, value_of("--system-language").as_deref());
    let Some(command) = args.first().cloned() else {
        eprintln!(
            "usage: boost-voices-engine info|strings|probe|tracks|analyse|preview|export|export-excerpt|clean|work-files|clean-work-files ..."
        );
        std::process::exit(2);
    };
    let rest = &args[1..];
    let result = (|| -> Result<()> {
        let o = parse_options(rest)?;
        match command.as_str() {
            "info" => info(),
            "strings" => {
                strings();
                Ok(())
            }
            "probe" => probe(&o),
            "tracks" => tracks(&o),
            "analyse" | "preview" | "export" | "export-excerpt" => run_task(&command, &o),
            "clean" => clean(&o),
            "work-files" => work_files(),
            "clean-work-files" => clean_work_files(&o),
            c => bail!(tf("unknown argument: {arg}", &[("arg", &c)])),
        }
    })();
    if let Err(e) = result {
        events::emit(json!({"event": "error", "message": format!("{e:#}")}));
        std::process::exit(1);
    }
}
