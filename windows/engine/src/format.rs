//! The format of the output file: what the window offers, what each format
//! can hold, and the sound written in it (codec, number of channels). The
//! extension of the output file decides, whether chosen in the list or typed.

use crate::ffmpeg::{AudioStream, MediaInfo, SubtitleStream, s};
use crate::i18n::{t, tf};
use crate::settings::{Channels, Codec, Settings};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum FileFormat {
    Mkv,
    Mp4,
    Mov,
    Mka,
    Flac,
    Wav,
    M4a,
    Ogg,
    Mp3,
}

/// Other extensions of films and sound files: replaced, not kept as a part
/// of the name, when a format is chosen in the list.
const OTHERS: [&str; 11] = [
    "avi", "ts", "m2ts", "mts", "webm", "mpg", "mpeg", "ac3", "eac3", "dts", "aac",
];

/// How the new track is written.
pub struct Encoding {
    /// ffmpeg options.
    pub args: Vec<String>,
    /// For the log: "AC3 448 kb/s, 5.1".
    pub name: String,
}

impl FileFormat {
    /// Offered for a film.
    pub const VIDEO: [FileFormat; 3] = [FileFormat::Mkv, FileFormat::Mp4, FileFormat::Mov];
    /// Offered for sound without picture.
    pub const SOUND: [FileFormat; 6] = [
        FileFormat::Mka,
        FileFormat::Flac,
        FileFormat::Wav,
        FileFormat::M4a,
        FileFormat::Ogg,
        FileFormat::Mp3,
    ];

    pub fn choices(has_video: bool) -> &'static [FileFormat] {
        if has_video {
            &Self::VIDEO
        } else {
            &Self::SOUND
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            FileFormat::Mkv => t("MKV (keeps everything)"),
            FileFormat::Mp4 => "MP4",
            FileFormat::Mov => "MOV (QuickTime)",
            FileFormat::Mka => t("MKA (keeps every track)"),
            FileFormat::Flac => t("FLAC (lossless)"),
            FileFormat::Wav => t("WAV (uncompressed)"),
            FileFormat::M4a => "M4A (AAC)",
            FileFormat::Ogg => "OGG (Vorbis)",
            FileFormat::Mp3 => t("MP3 (stereo)"),
        }
    }
    pub fn extension(self) -> &'static str {
        match self {
            FileFormat::Mkv => "mkv",
            FileFormat::Mp4 => "mp4",
            FileFormat::Mov => "mov",
            FileFormat::Mka => "mka",
            FileFormat::Flac => "flac",
            FileFormat::Wav => "wav",
            FileFormat::M4a => "m4a",
            FileFormat::Ogg => "ogg",
            FileFormat::Mp3 => "mp3",
        }
    }
    /// "MP4"
    pub fn short(self) -> String {
        self.extension().to_uppercase()
    }
    pub fn from_extension(ext: &str) -> Option<FileFormat> {
        let ext = ext.to_lowercase();
        if ext == "m4v" {
            return Some(FileFormat::Mp4);
        }
        Self::VIDEO
            .into_iter()
            .chain(Self::SOUND)
            .find(|f| f.extension() == ext)
    }
    /// The format of a file; None for one that is not in the lists (still
    /// written as well as ffmpeg can).
    pub fn of(path: &Path) -> Option<FileFormat> {
        Self::from_extension(path.extension()?.to_str()?)
    }
    /// The same file name in this format.
    pub fn apply_to(self, path: &Path) -> PathBuf {
        if Self::of(path) == Some(self) {
            return path.to_path_buf();
        }
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if Self::of(path).is_some() || OTHERS.contains(&ext.as_str()) {
            return path.with_extension(self.extension());
        }
        // "Film 2.0": what follows the dot is not an extension.
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        name.push(format!(".{}", self.extension()));
        path.with_file_name(name)
    }
    pub fn is_matroska(self) -> bool {
        matches!(self, FileFormat::Mkv | FileFormat::Mka)
    }
    /// These formats hold one track, in a sound of their own: the new track
    /// is written alone, and the choice of the audio format does not apply.
    pub fn only_new_track(self) -> bool {
        Self::SOUND.contains(&self) && self != FileFormat::Mka
    }
    /// Whether an original audio track can be copied into this format.
    pub fn keeps_audio(self, codec: &str) -> bool {
        match self {
            FileFormat::Mkv | FileFormat::Mka => true,
            FileFormat::Mp4 | FileFormat::Mov => {
                ["aac", "ac3", "eac3", "dts", "mp3", "mp2", "alac"].contains(&codec)
                    || ["pcm_s16le", "pcm_s24le"].contains(&codec)
                    || (self == FileFormat::Mp4 && ["flac", "opus"].contains(&codec))
            }
            _ => false,
        }
    }
    /// MP4 and MOV hold text subtitles only, not those made of pictures
    /// (Blu-ray, DVD).
    pub fn keeps_subtitles(self, codec: &str) -> bool {
        match self {
            FileFormat::Mkv | FileFormat::Mka => true,
            FileFormat::Mp4 | FileFormat::Mov => {
                ["mov_text", "subrip", "srt", "ass", "ssa", "webvtt", "text"].contains(&codec)
            }
            _ => false,
        }
    }
    /// The codec these subtitles must be converted to, if any.
    pub fn subtitle_codec(self, codec: &str) -> Option<&'static str> {
        match (self.is_matroska(), codec == "mov_text") {
            // The text subtitles of MP4 do not exist in Matroska.
            (true, true) => Some("srt"),
            (false, false) => Some("mov_text"),
            _ => None,
        }
    }
    /// MOV only knows one of the two codes of a language, or a code of its own;
    /// MP4 has no room for the short ones ("fr", "fr-FR").
    pub fn language_code(self, code: &str) -> String {
        let short = [FileFormat::Mp4, FileFormat::M4a].contains(&self) && code.len() != 3;
        if code.is_empty() || !(short || self == FileFormat::Mov) {
            return code.into();
        }
        let code = crate::tracks::canonical(code);
        let mov = match code.as_str() {
            "fre" => "fra",
            "cze" => "ces",
            "rum" => "ron",
            "slo" => "slk",
            "swe" => "sve",
            "gle" => "iri",
            // Three characters, the space included.
            "hrv" => "hr ",
            "srp" => "sr ",
            c => c,
        };
        if self == FileFormat::Mov {
            mov.into()
        } else {
            code
        }
    }

    /// What this format does not keep of a film, for the window and the log;
    /// empty when nothing is lost.
    pub fn notes(self, info: &MediaInfo) -> String {
        let mut notes = Vec::new();
        if self == FileFormat::Mp3 {
            notes.push(
                t("MP3 has two channels at most: the new track is written in stereo.").to_string(),
            );
        }
        if self.only_new_track() {
            let format: &[(&str, &dyn std::fmt::Display)] = &[("format", &self.short())];
            notes.push(if info.has_video {
                tf(
                    "{format} holds one audio track: the picture, the original tracks and the subtitles are not kept.",
                    format,
                )
            } else {
                tf(
                    "{format} holds one track: the original tracks are not kept.",
                    format,
                )
            });
            return notes.join(" ");
        }
        let list = |tracks: Vec<(usize, &str)>| {
            tracks
                .iter()
                .map(|(i, codec)| format!("{} ({})", i + 1, codec.to_uppercase()))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let audio: Vec<_> = info
            .audio
            .iter()
            .filter(|a| !self.keeps_audio(&a.codec))
            .map(|a| (a.audio_index, a.codec.as_str()))
            .collect();
        if !audio.is_empty() {
            notes.push(tf(
                "{format} cannot hold these original audio tracks, which are not kept: {tracks}.",
                &[("format", &self.short()), ("tracks", &list(audio))],
            ));
        }
        let lost = |s: &&SubtitleStream| !self.keeps_subtitles(&s.codec);
        let subtitles: Vec<_> = info
            .subtitles
            .iter()
            .filter(lost)
            .map(|s| (s.index, s.codec.trim_end_matches("_subtitle")))
            .collect();
        if !subtitles.is_empty() {
            notes.push(tf(
                "{format} only holds text subtitles; these ones, made of pictures, are not kept: {tracks}.",
                &[("format", &self.short()), ("tracks", &list(subtitles))],
            ));
        }
        if self == FileFormat::Mov && info.subtitles.iter().any(|s| !lost(&s)) {
            notes.push(t("MOV does not say which subtitles are forced.").into());
        }
        notes.join(" ")
    }
}

/// Number of channels of the new track.
pub fn out_channels(format: Option<FileFormat>, set: &Settings, stream: &AudioStream) -> u32 {
    let n = match set.channels {
        Channels::Source => stream.channels,
        Channels::Stereo => 2,
        Channels::C51 => 6,
        Channels::C71 => 8,
    };
    if format == Some(FileFormat::Mp3) {
        n.min(2)
    } else {
        n
    }
}

/// "5.1": the same in every language, but for mono and stereo.
pub fn channels_name(channels: u32) -> &'static str {
    match channels {
        1 => t("mono"),
        2 => t("stereo"),
        8 => "7.1",
        _ => "5.1",
    }
}

/// How the new track is written in a file of this format, from the settings
/// and the processed track.
pub fn encoding(format: Option<FileFormat>, set: &Settings, stream: &AudioStream) -> Encoding {
    let channels = out_channels(format, set, stream);
    let kbps = match channels {
        1 => 160,
        2 => 256,
        8 => 640,
        _ => 512,
    };
    let aac = (
        format!("-c:a:0 aac -b:a:0 {kbps}k"),
        format!("AAC {kbps} kb/s"),
    );
    const FLAC: &str = "-c:a:0 flac -sample_fmt:a:0 s32";
    let (options, name) = match format {
        Some(FileFormat::Mp3) => (s("-c:a:0 libmp3lame -b:a:0 320k"), s("MP3 320 kb/s")),
        Some(FileFormat::Ogg) => (s("-c:a:0 libvorbis -q:a:0 6"), s("Vorbis")),
        Some(FileFormat::M4a) => aac,
        // RF64 beyond 4 GB, the limit of WAV: about 1 h 20 of 5.1.
        Some(FileFormat::Wav) => (s("-c:a:0 pcm_s24le -rf64 auto"), s("PCM")),
        Some(FileFormat::Flac) => (s(FLAC), s("FLAC")),
        // MOV has no FLAC: the lossless format of Apple instead, which stops
        // at 5.1 in ffmpeg. Its 7.1 PCM swaps the sides and the back.
        Some(FileFormat::Mov) if channels == 8 => aac,
        Some(FileFormat::Mov) if set.codec == Codec::Flac => {
            (s("-c:a:0 alac -sample_fmt:a:0 s32p"), s("ALAC"))
        }
        // AC3 and E-AC3 stop at 5.1 in ffmpeg.
        _ if channels == 8 => (s(FLAC), s("FLAC")),
        _ => (
            set.codec_args(channels, stream.bit_rate).join(" "),
            set.format_name(channels, stream.bit_rate),
        ),
    };
    let mut args: Vec<String> = options.split(' ').map(s).collect();
    let lossless = ["FLAC", "ALAC", "PCM"].contains(&name.as_str());
    if !lossless && stream.sample_rate != 48000 {
        // The rate of films, which every player and amplifier reads.
        args.extend([s("-ar:a:0"), s("48000")]);
    }
    Encoding {
        args,
        name: format!("{name}, {}", channels_name(channels)),
    }
}

/// What is said when the number of channels decides the audio format in the
/// place of the user; empty otherwise.
pub fn channels_note(format: Option<FileFormat>, channels: u32) -> &'static str {
    if channels == 8 && !format.is_some_and(|f| f.only_new_track()) {
        t("7.1 sound is written in FLAC (in AAC in a MOV file): AC3 and E-AC3 stop at 5.1.")
    } else {
        ""
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choosing_a_format_changes_only_the_extension() {
        let to = |f: FileFormat, p: &str| f.apply_to(Path::new(p)).to_string_lossy().to_string();
        assert_eq!(to(FileFormat::Mp4, "/f/A [voix+].mkv"), "/f/A [voix+].mp4");
        assert_eq!(to(FileFormat::Mp4, "/f/A.M4V"), "/f/A.M4V");
        assert_eq!(to(FileFormat::Mov, "/f/A.avi"), "/f/A.mov");
        assert_eq!(to(FileFormat::Mp3, "/f/Film 2.0"), "/f/Film 2.0.mp3");
        assert_eq!(to(FileFormat::Mkv, "/f/Film"), "/f/Film.mkv");
        for f in FileFormat::VIDEO.into_iter().chain(FileFormat::SOUND) {
            assert_eq!(FileFormat::from_extension(f.extension()), Some(f));
        }
    }

    #[test]
    fn languages_take_the_code_of_the_format() {
        let of = |f: FileFormat, code: &str| f.language_code(code);
        assert_eq!(of(FileFormat::Mkv, "fr-FR"), "fr-FR");
        assert_eq!(of(FileFormat::Mp4, "fr-FR"), "fre");
        assert_eq!(of(FileFormat::Mp4, "fra"), "fra");
        assert_eq!(of(FileFormat::Mp4, "hrv"), "hrv");
        assert_eq!(of(FileFormat::Mov, "fre"), "fra");
        assert_eq!(of(FileFormat::Mov, "deu"), "ger");
        assert_eq!(of(FileFormat::Mov, "hrv"), "hr ");
        assert_eq!(of(FileFormat::Mov, ""), "");
    }

    #[test]
    fn says_what_a_format_does_not_keep() {
        let audio = |i, codec: &str| AudioStream {
            audio_index: i,
            codec: codec.into(),
            ..Default::default()
        };
        let sub = |index, codec: &str| SubtitleStream {
            index,
            codec: codec.into(),
            ..Default::default()
        };
        let mut info = MediaInfo {
            has_video: true,
            audio: vec![audio(0, "ac3"), audio(1, "truehd")],
            subtitles: vec![sub(0, "subrip"), sub(1, "hdmv_pgs_subtitle")],
            ..Default::default()
        };
        assert_eq!(FileFormat::Mkv.notes(&info), "");
        let n = FileFormat::Mp4.notes(&info);
        assert!(
            n.contains("2 (TRUEHD)") && n.contains("2 (HDMV_PGS)") && !n.contains("AC3"),
            "{n}"
        );
        assert!(FileFormat::Mp3.notes(&info).contains("picture"));
        info.audio.pop();
        info.subtitles.pop();
        assert_eq!(FileFormat::Mp4.notes(&info), "");
        assert!(FileFormat::Mov.notes(&info).contains("forced"));
        info.has_video = false;
        assert_eq!(FileFormat::Mka.notes(&info), "");
        assert!(FileFormat::Mp3.notes(&info).contains("stereo"));
        assert!(!FileFormat::Flac.notes(&info).is_empty());
    }

    #[test]
    fn the_sound_follows_the_file_format() {
        let set = Settings {
            codec: Codec::Flac,
            ..Default::default()
        };
        let stream = AudioStream {
            sample_rate: 44100,
            ..Default::default()
        };
        let of = |f| encoding(Some(f), &set, &stream);
        assert_eq!(of(FileFormat::Mkv).name, "FLAC, 5.1");
        assert_eq!(of(FileFormat::Mov).name, "ALAC, 5.1");
        assert_eq!(of(FileFormat::Mp3).name, "MP3 320 kb/s, stereo");
        let resampled = |f| of(f).args.contains(&"-ar:a:0".to_string());
        assert!(resampled(FileFormat::Mp3) && resampled(FileFormat::M4a));
        assert!(!resampled(FileFormat::Wav) && !resampled(FileFormat::Mkv));
    }

    #[test]
    fn channels_that_a_format_cannot_hold_are_avoided() {
        let mut set = Settings::default();
        let mut stream = AudioStream {
            channels: 2,
            sample_rate: 48000,
            bit_rate: 1_509_000,
            ..Default::default()
        };
        let name = |set: &Settings, stream: &AudioStream, f| encoding(Some(f), set, stream).name;
        assert_eq!(name(&set, &stream, FileFormat::Mkv), "AC3 640 kb/s, 5.1");
        set.channels = Channels::Source;
        assert_eq!(name(&set, &stream, FileFormat::Mkv), "AC3 448 kb/s, stereo");
        stream.channels = 1;
        assert_eq!(name(&set, &stream, FileFormat::Mp3), "MP3 320 kb/s, mono");
        stream.channels = 8;
        assert_eq!(name(&set, &stream, FileFormat::Mkv), "FLAC, 7.1");
        set.channels = Channels::C71;
        assert_eq!(name(&set, &stream, FileFormat::Mp4), "FLAC, 7.1");
        assert_eq!(name(&set, &stream, FileFormat::Mov), "AAC 640 kb/s, 7.1");
        assert_eq!(name(&set, &stream, FileFormat::Mp3), "MP3 320 kb/s, stereo");
        assert!(!channels_note(Some(FileFormat::Mkv), 8).is_empty());
        assert!(channels_note(Some(FileFormat::Wav), 8).is_empty());
        assert!(channels_note(Some(FileFormat::Mkv), 6).is_empty());
    }
}
