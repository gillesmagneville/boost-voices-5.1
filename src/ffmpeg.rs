//! Locating and driving ffmpeg / ffprobe / ffplay.

use crate::Progress;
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
    if let Ok(me) = std::env::current_exe() {
        if let Some(dir) = me.parent() {
            for d in [dir.to_path_buf(), dir.join("ffmpeg"), dir.join("bin")] {
                let p = d.join(&exe);
                if p.exists() {
                    return p;
                }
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
            bail!("{t} est introuvable : place {t} à côté du programme ou installe ffmpeg");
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
    pub language: String,
    pub title: String,
}

impl AudioStream {
    pub fn describe(&self) -> String {
        let mut s = format!(
            "Piste {} : {} {} ({} canaux, {} Hz)",
            self.audio_index + 1,
            self.codec,
            self.layout,
            self.channels,
            self.sample_rate
        );
        if !self.language.is_empty() {
            s += &format!(" [{}]", self.language);
        }
        if !self.title.is_empty() {
            s += &format!(" « {} »", self.title);
        }
        s
    }
    pub fn usable(&self) -> bool {
        self.channels == 6
    }
}

#[derive(Clone, Debug, Default)]
pub struct MediaInfo {
    pub duration: f64,
    pub audio: Vec<AudioStream>,
    pub has_video: bool,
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
        .context("impossible de lancer ffprobe")?;
    if !out.status.success() {
        bail!(
            "ffprobe ne sait pas lire ce fichier : {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let p: ProbeOut =
        serde_json::from_slice(&out.stdout).context("réponse de ffprobe illisible")?;
    let mut info = MediaInfo::default();
    let mut ai = 0;
    for s in &p.streams {
        match s.codec_type.as_deref() {
            Some("video") if s.disposition.get("attached_pic").copied().unwrap_or(0) == 0 => {
                info.has_video = true
            }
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
        .context("impossible de lancer ffmpeg")?;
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
        bail!("arrêt demandé");
    }
    if !status.success() {
        let tail: Vec<&str> = err.lines().rev().take(6).collect();
        bail!(
            "ffmpeg a échoué ({label}) : {}",
            tail.into_iter().rev().collect::<Vec<_>>().join(" | ")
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
        .ok_or_else(|| anyhow!("mesure de sonie introuvable dans la sortie de ffmpeg"))
}

pub fn spawn_reader(args: &[String]) -> Result<Child> {
    command("ffmpeg")
        .args(["-hide_banner", "-nostdin", "-loglevel", "error"])
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("impossible de lancer ffmpeg")
}

pub fn spawn_writer(args: &[String]) -> Result<Child> {
    command("ffmpeg")
        .args(["-hide_banner", "-nostdin", "-y", "-loglevel", "error"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .context("impossible de lancer ffmpeg")
}

pub fn s<T: ToString>(v: T) -> String {
    v.to_string()
}
