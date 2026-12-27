//! What the work folder keeps of each film: the settings its processing began
//! with (the window locks its settings on them until the clean-up), how far it
//! got, and the space it takes. Each film has its own subfolder
//! (`Job::work_dir`).

use crate::i18n::{language, t, tf};
use crate::pipeline::Job;
use crate::settings::{Settings, default_work_dir};
use crate::tracks::Edit;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Settings of the last run, in the subfolder of the film.
const RUN: &str = "run.json";
const EXPORTED: &str = "export.ok";
/// What the analysis of the film measured.
pub const ANALYSIS: &str = "analyse.json";
/// Locked by the system as long as the film is being processed.
const IN_USE: &str = "in-use.lock";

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

/// Marks the film as being processed until the result is dropped (or the
/// program stops, whatever the reason): its files are not cleaned up, not even
/// by another window of the program.
pub fn hold(job: &Job) -> Option<fs::File> {
    let dir = job.work_dir();
    fs::create_dir_all(&dir).ok()?;
    let file = fs::File::create(dir.join(IN_USE)).ok()?;
    file.try_lock().ok()?;
    Some(file)
}

pub fn in_use(dir: &Path) -> bool {
    fs::File::open(dir.join(IN_USE))
        .is_ok_and(|f| matches!(f.try_lock(), Err(fs::TryLockError::WouldBlock)))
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
    /// Separated by a version up to 1.6, which did not note the export.
    Earlier,
    Unfinished,
    /// Only excerpts were listened to, or the film only analysed.
    Excerpts,
}

/// The work files of one film.
#[derive(Clone, Debug)]
pub struct FilmFiles {
    pub dir: PathBuf,
    pub name: String,
    pub bytes: u64,
    pub progress: Progress,
    pub in_use: bool,
    /// The film was moved or deleted, or its disk is not there.
    pub missing: bool,
}

impl FilmFiles {
    /// Nothing is left to do with these files: offered for the clean-up.
    pub fn finished(&self) -> bool {
        !self.in_use && matches!(self.progress, Progress::Exported | Progress::Excerpts)
    }
    /// "Film: 4.8 GB, exported"
    pub fn describe(&self) -> String {
        let state = match self.progress {
            Progress::Exported => t("exported"),
            _ if self.in_use => t("being processed: cannot be cleaned up now"),
            Progress::Separated => t("voices separated, not exported yet"),
            Progress::Earlier => t("voices separated by an earlier version of the program"),
            Progress::Unfinished => t("processing unfinished"),
            Progress::Excerpts => t("excerpts or analysis only"),
        };
        let state = if self.missing {
            tf("{state}, file not found", &[("state", &state)])
        } else {
            state.to_string()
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
    let run = run(&dir);
    let progress = if has(EXPORTED) {
        Progress::Exported
    } else if has("separation.ok") {
        if run.is_some() {
            Progress::Separated
        } else {
            Progress::Earlier
        }
    } else if has(RUN) || has("centre_44k.f32") {
        Progress::Unfinished
    } else if has("extrait") || has("apercu_original.wav") || has(ANALYSIS) || has(IN_USE) {
        Progress::Excerpts
    } else {
        return None;
    };
    let name = run
        .as_ref()
        .and_then(|r| Some(r.film.file_stem()?.to_string_lossy().to_string()))
        .unwrap_or_else(|| stem.to_string());
    Some(FilmFiles {
        bytes: size(&dir),
        in_use: in_use(&dir),
        missing: run.is_some_and(|r| !r.film.exists()),
        name,
        progress,
        dir,
    })
}

/// Where work files may be: the folder in use, and the original one, which
/// may still hold some once another is chosen.
pub fn folders(settings: &Settings) -> Vec<PathBuf> {
    let mut v = vec![settings.work_dir.clone(), default_work_dir()];
    // The same one can be written in two ways.
    v.dedup_by_key(|d| d.canonicalize().unwrap_or_else(|_| d.clone()));
    v
}

/// The films that still have files in the work folders `roots`.
pub fn list(roots: &[PathBuf]) -> Vec<FilmFiles> {
    let mut films: Vec<FilmFiles> = roots
        .iter()
        .filter_map(|root| fs::read_dir(root).ok())
        .flat_map(|entries| entries.flatten())
        .filter_map(|e| film_files(e.path()))
        .collect();
    films.sort_by(|a, b| a.name.cmp(&b.name));
    films
}

/// The space taken by the files of all these films.
pub fn total(films: &[FilmFiles]) -> String {
    size_text(films.iter().map(|f| f.bytes).sum())
}

/// Deletes the work files of one film, unless it is being processed.
pub fn clean_film(dir: &Path) -> Result<()> {
    if in_use(dir) {
        bail!(t(
            "This file is being processed: its work files cannot be cleaned up now."
        ));
    }
    if dir.exists() {
        fs::remove_dir_all(dir).with_context(|| dir.to_string_lossy().to_string())?;
    }
    Ok(())
}

/// Deletes the work files of the films of `roots` whose folder is in `dirs`.
/// One that cannot be deleted does not keep the others.
pub fn clean(roots: &[PathBuf], dirs: &[PathBuf]) -> Result<()> {
    let mut result = Ok(());
    for film in list(roots) {
        if dirs.contains(&film.dir) {
            result = result.and(clean_film(&film.dir));
        }
    }
    result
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

        let roots = [root.clone(), root.join("not there")];
        let films = list(&roots);
        let states: Vec<_> = films
            .iter()
            .map(|f| (f.name.as_str(), f.progress, f.finished()))
            .collect();
        assert_eq!(
            states,
            [
                ("Alpha", Progress::Exported, true),
                ("Beta", Progress::Earlier, false),
                ("Gamma, the film", Progress::Unfinished, false),
            ]
        );
        assert_eq!(films[0].bytes, 20);
        assert!(films[2].missing && !films[0].missing);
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

        // A film being processed is kept, and does not keep the others.
        let held = fs::File::create(a.join(IN_USE)).unwrap();
        held.lock().unwrap();
        let films = list(&roots);
        assert!(films[0].in_use && !films[0].finished());
        assert!(clean(&roots, &[a.clone(), b.clone()]).is_err());
        assert!(a.exists() && !b.exists());
        drop(held);
        make("Beta 1123456789abcdef", &["separation.ok"]);

        clean(&roots, &[a.clone(), photos.clone(), other.clone()]).unwrap();
        assert!(!a.exists() && b.exists() && c.exists() && photos.exists() && other.exists());
        fs::remove_dir_all(&root).unwrap();
    }
}
