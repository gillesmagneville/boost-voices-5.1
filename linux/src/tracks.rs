//! The names and languages of the tracks of the output file: what the window
//! shows, what the user changed, and how each format writes them. They touch
//! neither the original film nor the sound: they can be changed even when the
//! settings are locked, without separating the voices again.

use crate::ffmpeg::s;
use crate::format::FileFormat;
use crate::i18n::{t, tf};
use crate::pipeline::{Job, kept_audio, kept_subtitles};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Video,
    /// The track with the boosted voices.
    New,
    /// An original audio track.
    Audio,
    Subtitle,
}

/// What the user changed on one track; None: as in the film (or, for the new
/// track, as in the settings).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Edit {
    pub kind: Kind,
    /// Index in the film among the tracks of this kind.
    pub index: usize,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub language: Option<String>,
}

/// One track, as the window shows it.
#[derive(Clone, Debug, Serialize)]
pub struct Row {
    pub kind: Kind,
    pub index: usize,
    /// "Original track 2: dts 5.1(side)"
    pub label: String,
    pub name: String,
    pub language: String,
    pub original_name: String,
    pub original_language: String,
    /// Written in the output file, with the current format and settings.
    pub kept: bool,
}

/// The languages offered: the code written in the file (ISO 639-2, the one
/// films use), the other codes met in films, the name.
fn known_languages() -> Vec<(&'static str, &'static [&'static str], &'static str)> {
    vec![
        ("ara", &["ar"], t("Arabic")),
        ("baq", &["eu", "eus"], t("Basque")),
        ("bul", &["bg"], t("Bulgarian")),
        ("cat", &["ca"], t("Catalan")),
        ("chi", &["zh", "zho"], t("Chinese")),
        ("cze", &["cs", "ces"], t("Czech")),
        ("dan", &["da"], t("Danish")),
        ("dut", &["nl", "nld"], t("Dutch")),
        ("eng", &["en"], t("English")),
        ("est", &["et"], t("Estonian")),
        ("fin", &["fi"], t("Finnish")),
        ("fre", &["fr", "fra"], t("French")),
        ("ger", &["de", "deu"], t("German")),
        ("gle", &["ga", "iri"], t("Irish")),
        ("glg", &["gl"], t("Galician")),
        ("gre", &["el", "ell"], t("Greek")),
        ("heb", &["he", "iw"], t("Hebrew")),
        ("hin", &["hi"], t("Hindi")),
        ("hrv", &["hr", "scr"], t("Croatian")),
        ("hun", &["hu"], t("Hungarian")),
        ("ice", &["is", "isl"], t("Icelandic")),
        ("ind", &["id"], t("Indonesian")),
        ("ita", &["it"], t("Italian")),
        ("jpn", &["ja"], t("Japanese")),
        ("kor", &["ko"], t("Korean")),
        ("lav", &["lv"], t("Latvian")),
        ("lit", &["lt"], t("Lithuanian")),
        ("may", &["ms", "msa"], t("Malay")),
        ("nor", &["no", "nob", "nb"], t("Norwegian")),
        ("per", &["fa", "fas"], t("Persian")),
        ("pol", &["pl"], t("Polish")),
        ("por", &["pt"], t("Portuguese")),
        ("rum", &["ro", "ron"], t("Romanian")),
        ("rus", &["ru"], t("Russian")),
        ("slo", &["sk", "slk"], t("Slovak")),
        ("slv", &["sl"], t("Slovenian")),
        ("spa", &["es"], t("Spanish")),
        ("srp", &["sr", "scc"], t("Serbian")),
        ("swe", &["sv", "sve"], t("Swedish")),
        ("tam", &["ta"], t("Tamil")),
        ("tel", &["te"], t("Telugu")),
        ("tha", &["th"], t("Thai")),
        ("tur", &["tr"], t("Turkish")),
        ("ukr", &["uk"], t("Ukrainian")),
        ("vie", &["vi"], t("Vietnamese")),
        ("wel", &["cy", "cym"], t("Welsh")),
        ("mul", &[], t("Several languages")),
        ("zxx", &[], t("No dialogue")),
    ]
}

/// The code of the list for a language written another way ("fr-FR", "fra");
/// "und" when the film does not tell, the same text when it is not known.
pub fn canonical(language: &str) -> String {
    let tag = language.trim().to_lowercase();
    if tag.is_empty() || tag == "und" {
        return s("und");
    }
    let first = tag.split(['-', '_']).next().unwrap_or("");
    known_languages()
        .iter()
        .find(|(code, others, _)| *code == first || others.contains(&first))
        .map_or_else(|| language.trim().to_string(), |(code, ..)| s(code))
}

/// The languages to choose from, "not specified" first, then in alphabetical
/// order. Those of `rows` that are not in the list are added.
pub fn languages(rows: &[Row]) -> Vec<(String, String)> {
    let mut list: Vec<(String, String)> = known_languages()
        .iter()
        .map(|(code, _, name)| {
            // "français" within a sentence, "Français" in a list.
            let mut letters = name.chars();
            let first = letters.next().map(|c| c.to_uppercase().to_string());
            (s(code), first.unwrap_or_default() + letters.as_str())
        })
        .collect();
    for row in rows {
        for code in [&row.language, &row.original_language] {
            if code != "und" && !list.iter().any(|(c, _)| c == code) {
                list.push((code.clone(), code.clone()));
            }
        }
    }
    // Accents do not count in the order: "Árabe" comes before "Checo".
    list.sort_by_cached_key(|(_, name)| {
        name.to_lowercase()
            .replace(['á', 'à', 'ä'], "a")
            .replace(['é', 'è'], "e")
            .replace(['í', 'î'], "i")
            .replace(['ó', 'ö'], "o")
            .replace(['ú', 'ü'], "u")
    });
    list.insert(0, (s("und"), s(t("Not specified"))));
    list
}

/// A name on one line, without what a file cannot hold.
fn clean(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    name.trim().to_string()
}

impl Row {
    fn new(job: &Job, kind: Kind, index: usize, label: String, name: &str, language: &str) -> Row {
        let edit = job
            .tracks
            .iter()
            .find(|e| e.kind == kind && e.index == index);
        let original_language = canonical(language);
        Row {
            kind,
            index,
            label,
            name: edit
                .and_then(|e| e.name.as_deref())
                .map_or_else(|| s(name), clean),
            language: edit
                .and_then(|e| e.language.as_deref())
                .map_or_else(|| original_language.clone(), canonical),
            original_name: s(name),
            original_language,
            kept: false,
        }
    }
    /// What the user changed to get this name and this language; None when
    /// nothing did. The Windows window does it itself (EngineEvent.cs).
    #[cfg_attr(windows, allow(dead_code))]
    pub fn edit(&self, name: &str, language: &str) -> Option<Edit> {
        let name = clean(name);
        let edit = Edit {
            kind: self.kind,
            index: self.index,
            name: (name != self.original_name).then_some(name),
            language: (language != self.original_language).then(|| s(language)),
        };
        (edit.name.is_some() || edit.language.is_some()).then_some(edit)
    }
}

/// Every track of the film and the new one, in the order of the window.
/// `language`: that of the interface, which decides the forced subtitles.
pub fn rows(job: &Job, language: &str) -> Vec<Row> {
    let info = &job.info;
    let alone = FileFormat::of(&job.output).is_some_and(|f| f.only_new_track());
    let mut rows = Vec::new();
    for v in &info.videos {
        let label = tf(
            "Picture {n}: {codec} {size}",
            &[
                ("n", &(v.index + 1)),
                ("codec", &v.codec),
                ("size", &format!("{}×{}", v.width, v.height)),
            ],
        );
        let mut row = Row::new(job, Kind::Video, v.index, label, &v.title, &v.language);
        row.kept = !alone;
        rows.push(row);
    }
    let mut new = Row::new(
        job,
        Kind::New,
        0,
        tf(
            "New track, boosted voices: {format}",
            &[("format", &job.encoding().name)],
        ),
        &job.settings.track_title(job.out_channels()),
        &job.stream.language,
    );
    new.kept = true;
    rows.push(new);
    let kept = kept_audio(job);
    for a in &info.audio {
        let label = tf(
            "Original track {n}: {codec} {layout}",
            &[
                ("n", &(a.audio_index + 1)),
                ("codec", &a.codec),
                ("layout", &a.layout),
            ],
        );
        let mut row = Row::new(
            job,
            Kind::Audio,
            a.audio_index,
            label,
            &a.title,
            &a.language,
        );
        row.kept = kept.iter().any(|k| k.audio_index == a.audio_index);
        rows.push(row);
    }
    let kept = kept_subtitles(job, language);
    for sub in &info.subtitles {
        let label = tf(
            "Subtitles {n}: {codec}",
            &[
                ("n", &(sub.index + 1)),
                ("codec", &sub.codec.trim_end_matches("_subtitle")),
            ],
        );
        let mut row = Row::new(
            job,
            Kind::Subtitle,
            sub.index,
            label,
            &sub.title,
            &sub.language,
        );
        row.kept = !alone && kept.iter().any(|k| k.index == sub.index);
        rows.push(row);
    }
    rows
}

/// What to say in the window about the format of the output file; empty when
/// it keeps everything.
pub fn format_note(format: Option<FileFormat>) -> String {
    match format {
        Some(f) if f.is_matroska() => String::new(),
        Some(f) if f.only_new_track() => tf(
            "{format} does not keep the names of the tracks: choose MKV or MKA to keep them.",
            &[("format", &f.short())],
        ),
        Some(f) => {
            let mut note = tf(
                "{format} keeps the names, but some players do not show them. MKV is the safest choice.",
                &[("format", &f.short())],
            );
            if f == FileFormat::Mov {
                note = format!(
                    "{note} {}",
                    t("MOV does not know every language: Galician, for example, is not kept.")
                );
            }
            note
        }
        None => {
            t("This format may not keep the names of the tracks. MKV is the safest choice.").into()
        }
    }
}

/// Whether the names can be changed: a format that holds the new track alone
/// has no room for them.
pub fn editable(format: Option<FileFormat>) -> bool {
    !format.is_some_and(|f| f.only_new_track())
}

/// The ffmpeg options that write the name and the language of a track, `to`
/// its place in the output file ("a:0"). Only what differs from the copy
/// ffmpeg makes by itself.
fn options(format: Option<FileFormat>, row: &Row, source_language: &str, to: &str) -> Vec<String> {
    let key = format!("-metadata:s:{to}");
    let mut a = Vec::new();
    let renamed = row.name != row.original_name;
    if editable(format) && (renamed || !row.name.is_empty()) {
        a.extend([key.clone(), format!("title={}", row.name)]);
        if matches!(format, Some(FileFormat::Mp4 | FileFormat::Mov)) {
            // The other place where players look for the name in these
            // formats. MOV writes its length in one byte.
            let mut end = row.name.len().min(255);
            while !row.name.is_char_boundary(end) {
                end -= 1;
            }
            a.extend([key.clone(), format!("handler_name={}", &row.name[..end])]);
        }
    }
    let changed = row.language != row.original_language;
    let language = if changed {
        &row.language
    } else {
        source_language
    };
    let code = format.map_or(s(language), |f| f.language_code(language));
    // The new track has no language that ffmpeg could copy.
    if !language.is_empty() && (changed || row.kind == Kind::New || code != language) {
        a.extend([key, format!("language={code}")]);
    }
    a
}

/// The options for every track written, in the order of the output file.
pub fn metadata(job: &Job, language: &str) -> Vec<String> {
    let format = FileFormat::of(&job.output);
    let rows = rows(job, language);
    let find = |kind, index| rows.iter().find(|r| r.kind == kind && r.index == index);
    let mut a = Vec::new();
    let mut add = |kind, index, source: &str, to: String| {
        if let Some(row) = find(kind, index).filter(|r| r.kept) {
            a.extend(options(format, row, source, &to));
        }
    };
    for v in &job.info.videos {
        add(Kind::Video, v.index, &v.language, format!("v:{}", v.index));
    }
    add(Kind::New, 0, &job.stream.language, s("a:0"));
    for (i, o) in kept_audio(job).iter().enumerate() {
        add(
            Kind::Audio,
            o.audio_index,
            &o.language,
            format!("a:{}", i + 1),
        );
    }
    for (i, o) in kept_subtitles(job, language).iter().enumerate() {
        add(Kind::Subtitle, o.index, &o.language, format!("s:{i}"));
    }
    a
}

/// For the log: one line per track changed that is written in the file.
pub fn changes(job: &Job, language: &str) -> Vec<String> {
    if !editable(FileFormat::of(&job.output)) {
        return Vec::new();
    }
    rows(job, language)
        .iter()
        .filter(|r| r.kept)
        .filter(|r| r.name != r.original_name || r.language != r.original_language)
        .map(|r| {
            tf(
                "Track changed: {track} → “{name}” [{language}]",
                &[
                    ("track", &r.label),
                    ("name", &r.name),
                    ("language", &r.language),
                ],
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffmpeg::{AudioStream, MediaInfo, SubtitleStream, VideoStream};
    use crate::settings::Settings;

    fn job(output: &str) -> Job {
        let audio = |audio_index, codec: &str, language: &str, title: &str| AudioStream {
            audio_index,
            codec: codec.into(),
            channels: 6,
            sample_rate: 48000,
            language: language.into(),
            title: title.into(),
            ..Default::default()
        };
        let sub = |index, codec: &str, language: &str| SubtitleStream {
            index,
            codec: codec.into(),
            language: language.into(),
            ..Default::default()
        };
        Job {
            input: "film.mkv".into(),
            info: MediaInfo {
                has_video: true,
                has_extras: true,
                videos: vec![VideoStream {
                    title: "rip by X".into(),
                    ..Default::default()
                }],
                audio: vec![audio(0, "truehd", "eng", ""), audio(1, "ac3", "fr", "VF")],
                subtitles: vec![sub(0, "hdmv_pgs_subtitle", "eng"), sub(1, "subrip", "fre")],
                ..Default::default()
            },
            stream: audio(1, "ac3", "fr", "VF"),
            output: output.into(),
            settings: Settings::default(),
            tracks: Vec::new(),
        }
    }

    fn row(job: &Job, kind: Kind, index: usize) -> Row {
        let all = rows(job, "en");
        all.into_iter()
            .find(|r| r.kind == kind && r.index == index)
            .unwrap()
    }

    #[test]
    fn a_change_is_only_what_differs() {
        let j = job("out.mkv");
        let new = row(&j, Kind::New, 0);
        assert_eq!(
            (new.name.as_str(), new.language.as_str()),
            ("5.1 boosted voices", "fre")
        );
        assert_eq!(new.edit("5.1 boosted voices", "fre"), None);
        let e = new.edit(" 5.1 boosted voices ", "eng").unwrap();
        assert_eq!((e.name, e.language.as_deref()), (None, Some("eng")));
        // An emptied name is a change too.
        let video = row(&j, Kind::Video, 0);
        assert_eq!(video.edit("", "und").unwrap().name.as_deref(), Some(""));
    }

    #[test]
    fn writes_the_changes_on_the_right_tracks() {
        let mut j = job("out.mkv");
        let untouched = metadata(&j, "en").join(" ");
        assert_eq!(
            untouched,
            "-metadata:s:v:0 title=rip by X -metadata:s:a:0 title=5.1 boosted voices \
             -metadata:s:a:0 language=fr -metadata:s:a:2 title=VF"
        );
        assert!(changes(&j, "en").is_empty());
        j.tracks = vec![
            row(&j, Kind::Video, 0).edit("", "jpn").unwrap(),
            row(&j, Kind::Audio, 1)
                .edit("Français\nVFF", "fre")
                .unwrap(),
            row(&j, Kind::Subtitle, 1).edit("Complets", "und").unwrap(),
        ];
        let args = metadata(&j, "en").join("|");
        assert!(args.contains("-metadata:s:v:0|title=|-metadata:s:v:0|language=jpn"));
        assert!(args.contains("-metadata:s:a:2|title=Français VFF"));
        assert!(args.contains("-metadata:s:s:1|title=Complets|-metadata:s:s:1|language=und"));
        assert_eq!(changes(&j, "en").len(), 3);
        // MP4 keeps neither TrueHD nor PGS: the places move.
        j.output = "out.mp4".into();
        assert!(!row(&j, Kind::Audio, 0).kept && !row(&j, Kind::Subtitle, 0).kept);
        let args = metadata(&j, "en").join("|");
        assert!(
            args.contains("-metadata:s:a:1|handler_name=Français VFF|-metadata:s:a:1|language=fre")
        );
        assert!(args.contains("-metadata:s:s:0|title=Complets") && !args.contains("s:s:1"));
        assert!(args.contains("-metadata:s:v:0|title=|-metadata:s:v:0|handler_name=|"));
        // Alone in its file, the new track has a language but no name.
        j.output = "out.m4a".into();
        assert_eq!(metadata(&j, "en"), ["-metadata:s:a:0", "language=fre"]);
        assert!(changes(&j, "en").is_empty());
    }

    #[test]
    fn long_names_stay_readable_in_mov() {
        let mut j = job("out.mov");
        j.tracks = vec![row(&j, Kind::New, 0).edit(&"é".repeat(200), "fre").unwrap()];
        let args = metadata(&j, "en");
        let handler = args
            .iter()
            .find(|a| a.starts_with("handler_name=é"))
            .unwrap();
        assert_eq!(handler.trim_start_matches("handler_name="), "é".repeat(127));
    }

    #[test]
    fn languages_are_recognised_however_they_are_written() {
        for code in ["fre", "fra", "fr", "FR-ca", " fre "] {
            assert_eq!(canonical(code), "fre");
        }
        assert_eq!(canonical(""), "und");
        assert_eq!(canonical("bre"), "bre");
        let mut j = job("out.mkv");
        j.info.audio[0].language = "bre".into();
        let list = languages(&rows(&j, "en"));
        assert_eq!(list[0].0, "und");
        assert_eq!(list[1].0, "ara");
        assert!(list.contains(&("bre".into(), "bre".into())));
        let mut codes: Vec<&String> = list.iter().map(|l| &l.0).collect();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), list.len());
    }

    #[test]
    fn says_what_the_format_does_with_the_names() {
        assert_eq!(format_note(Some(FileFormat::Mkv)), "");
        assert!(format_note(Some(FileFormat::Flac)).contains("MKA"));
        assert!(format_note(Some(FileFormat::Mov)).contains("Galician"));
        assert!(!format_note(None).is_empty());
        assert!(!editable(Some(FileFormat::Mp3)) && editable(None));
    }
}
