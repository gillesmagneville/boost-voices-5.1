//! Locating and driving ffmpeg / ffprobe / ffplay.

use crate::Progress;
use crate::i18n::{t, tf};
use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

/// Finds a tool next to the executable first, then in the PATH.
pub fn tool(name: &str) -> PathBuf {
    let exe = if cfg!(windows) {
        format!("{name}.exe")
    } else {
        name.to_string()
    };
    for dir in crate::resource_dirs() {
        for d in [dir.clone(), dir.join("ffmpeg"), dir.join("bin")] {
            let p = d.join(&exe);
            if p.is_file() && d != Path::new("/usr/lib/boost-voices") {
                return p;
            }
        }
    }
    PathBuf::from(exe)
}

pub fn command(name: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(tool(name));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

pub fn check_tools() -> Result<()> {
    for t in ["ffmpeg", "ffprobe"] {
        let ok = command(t)
            .arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        if !matches!(ok, Ok(s) if s.success()) {
            bail!(tf(
                "{tool} not found: put {tool} next to the program or install ffmpeg",
                &[("tool", &t)]
            ));
        }
    }
    Ok(())
}

#[derive(Clone, Debug, Default)]
pub struct AudioStream {
    /// Index among the audio streams (for -map 0:a:N).
    pub audio_index: usize,
    pub codec: String,
    pub channels: u32,
    pub layout: String,
    pub sample_rate: u32,
    /// In bits per second, 0 when the film does not tell.
    pub bit_rate: u64,
    pub language: String,
    pub title: String,
}

impl AudioStream {
    pub fn describe(&self) -> String {
        let mut s = tf(
            "Track {n}: {codec} {layout} ({ch} channels, {sr} Hz)",
            &[
                ("n", &(self.audio_index + 1)),
                ("codec", &self.codec),
                ("layout", &self.layout),
                ("ch", &self.channels),
                ("sr", &self.sample_rate),
            ],
        );
        if !self.language.is_empty() {
            s += &format!(" [{}]", self.language);
        }
        if !self.title.is_empty() {
            s += &format!(" “{}”", self.title);
        }
        s
    }
    /// 5.1, 7.1, or stereo / mono, from which a 5.1 track is built. In the
    /// other layouts of 8 channels, the last ones are not at the sides.
    pub fn usable(&self) -> bool {
        matches!(self.channels, 1 | 2 | 6)
            || (self.channels == 8 && ["7.1", ""].contains(&self.layout.as_str()))
    }
    /// Channels while the processing runs: those of the track, or the 5.1
    /// built from it.
    pub fn work_channels(&self) -> usize {
        if self.channels == 8 { 8 } else { 6 }
    }
    /// Stereo or mono: the 5.1 track is built from it (upmix).
    pub fn is_upmix(&self) -> bool {
        matches!(self.channels, 1 | 2)
    }
    /// ffmpeg name of the layout of a new track of `channels` channels: for
    /// 5.1, that of a 5.1 source (its rears can be at the back or the sides).
    pub fn out_layout(&self, channels: u32) -> String {
        match channels {
            1 => "mono".into(),
            2 => "stereo".into(),
            8 => "7.1".into(),
            _ if self.channels == 6 => self.layout.clone(),
            _ => "5.1".into(),
        }
    }
}

/// The picture of a film (not a cover).
#[derive(Clone, Debug, Default)]
pub struct VideoStream {
    /// Index among these streams (for -map 0:V:N).
    pub index: usize,
    pub codec: String,
    pub width: u32,
    pub height: u32,
    pub language: String,
    pub title: String,
}

#[derive(Clone, Debug, Default)]
pub struct SubtitleStream {
    /// Index among the subtitle streams (for -map 0:s:N).
    pub index: usize,
    pub codec: String,
    pub language: String,
    pub title: String,
    /// Marked as forced in the file.
    pub forced: bool,
}

/// Tags and names of a language of the interface, as films write them.
fn language_names(code: &str) -> &'static [&'static str] {
    match code {
        "fr" => &["fr", "fre", "fra", "french", "français", "francais"],
        "de" => &["de", "ger", "deu", "german", "deutsch"],
        "es" => &["es", "spa", "spanish", "español", "espanol", "castellano"],
        _ => &["en", "eng", "english"],
    }
}

/// Name of a language of the interface, in the active language.
fn language_label(code: &str) -> &'static str {
    match code {
        "fr" => t("French"),
        "de" => t("German"),
        "es" => t("Spanish"),
        _ => t("English"),
    }
}

impl SubtitleStream {
    /// By its tag ("fre", "fr-FR"), else, when the film does not tell the
    /// language, by the title.
    fn is_in(&self, code: &str) -> bool {
        let names = language_names(code);
        let tag = self.language.to_lowercase();
        if tag.is_empty() || tag == "und" {
            return self
                .title
                .to_lowercase()
                .split(|c: char| !c.is_alphanumeric())
                .any(|w| names.contains(&w));
        }
        names.contains(&tag.split(['-', '_']).next().unwrap_or(""))
    }
    /// How surely these are forced subtitles, 0 = they are not. Many films
    /// say it only in the title, so the title counts more than the mark.
    fn forced_score(&self) -> u8 {
        let title = self.title.to_lowercase().replace('-', " ");
        let has = |words: &[&str]| words.iter().any(|w| title.contains(w));
        if has(&["non forc", "not forc", "unforc", "no forz", "nicht erzw"]) {
            return 0;
        }
        2 * has(&["forced", "forcé", "force", "forzad", "erzwungen"]) as u8 + self.forced as u8
    }
    pub fn describe(&self) -> String {
        let mut s = tf(
            "track {n} ({codec})",
            &[("n", &(self.index + 1)), ("codec", &self.codec)],
        );
        if !self.language.is_empty() {
            s += &format!(" [{}]", self.language);
        }
        if !self.title.is_empty() {
            s += &format!(" “{}”", self.title);
        }
        s
    }
}

#[derive(Clone, Debug, Default)]
pub struct MediaInfo {
    pub duration: f64,
    pub videos: Vec<VideoStream>,
    pub audio: Vec<AudioStream>,
    pub subtitles: Vec<SubtitleStream>,
    pub has_video: bool,
    pub video_codec: String,
    /// Subtitles, attached files (fonts) or a cover picture.
    pub has_extras: bool,
}

impl MediaInfo {
    /// The track to process by default: the first 5.1 track, else the first
    /// 7.1 track, else the first stereo track, else the first mono track.
    pub fn best_track(&self) -> Option<usize> {
        [6, 8, 2, 1].iter().find_map(|&n| {
            self.audio
                .iter()
                .position(|a| a.channels == n && a.usable())
        })
    }
    /// The forced subtitles of a film in a language of the interface ("fr"):
    /// those that translate only the foreign lines and the signs.
    pub fn forced_subtitles(&self, language: &str) -> Option<&SubtitleStream> {
        if !self.has_video {
            return None;
        }
        let mut best: Option<&SubtitleStream> = None;
        for s in self.subtitles.iter().filter(|s| s.is_in(language)) {
            // The first one when several are as sure.
            if s.forced_score() > best.map_or(0, |b| b.forced_score()) {
                best = Some(s);
            }
        }
        best
    }
    /// What the window says next to the choices about the subtitles.
    pub fn subtitles_note(&self, language: &str) -> String {
        if !self.has_video {
            return t("Sound without picture").into();
        }
        match self.forced_subtitles(language) {
            Some(s) => tf("Found: track {n}", &[("n", &(s.index + 1))]),
            None => tf(
                "None in {language}",
                &[("language", &language_label(language))],
            ),
        }
    }
}

#[derive(Deserialize)]
struct ProbeOut {
    #[serde(default)]
    streams: Vec<ProbeStream>,
    format: Option<ProbeFormat>,
}
#[derive(Deserialize)]
struct ProbeStream {
    codec_type: Option<String>,
    codec_name: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    channels: Option<u32>,
    channel_layout: Option<String>,
    sample_rate: Option<String>,
    bit_rate: Option<String>,
    duration: Option<String>,
    #[serde(default)]
    tags: std::collections::HashMap<String, String>,
    #[serde(default)]
    disposition: std::collections::HashMap<String, i64>,
}
#[derive(Deserialize)]
struct ProbeFormat {
    duration: Option<String>,
    #[serde(default)]
    format_name: String,
}

/// MP4 and MOV files name a track in the field of its "handler", which
/// programs fill by themselves ("SoundHandler", "Core Media Audio"…) when
/// nobody has named it.
fn handler_as_title(handler: &str) -> String {
    let h = handler.trim().to_lowercase();
    let automatic = [
        "handler", "media", "gpac", "bento4", "l-smash", "lsmash", "trackid", "mp4", "imported",
    ];
    if automatic.iter().any(|w| h.contains(w)) {
        String::new()
    } else {
        handler.trim().to_string()
    }
}

pub fn probe(input: &Path) -> Result<MediaInfo> {
    let out = command("ffprobe")
        .args([
            "-v",
            "error",
            "-show_streams",
            "-show_format",
            "-of",
            "json",
        ])
        .arg(input)
        .output()
        .context(t("cannot start ffprobe"))?;
    if !out.status.success() {
        bail!(tf(
            "ffprobe cannot read this file: {err}",
            &[("err", &String::from_utf8_lossy(&out.stderr).trim())]
        ));
    }
    let p: ProbeOut =
        serde_json::from_slice(&out.stdout).context(t("unreadable ffprobe answer"))?;
    let mut info = MediaInfo::default();
    let mut ai = 0;
    let is_mov = p
        .format
        .as_ref()
        .is_some_and(|f| f.format_name.split(',').any(|n| n == "mov"));
    for s in &p.streams {
        let tag = |k: &str| {
            s.tags
                .iter()
                .find(|(a, _)| a.eq_ignore_ascii_case(k))
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        let title = || match tag("title") {
            t if t.is_empty() && is_mov => handler_as_title(&tag("handler_name")),
            t => t,
        };
        match s.codec_type.as_deref() {
            Some("video") if s.disposition.get("attached_pic").copied().unwrap_or(0) == 0 => {
                if !info.has_video {
                    info.video_codec = s.codec_name.clone().unwrap_or_default();
                }
                info.has_video = true;
                info.videos.push(VideoStream {
                    index: info.videos.len(),
                    codec: s.codec_name.clone().unwrap_or_default(),
                    width: s.width.unwrap_or(0),
                    height: s.height.unwrap_or(0),
                    language: tag("language"),
                    title: title(),
                });
            }
            Some("video" | "attachment") => info.has_extras = true,
            Some("subtitle") => {
                info.has_extras = true;
                info.subtitles.push(SubtitleStream {
                    index: info.subtitles.len(),
                    codec: s.codec_name.clone().unwrap_or_default(),
                    language: tag("language"),
                    title: title(),
                    forced: s.disposition.get("forced").copied().unwrap_or(0) != 0,
                });
            }
            Some("audio") => {
                info.audio.push(AudioStream {
                    audio_index: ai,
                    codec: s.codec_name.clone().unwrap_or_default(),
                    channels: s.channels.unwrap_or(0),
                    layout: s.channel_layout.clone().unwrap_or_default(),
                    sample_rate: s
                        .sample_rate
                        .as_deref()
                        .and_then(|x| x.parse().ok())
                        .unwrap_or(48000),
                    // Matroska keeps it in a tag, when it was made by
                    // mkvmerge ("BPS", "BPS-eng").
                    bit_rate: s
                        .bit_rate
                        .as_deref()
                        .or_else(|| {
                            s.tags
                                .iter()
                                .find(|(k, _)| k.to_ascii_uppercase().starts_with("BPS"))
                                .map(|(_, v)| v.as_str())
                        })
                        .and_then(|x| x.trim().parse().ok())
                        .unwrap_or(0),
                    language: tag("language"),
                    title: title(),
                });
                ai += 1;
                if info.duration == 0.0 {
                    info.duration = s
                        .duration
                        .as_deref()
                        .and_then(|d| d.parse().ok())
                        .unwrap_or(0.0);
                }
            }
            _ => {}
        }
    }
    if let Some(d) = p
        .format
        .and_then(|f| f.duration)
        .and_then(|d| d.parse::<f64>().ok())
    {
        info.duration = d;
    }
    Ok(info)
}

/// Where a stretch of the film copied without re-encoding can start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    /// Time in the film, in seconds.
    pub start: f64,
    /// Added to `start` to make ffmpeg seek there (see `cut_before`).
    pub lead: f64,
}

#[derive(Deserialize)]
struct CutOut {
    #[serde(default)]
    packets: Vec<CutPacket>,
    format: Option<CutFormat>,
}
#[derive(Deserialize)]
struct CutPacket {
    pts_time: Option<String>,
    #[serde(default)]
    flags: String,
}
#[derive(Deserialize)]
struct CutFormat {
    start_time: Option<String>,
    #[serde(default)]
    format_name: String,
}

/// The last complete picture (key frame) at or before `at`: a copied video
/// can only start there. `at` itself when none is found.
pub fn cut_before(input: &Path, at: f64) -> Cut {
    let read = |options: &[&str]| -> Option<CutOut> {
        let out = command("ffprobe")
            .args(["-v", "error", "-of", "json"])
            .args(options)
            .arg(input)
            .output()
            .ok()?;
        serde_json::from_slice(&out.stdout).ok()
    };
    let format = read(&["-show_entries", "format=start_time,format_name"]).and_then(|o| o.format);
    let (origin, name) = format
        .map(|f| {
            let origin = f.start_time.and_then(|t| t.parse().ok()).unwrap_or(0.0);
            (origin, f.format_name)
        })
        .unwrap_or_default();
    // The times of the packets count from the origin of the file. The
    // reading starts at the key frame before the interval: 12 s are enough.
    let packets = read(&[
        "-select_streams",
        "V:0",
        "-read_intervals",
        &format!(
            "{:.3}%{:.3}",
            (origin + at - 12.0).max(origin),
            origin + at + 0.5
        ),
        "-show_entries",
        "packet=pts_time,flags",
    ])
    .map(|o| o.packets)
    .unwrap_or_default();
    let start = packets
        .iter()
        .filter(|p| p.flags.starts_with('K'))
        .filter_map(|p| p.pts_time.as_deref()?.parse::<f64>().ok())
        .map(|t| (t - origin).max(0.0))
        .filter(|&t| t <= at + 0.001)
        .fold(None, |a: Option<f64>, t| Some(a.map_or(t, |a| a.max(t))));
    // Most formats have an index, and ffmpeg takes the key frame before the
    // time asked, itself moved back a little when the video has B-frames:
    // ask slightly later. MPEG files have none, and the copy starts at the
    // key frame that follows: ask slightly earlier.
    let lead: f64 = if name.contains("mpeg") { -0.5 } else { 0.15 };
    match start {
        Some(start) => Cut {
            start,
            lead: lead.max(-start),
        },
        None => Cut {
            start: at,
            lead: 0.0,
        },
    }
}

/// Runs ffmpeg with `-progress`, reporting progress over `duration` seconds.
pub fn run(args: &[String], duration: f64, progress: &Progress, label: &str) -> Result<String> {
    if std::env::var_os("BOOST_VOICES_DEBUG").is_some() {
        eprintln!("ffmpeg {}", args.join(" "));
    }
    let mut child = command("ffmpeg")
        .args([
            "-hide_banner",
            "-nostdin",
            "-y",
            "-progress",
            "pipe:1",
            "-nostats",
        ])
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context(t("cannot start ffmpeg"))?;
    progress.begin_step(label);
    let stderr = child.stderr.take().unwrap();
    let err_thread = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = BufReader::new(stderr).read_to_string(&mut s);
        s
    });
    let stdout = child.stdout.take().unwrap();
    for line in BufReader::new(stdout).lines() {
        let line = line.unwrap_or_default();
        if let Some(v) = line.strip_prefix("out_time_us=") {
            if let Ok(us) = v.trim().parse::<f64>() {
                if duration > 0.0 {
                    let f = (us / 1e6 / duration).clamp(0.0, 1.0);
                    progress.set(f, &format!("{label} : {:.0} %", f * 100.0));
                }
            }
        }
        if progress.cancelled() {
            let _ = child.kill();
        }
    }
    let status = child.wait()?;
    let err = err_thread.join().unwrap_or_default();
    if status.success() {
        progress.end_step();
    }
    if progress.cancelled() {
        bail!(t("stopped by the user"));
    }
    if !status.success() {
        let tail: Vec<&str> = err.lines().rev().take(6).collect();
        bail!(
            "{}",
            tf(
                "ffmpeg failed ({step}): {err}",
                &[
                    ("step", &label),
                    (
                        "err",
                        &tail.into_iter().rev().collect::<Vec<_>>().join(" | ")
                    )
                ]
            )
        );
    }
    Ok(err)
}

/// Integrated loudness (LUFS) from ffmpeg's ebur128 summary in `stderr`.
pub fn parse_integrated(stderr: &str) -> Result<f64> {
    stderr
        .lines()
        .filter_map(|l| l.trim().strip_prefix("I:"))
        .last()
        .and_then(|v| v.trim().trim_end_matches("LUFS").trim().parse().ok())
        .ok_or_else(|| anyhow!(t("loudness measurement missing from the ffmpeg output")))
}

pub fn spawn_reader(args: &[String]) -> Result<Child> {
    command("ffmpeg")
        .args(["-hide_banner", "-nostdin", "-loglevel", "error"])
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context(t("cannot start ffmpeg"))
}

pub fn spawn_writer(args: &[String]) -> Result<Child> {
    command("ffmpeg")
        .args(["-hide_banner", "-nostdin", "-y", "-loglevel", "error"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .context(t("cannot start ffmpeg"))
}

pub fn s<T: ToString>(v: T) -> String {
    v.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn film(tracks: &[(&str, &str, bool)]) -> MediaInfo {
        MediaInfo {
            has_video: true,
            subtitles: tracks
                .iter()
                .enumerate()
                .map(|(index, (language, title, forced))| SubtitleStream {
                    index,
                    codec: "subrip".into(),
                    language: language.to_string(),
                    title: title.to_string(),
                    forced: *forced,
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn a_handler_is_a_name_only_when_somebody_wrote_it() {
        for automatic in [
            "SoundHandler",
            "Core Media Audio",
            "",
            "GPAC ISO Audio Handler",
        ] {
            assert_eq!(handler_as_title(automatic), "");
        }
        assert_eq!(handler_as_title(" VO 5.1 "), "VO 5.1");
    }

    #[test]
    fn finds_the_forced_subtitles_of_the_language() {
        let found = |f: &MediaInfo, l: &str| f.forced_subtitles(l).map(|s| s.index);
        let f = film(&[
            ("eng", "Forced", true),
            ("fre", "Complets", false),
            ("fre", "", true),
            ("ger", "Erzwungen", false),
            ("spa", "Forzados", false),
        ]);
        assert_eq!(found(&f, "fr"), Some(2));
        assert_eq!(found(&f, "en"), Some(0));
        assert_eq!(found(&f, "de"), Some(3));
        assert_eq!(found(&f, "es"), Some(4));
        // Only said in the title, which wins over a mark set by mistake.
        let f = film(&[("fr-FR", "Français", true), ("fra", "FR Forcés", false)]);
        assert_eq!(found(&f, "fr"), Some(1));
        assert_eq!(found(&f, "en"), None);
        // No language tag: the title tells it.
        let f = film(&[("", "French forced", false), ("und", "Forced", true)]);
        assert_eq!(found(&f, "fr"), Some(0));
        let f = film(&[("fre", "Non forcés", false), ("fre", "SDH", false)]);
        assert_eq!(found(&f, "fr"), None);
        // Sound alone.
        let mut f = film(&[("fre", "Forcés", true)]);
        f.has_video = false;
        assert_eq!(found(&f, "fr"), None);
    }
}
