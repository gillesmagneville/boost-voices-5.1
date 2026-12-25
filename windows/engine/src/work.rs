//! What the work folder keeps of each film: the settings its processing began
//! with (the window locks its settings on them until the clean-up), how far it
//! got, and the space it takes. Each film has its own subfolder
//! (`Job::work_dir`).

use crate::i18n::{language, t, tf};
use crate::pipeline::Job;
use crate::settings::Settings;
use crate::tracks::Edit;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Settings of the last run, in the subfolder of the film.
const RUN: &str = "run.json";
const EXPORTED: &str = "export.ok";

#[derive(Serialize, Deserialize)]
struct Run {
    film: PathBuf,
    settings: Settings,
    /// Names and languages of the tracks: kept for the next time, not locked.
    #[serde(default)]
    tracks: Vec<Edit>,
}

/// Called when the processing of a film begins or resumes.
pub fn remember(job: &Job) -> Result<()> {
    let dir = job.work_dir();
    let _ = fs::remove_file(dir.join(EXPORTED));
    let run = Run {
        film: job.input.clone(),
        settings: job.settings.clone(),
        tracks: job.tracks.clone(),
    };
    fs::write(dir.join(RUN), serde_json::to_vec_pretty(&run)?)
        .with_context(|| tf("cannot create {dir}", &[("dir", &dir.join(RUN).display())]))
}

fn run(dir: &Path) -> Option<Run> {
    serde_json::from_slice(&fs::read(dir.join(RUN)).ok()?).ok()
}

/// The settings with which the processing kept in `dir` began: the film keeps
/// them until its work files are cleaned up. What belongs to this computer
/// comes from `current`; the precision, which touches the sound, does not. The
/// format of the file, which does not touch the processing, is never locked.
pub fn remembered(dir: &Path, current: &Settings) -> Option<Settings> {
    let used = run(dir)?.settings;
    let precision = used.precision;
    let mut s = used.with_preferences_of(current);
    s.precision = precision;
    s.video_format = current.video_format;
    s.sound_format = current.sound_format;
    Some(s)
}

/// The names and languages of tracks changed when the film was last processed.
pub fn track_edits(dir: &Path) -> Vec<Edit> {
    run(dir).map(|r| r.tracks).unwrap_or_default()
}

pub fn separated(dir: &Path) -> bool {
    dir.join("separation.ok").exists()
}

/// Called when the film has been exported.
pub fn exported(job: &Job) {
    let _ = fs::write(job.work_dir().join(EXPORTED), b"ok");
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    Exported,
    Separated,
    Unfinished,
    /// Only excerpts were listened to.
    Excerpts,
}

/// The work files of one film.
#[derive(Clone, Debug)]
pub struct FilmFiles {
    pub dir: PathBuf,
    pub name: String,
    pub bytes: u64,
    pub progress: Progress,
}

impl FilmFiles {
    /// Nothing is left to do with these files: offered for the clean-up.
    pub fn finished(&self) -> bool {
        matches!(self.progress, Progress::Exported | Progress::Excerpts)
    }
    /// "Film: 4.8 GB, exported"
    pub fn describe(&self) -> String {
        let state = match self.progress {
            Progress::Exported => t("exported"),
            Progress::Separated => t("voices separated, not exported yet"),
            Progress::Unfinished => t("processing unfinished"),
            Progress::Excerpts => t("excerpts only"),
        };
        tf(
            "{film}: {size}, {state}",
            &[
                ("film", &self.name),
                ("size", &size_text(self.bytes)),
                ("state", &state),
            ],
        )
    }
}

pub fn size_text(bytes: u64) -> String {
    let mb = bytes as f64 / 1e6;
    if mb < 1000.0 {
        return tf("{n} MB", &[("n", &format!("{:.0}", mb.ceil()))]);
    }
    let n = format!("{:.1}", mb / 1000.0);
    let n = if language() == "en" {
        n
    } else {
        n.replace('.', ",")
    };
    tf("{n} GB", &[("n", &n)])
}

fn size(dir: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => size(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

/// The work files of a film, or None for any other folder: the work folder
/// is chosen by the user and may hold something else. Ours are named
/// "Film 0123456789abcdef" and hold at least one of our files.
fn film_files(dir: PathBuf) -> Option<FilmFiles> {
    let name = dir.file_name()?.to_str()?;
    let (stem, hash) = name.rsplit_once(' ').unwrap_or(("", name));
    let real_dir = fs::symlink_metadata(&dir).ok()?.is_dir();
    if !real_dir || hash.len() != 16 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let has = |f: &str| dir.join(f).exists();
    let progress = if has(EXPORTED) {
        Progress::Exported
    } else if has("separation.ok") {
        Progress::Separated
    } else if has(RUN) || has("centre_44k.f32") {
        Progress::Unfinished
    } else if has("extrait") || has("apercu_original.wav") {
        Progress::Excerpts
    } else {
        return None;
    };
    let name = run(&dir)
        .and_then(|r| Some(r.film.file_stem()?.to_string_lossy().to_string()))
        .unwrap_or_else(|| stem.to_string());
    Some(FilmFiles {
        bytes: size(&dir),
        name,
        progress,
        dir,
    })
}

/// The films that still have files in the work folder `root`.
pub fn list(root: &Path) -> Vec<FilmFiles> {
    let mut films: Vec<FilmFiles> = fs::read_dir(root)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|e| film_files(e.path()))
                .collect()
        })
        .unwrap_or_default();
    films.sort_by(|a, b| a.name.cmp(&b.name));
    films
}

/// Deletes the work files of the films of `root` whose folder is in `dirs`.
pub fn clean(root: &Path, dirs: &[PathBuf]) -> Result<()> {
    for film in list(root) {
        if dirs.contains(&film.dir) {
            fs::remove_dir_all(&film.dir)
                .with_context(|| film.dir.to_string_lossy().to_string())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::FileFormat;
    use crate::settings::Precision;

    #[test]
    fn lists_and_cleans_only_the_films() {
        let root = std::env::temp_dir().join(format!("boost-voices-work-{}", std::process::id()));
        let make = |name: &str, files: &[&str]| {
            let d = root.join(name);
            fs::create_dir_all(&d).unwrap();
            for f in files {
                fs::write(d.join(f), [0u8; 10]).unwrap();
            }
            d
        };
        let a = make("Alpha 0123456789abcdef", &["separation.ok", EXPORTED]);
        let b = make("Beta 1123456789abcdef", &["separation.ok"]);
        let c = make("Gamma 2123456789abcdef", &["centre_44k.f32"]);
        // Not ours: another name, or none of our files.
        let photos = make("Photos", &["separation.ok"]);
        let other = make("Backup 3123456789abcdef", &["letter.txt"]);
        let run = Run {
            film: "/films/Gamma, the film.mkv".into(),
            settings: Settings {
                duck_db: -7.0,
                ..Default::default()
            },
            tracks: vec![Edit {
                kind: crate::tracks::Kind::New,
                index: 0,
                name: Some("Voices".into()),
                language: None,
            }],
        };
        fs::write(c.join(RUN), serde_json::to_vec(&run).unwrap()).unwrap();

        let films = list(&root);
        let states: Vec<_> = films
            .iter()
            .map(|f| (f.name.as_str(), f.progress, f.finished()))
            .collect();
        assert_eq!(
            states,
            [
                ("Alpha", Progress::Exported, true),
                ("Beta", Progress::Separated, false),
                ("Gamma, the film", Progress::Unfinished, false),
            ]
        );
        assert_eq!(films[0].bytes, 20);
        let current = Settings {
            duck_db: -1.0,
            theme: "dark".into(),
            precision: Precision::Fp16,
            sound_format: FileFormat::Mp3,
            ..Default::default()
        };
        let locked = remembered(&c, &current).unwrap();
        assert_eq!((locked.duck_db, locked.theme.as_str()), (-7.0, "dark"));
        assert_eq!(locked.precision, Precision::Auto);
        assert_eq!(locked.sound_format, FileFormat::Mp3);
        assert_eq!(track_edits(&c)[0].name.as_deref(), Some("Voices"));
        assert!(track_edits(&a).is_empty());
        assert!(remembered(&a, &current).is_none() && separated(&a) && !separated(&c));

        clean(&root, &[a.clone(), photos.clone(), other.clone()]).unwrap();
        assert!(!a.exists() && b.exists() && c.exists() && photos.exists() && other.exists());
        fs::remove_dir_all(&root).unwrap();
    }
}
