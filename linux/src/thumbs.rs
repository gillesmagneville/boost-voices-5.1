//! Thumbnails of the films for the file chooser, made as the desktop makes
//! them (freedesktop.org thumbnail specification, in ~/.cache/thumbnails,
//! shared with the Files application). The GTK file chooser of the program
//! shows the thumbnails it finds there but never makes any: the desktop's
//! own chooser did, and without this the films of a folder never opened in
//! Files had none.

use gtk::prelude::*;
use gtk::{gio, glib};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::UNIX_EPOCH;

/// Video files whose thumbnail is made (sound-only files have none).
const VIDEO_EXTENSIONS: &[&str] = &["mkv", "mp4", "m4v", "mov", "avi", "ts", "m2ts", "webm"];

/// Sizes of thumbnails the desktop may already have made.
const SIZES: &[&str] = &["normal", "large", "x-large", "xx-large"];

/// The thumbnail to write for `file`, with the file's URI, or None when one
/// exists already (of any size).
fn missing(file: &Path) -> Option<(String, PathBuf)> {
    let uri = gio::File::for_path(file).uri().to_string();
    let md5 = glib::compute_checksum_for_string(glib::ChecksumType::Md5, &uri)?;
    let name = format!("{md5}.png");
    let base = glib::user_cache_dir().join("thumbnails");
    if SIZES.iter().any(|d| base.join(d).join(&name).exists()) {
        return None;
    }
    Some((uri, base.join("large").join(name)))
}

/// One frame of the film, as a PNG at most 256 pixels wide or high.
fn frame(file: &Path, at: u32) -> Option<Vec<u8>> {
    let out = crate::ffmpeg::command("ffmpeg")
        .args(["-v", "error", "-nostdin", "-ss", &at.to_string(), "-i"])
        .arg(file)
        .args([
            "-map",
            "0:V:0",
            "-frames:v",
            "1",
            "-vf",
            "scale=256:256:force_original_aspect_ratio=decrease",
            "-f",
            "image2pipe",
            "-c:v",
            "png",
            "pipe:1",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    (out.status.success() && !out.stdout.is_empty()).then_some(out.stdout)
}

/// Writes the thumbnail of `file` (a frame a minute in, or the first one for
/// a short film), with the keys the specification asks for.
fn make(file: &Path, uri: &str, out: &Path) -> Option<()> {
    let mtime = fs::metadata(file)
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_secs();
    let png_data = [60, 1, 0].iter().find_map(|&at| frame(file, at))?;
    let decoder = png::Decoder::new(png_data.as_slice());
    let mut reader = decoder.read_info().ok()?;
    let mut pixels = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut pixels).ok()?;
    let dir = out.parent()?;
    create_private_dir(dir)?;
    let tmp = dir.join(format!(
        ".{}.boost-voices.tmp",
        out.file_name()?.to_string_lossy()
    ));
    {
        let f = fs::File::create(&tmp).ok()?;
        let mut enc = png::Encoder::new(std::io::BufWriter::new(f), info.width, info.height);
        enc.set_color(info.color_type);
        enc.set_depth(info.bit_depth);
        enc.add_text_chunk("Thumb::URI".into(), uri.into()).ok()?;
        enc.add_text_chunk("Thumb::MTime".into(), mtime.to_string())
            .ok()?;
        enc.add_text_chunk("Software".into(), "Boost voices 5.1".into())
            .ok()?;
        let mut w = enc.write_header().ok()?;
        w.write_image_data(&pixels[..info.buffer_size()]).ok()?;
        w.finish().ok()?;
    }
    set_private(&tmp, 0o600);
    fs::rename(&tmp, out).ok()
}

fn create_private_dir(dir: &Path) -> Option<()> {
    if !dir.is_dir() {
        fs::create_dir_all(dir).ok()?;
        if let Some(p) = dir.parent() {
            set_private(p, 0o700);
        }
        set_private(dir, 0o700);
    }
    Some(())
}

#[cfg(unix)]
fn set_private(p: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(p, fs::Permissions::from_mode(mode));
}
#[cfg(not(unix))]
fn set_private(_: &Path, _: u32) {}

/// Makes the missing thumbnails of the films of `dir`, in name order,
/// counting them in `made`, until `stop` is set.
pub fn fill_folder(dir: &Path, stop: &AtomicBool, made: &AtomicUsize) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut films: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .map(|e| VIDEO_EXTENSIONS.contains(&e.to_string_lossy().to_lowercase().as_str()))
                .unwrap_or(false)
        })
        .collect();
    films.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    for film in films {
        if stop.load(Ordering::Relaxed) {
            return;
        }
        if let Some((uri, out)) = missing(&film) {
            if make(&film, &uri, &out).is_some() {
                made.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumbnail_names_follow_the_specification() {
        // The name is the MD5 of the file's URI, escaped as GIO escapes it.
        let uri = gio::File::for_path("/home/user/Films/La Gloire de mon père (1990).mkv")
            .uri()
            .to_string();
        assert_eq!(
            uri,
            "file:///home/user/Films/La%20Gloire%20de%20mon%20p%C3%A8re%20(1990).mkv"
        );
    }
}
