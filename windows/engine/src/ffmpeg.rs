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
    /// 5.1 (6 channels), or stereo / mono, from which a 5.1 track is built.
    pub fn usable(&self) -> bool {
        matches!(self.channels, 1 | 2 | 6)
    }
    /// Stereo or mono: the 5.1 track is built from it (upmix).
    pub fn is_upmix(&self) -> bool {
        matches!(self.channels, 1 | 2)
    }
    /// Channel layout of the track written: the source's for 5.1, else 5.1
    /// (FL FR FC LFE BL BR, the order of the channels built by the upmix).
    pub fn out_layout(&self) -> String {
        if self.is_upmix() {
            "5.1".into()
        } else {
            self.layout.clone()
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MediaInfo {
    pub duration: f64,
    pub audio: Vec<AudioStream>,
    pub has_video: bool,
    /// Subtitles, attached files (fonts) or a cover picture.
    pub has_extras: bool,
}

impl MediaInfo {
    /// The track to process by default: the first 5.1 track, else the first
    /// stereo track, else the first mono track.
    pub fn best_track(&self) -> Option<usize> {
        [6, 2, 1]
            .iter()
            .find_map(|&n| self.audio.iter().position(|a| a.channels == n))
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
    for s in &p.streams {
        match s.codec_type.as_deref() {
            Some("video") if s.disposition.get("attached_pic").copied().unwrap_or(0) == 0 => {
                info.has_video = true
            }
            Some("video" | "subtitle" | "attachment") => info.has_extras = true,
            Some("audio") => {
                let tag = |k: &str| {
                    s.tags
                        .iter()
                        .find(|(a, _)| a.eq_ignore_ascii_case(k))
                        .map(|(_, v)| v.clone())
                        .unwrap_or_default()
                };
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
                    title: tag("title"),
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
