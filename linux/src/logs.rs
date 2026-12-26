//! The logs that the user chose to save: one text file each, outside the work
//! folder so that a clean-up leaves them. The Windows window has the same in
//! `LogStore.cs`.

use crate::pipeline::safe_file_name;
use chrono::{DateTime, Local, NaiveDateTime};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// "2026-12-25 21.04.12 - Film.txt": sorted by date, accepted by every system.
const STAMP: &str = "%Y-%m-%d %H.%M.%S";
const STAMP_LEN: usize = 19;
const SEPARATOR: &str = " - ";

#[derive(Clone, Debug, PartialEq)]
pub struct SavedLog {
    pub path: PathBuf,
    pub film: String,
    /// "2026-12-25 21:04"
    pub date: String,
}

pub fn folder() -> Option<PathBuf> {
    let dirs = directories::ProjectDirs::from("", "", "boost-voices")?;
    Some(
        dirs.state_dir()
            .unwrap_or(dirs.data_local_dir())
            .join("logs"),
    )
}

/// The file for the log of `film` begun at `start`: one that does not exist.
pub fn new_file(folder: &Path, film: &Path, start: DateTime<Local>) -> PathBuf {
    let mut name = film
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    // A file name holds at most 255 bytes.
    while name.len() > 180 {
        name.pop();
    }
    let stem = format!(
        "{}{SEPARATOR}{}",
        start.format(STAMP),
        safe_file_name(&name)
    );
    let mut path = folder.join(format!("{stem}.txt"));
    let mut n = 2;
    while path.exists() {
        path = folder.join(format!("{stem} ({n}).txt"));
        n += 1;
    }
    path
}

pub fn write(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, text)
}

/// None for a file that is not one of our logs.
fn saved_log(path: PathBuf) -> Option<SavedLog> {
    let name = path.file_name()?.to_str()?.strip_suffix(".txt")?;
    let stamp = name.get(..STAMP_LEN)?;
    let film = name.get(STAMP_LEN..)?.strip_prefix(SEPARATOR)?.to_string();
    let date = NaiveDateTime::parse_from_str(stamp, STAMP)
        .ok()?
        .format("%Y-%m-%d %H:%M")
        .to_string();
    path.is_file().then_some(SavedLog { path, film, date })
}

/// The saved logs, the latest first.
pub fn list(folder: &Path) -> Vec<SavedLog> {
    let mut logs: Vec<SavedLog> = fs::read_dir(folder)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|e| saved_log(e.path()))
                .collect()
        })
        .unwrap_or_default();
    logs.sort_by(|a, b| b.path.cmp(&a.path));
    logs
}

pub fn delete(paths: &[PathBuf]) -> io::Result<()> {
    for path in paths {
        match fs::remove_file(path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn saves_lists_and_deletes_only_the_logs() {
        let root = std::env::temp_dir().join(format!("boost-voices-logs-{}", std::process::id()));
        let at = |h| Local.with_ymd_and_hms(2026, 12, 25, h, 4, 12).unwrap();
        assert!(list(&root).is_empty());
        let a = new_file(&root, Path::new("/films/Alpha: the film.mkv"), at(20));
        write(&a, "first").unwrap();
        let b = new_file(&root, Path::new("/films/Beta - 2.mkv"), at(21));
        write(&b, "second").unwrap();
        let again = new_file(&root, Path::new("/films/Beta - 2.mkv"), at(21));
        assert!(again != b && again.to_string_lossy().ends_with("Beta - 2 (2).txt"));
        let long = new_file(
            &root,
            Path::new(&format!("/{}.mkv", "é".repeat(120))),
            at(1),
        );
        assert!(long.file_name().unwrap().len() <= 255);
        fs::write(root.join("letter.txt"), "not ours").unwrap();

        let logs = list(&root);
        let shown: Vec<_> = logs
            .iter()
            .map(|l| (l.film.as_str(), l.date.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                ("Beta - 2", "2026-12-25 21:04"),
                ("Alpha_ the film", "2026-12-25 20:04"),
            ]
        );
        // Already gone: not an error.
        delete(&[a.clone(), a.clone()]).unwrap();
        assert!(!a.exists() && b.exists() && root.join("letter.txt").exists());
        fs::remove_dir_all(&root).unwrap();
    }
}
