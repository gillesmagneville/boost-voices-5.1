use crate::ffmpeg::AudioStream;
use crate::format::FileFormat;
use crate::i18n::{t, tf};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub fn channel_names() -> [&'static str; 6] {
    [
        t("Front left"),
        t("Front right"),
        t("Centre"),
        t("LFE (bass)"),
        t("Rear left"),
        t("Rear right"),
    ]
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// Level of music + effects kept in the Centre, in dB (−12 = original tool).
    pub ambiance_db: f32,
    /// 4 = as the original tool, 2 = twice as fast.
    pub overlap: usize,
    pub use_gpu: bool,

    pub eq_enabled: bool,
    /// (frequency Hz, gain dB) points of the voice EQ curve.
    pub eq_points: Vec<(f32, f32)>,
    /// Strength of the EQ curve in % (100 = the curve as given).
    pub eq_strength: f32,
    /// Shares (%) of the distance between a line and the usual level of the
    /// dialogue that are taken away, for the lines below and above it (see
    /// `balance`). 0 = lines left as they are.
    pub raise_quiet: f32,
    pub lower_loud: f32,
    pub voice_processing: bool,
    pub loudness1_lufs: f32,
    pub comp_threshold_db: f32,
    pub comp_ratio: f32,
    pub comp_knee_db: f32,
    pub comp_attack_ms: f32,
    pub comp_release_ms: f32,
    pub loudness2_lufs: f32,
    pub voice_limit_db: f32,
    pub voice_ceiling_db: f32,

    pub duck_enabled: bool,
    pub duck_db: f32,
    pub duck_threshold_db: f32,
    pub duck_max_pause: f32,
    pub duck_fade_down: f32,
    pub duck_fade_up: f32,

    /// Peak ceiling of the per-channel limiter, in dBFS.
    pub limiter_db: f32,
    /// Final level of each channel, applied after every effect (dB).
    pub final_db: [f32; 6],

    /// Format of the output file for a film, and for sound without picture:
    /// the extension of its default name. The export goes by that extension.
    pub video_format: FileFormat,
    pub sound_format: FileFormat,
    /// Number of channels of the new track.
    pub channels: Channels,
    pub codec: Codec,
    /// Bit rate of the new track (AC3 and E-AC3).
    pub bitrate: Bitrate,
    pub keep_original_audio: bool,
    /// Forced subtitles in the language of the interface: first subtitles,
    /// shown by default.
    pub forced_subtitles: bool,
    /// With `forced_subtitles`, when the film has some: keep the others.
    pub keep_other_subtitles: bool,
    /// Empty = the translated default name.
    pub track_title: String,
    /// "system", "en", "fr", "de" or "es" (applied at the next start).
    pub language: String,
    /// The separation model: the one supplied with the program. Never saved,
    /// so that a settings file cannot point to an old copy of it.
    #[serde(skip_serializing)]
    pub model_path: PathBuf,
    /// Another model found in a settings file of a version up to 1.6, which
    /// saved the path: not used, only named in the log.
    #[serde(skip)]
    pub ignored_model: Option<PathBuf>,
    pub work_dir: PathBuf,
    /// Number format of the model on the graphics card.
    pub precision: Precision,
    /// Interface theme: "system", "dark" or "light".
    pub theme: String,
    /// Length of the excerpt to listen to or to export, in seconds.
    pub excerpt_seconds: u32,
}

/// Number format used by the separation model. Each variant is its own
/// ONNX file next to the fp32 model (see `Precision::model_file`).
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum Precision {
    /// A short speed test on this computer picks the fastest variant.
    #[default]
    Auto,
    Fp32,
    /// fp16 everywhere except the GRU layers, kept in fp32.
    Fp16Gru32,
    Fp16,
}

impl Precision {
    pub const ALL: [Precision; 4] = [
        Precision::Auto,
        Precision::Fp32,
        Precision::Fp16Gru32,
        Precision::Fp16,
    ];
    /// The variants a speed test compares, the most precise first.
    pub const VARIANTS: [Precision; 3] = [Precision::Fp32, Precision::Fp16Gru32, Precision::Fp16];

    pub fn label(self) -> &'static str {
        match self {
            Precision::Auto => t("Automatic (speed test on this computer)"),
            Precision::Fp32 => t("fp32 (most precise)"),
            Precision::Fp16Gru32 => t("fp16, GRU layers in fp32"),
            Precision::Fp16 => t("fp16 (fastest on recent graphics cards)"),
        }
    }
    /// Short name, the same in every language.
    pub fn short(self) -> &'static str {
        match self {
            Precision::Auto => "auto",
            Precision::Fp32 => "fp32",
            Precision::Fp16Gru32 => "fp16 (GRU fp32)",
            Precision::Fp16 => "fp16",
        }
    }
    pub fn from_short(s: &str) -> Option<Precision> {
        Precision::ALL.into_iter().find(|p| p.short() == s)
    }
    /// File of this variant: bandit.onnx gives bandit-fp16.onnx and
    /// bandit-fp16-gru32.onnx in the same folder.
    pub fn model_file(self, fp32: &std::path::Path) -> PathBuf {
        let suffix = match self {
            Precision::Auto | Precision::Fp32 => return fp32.to_path_buf(),
            Precision::Fp16Gru32 => "-fp16-gru32",
            Precision::Fp16 => "-fp16",
        };
        let stem = fp32
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "bandit".into());
        fp32.with_file_name(format!("{stem}{suffix}.onnx"))
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Channels {
    /// As many as the processed track.
    Source,
    Stereo,
    C51,
    C71,
}

impl Channels {
    pub const ALL: [Channels; 4] = [
        Channels::C51,
        Channels::Source,
        Channels::Stereo,
        Channels::C71,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Channels::Source => t("as in the original"),
            Channels::Stereo => t("stereo"),
            Channels::C51 => "5.1",
            Channels::C71 => "7.1",
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Codec {
    Ac3,
    Eac3,
    Flac,
}

impl Codec {
    pub const ALL: [Codec; 3] = [Codec::Ac3, Codec::Eac3, Codec::Flac];
    pub fn label(self) -> &'static str {
        match self {
            Codec::Ac3 => t("AC3 (plays everywhere)"),
            Codec::Eac3 => t("E-AC3 (better quality)"),
            Codec::Flac => t("FLAC (lossless, large file)"),
        }
    }
    /// Name, the same in every language.
    pub fn short(self) -> &'static str {
        match self {
            Codec::Ac3 => "AC3",
            Codec::Eac3 => "E-AC3",
            Codec::Flac => "FLAC",
        }
    }
    /// Highest bit rate used, in kb/s; None for a lossless codec.
    fn max_kbps(self) -> Option<u32> {
        match self {
            // The limit of the AC3 format.
            Codec::Ac3 => Some(640),
            Codec::Eac3 => Some(1024),
            Codec::Flac => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Bitrate {
    /// That of the processed track, within what the codec allows.
    Source,
    K640,
    K448,
}

impl Bitrate {
    pub const ALL: [Bitrate; 3] = [Bitrate::Source, Bitrate::K640, Bitrate::K448];
    pub fn label(self) -> &'static str {
        match self {
            Bitrate::Source => t("same as the original track"),
            Bitrate::K640 => "640 kb/s",
            Bitrate::K448 => "448 kb/s",
        }
    }
}

/// Bit rates that can be written for 5.1, in kb/s. Below 384, 5.1 sound
/// suffers too much; it is also the floor for the 5.1 built from a stereo
/// or mono track, whose own bit rate is made for one or two channels.
const KBPS: [u32; 7] = [384, 448, 512, 576, 640, 768, 1024];
/// The same for stereo, and for mono with lower ones.
const KBPS_STEREO: [u32; 6] = [192, 224, 256, 320, 384, 448];
const KBPS_MONO: [u32; 4] = [96, 128, 160, 192];

impl Settings {
    /// How the lines of dialogue are levelled.
    pub fn shares(&self) -> crate::balance::Shares {
        crate::balance::Shares {
            raise_quiet: self.raise_quiet,
            lower_loud: self.lower_loud,
        }
    }
    /// Bit rate of the new track in kb/s, None for a lossless codec.
    /// `source_bps` is that of the processed track, 0 when the film does not
    /// tell: the highest one is then used.
    pub fn kbps(&self, channels: u32, source_bps: u64) -> Option<u32> {
        let max = self.codec.max_kbps()?;
        let (max, rates): (u32, &[u32]) = match channels {
            1 => (192, &KBPS_MONO),
            2 => (448, &KBPS_STEREO),
            _ => (max, &KBPS),
        };
        Some(match self.bitrate {
            Bitrate::K640 => 640,
            Bitrate::K448 => 448,
            Bitrate::Source if source_bps == 0 => max,
            Bitrate::Source => rates
                .iter()
                .copied()
                .filter(|&k| k <= max)
                .min_by_key(|&k| (k as u64 * 1000).abs_diff(source_bps))
                .unwrap_or(max),
        })
    }
    /// What to ask before the export (title, blank line, text) when the new
    /// track should take the bit rate of the processed one and the codec
    /// cannot: the user then chooses 640 or 448 kb/s.
    pub fn bitrate_question(&self, stream: &AudioStream) -> Option<String> {
        let max = self.codec.max_kbps()?;
        let too_high = if stream.bit_rate == 0 {
            // Not told by the film: the lossless codecs are always above.
            ["truehd", "mlp", "dts", "flac", "alac"].contains(&stream.codec.as_str())
                || stream.codec.starts_with("pcm_")
        } else {
            // A little margin: a bit rate measured on the film can be
            // slightly above the nominal one.
            stream.bit_rate > max as u64 * 1010
        };
        if self.bitrate != Bitrate::Source || !too_high {
            return None;
        }
        let mut track = stream.codec.to_uppercase();
        if stream.bit_rate > 0 {
            track += &format!(" {} kb/s", (stream.bit_rate + 500) / 1000);
        }
        Some(tf(
            "Bit rate too high for {codec}\n\nThe track to process ({track}) is above what {codec} allows ({max} kb/s). Choose the bit rate of the new track for this film: 640 kb/s sounds a little better, 448 kb/s is read by more players.",
            &[
                ("codec", &self.codec.short()),
                ("track", &track),
                ("max", &max),
            ],
        ))
    }
    /// ffmpeg options that encode the new track.
    pub fn codec_args(&self, channels: u32, source_bps: u64) -> Vec<String> {
        let mut a: Vec<String> = match self.codec {
            Codec::Ac3 => vec!["-c:a:0", "ac3"],
            Codec::Eac3 => vec!["-c:a:0", "eac3"],
            Codec::Flac => vec!["-c:a:0", "flac", "-sample_fmt:a:0", "s32"],
        }
        .into_iter()
        .map(String::from)
        .collect();
        if let Some(k) = self.kbps(channels, source_bps) {
            a.extend(["-b:a:0".into(), format!("{k}k")]);
        }
        a
    }
    /// Format really written, for the log: "AC3 448 kb/s", "FLAC".
    pub fn format_name(&self, channels: u32, source_bps: u64) -> String {
        match self.kbps(channels, source_bps) {
            Some(k) => format!("{} {k} kb/s", self.codec.short()),
            None => self.codec.short().into(),
        }
    }
    /// Title of the new audio track when the user gave none.
    pub fn default_title(channels: u32) -> &'static str {
        match channels {
            1 => t("Boosted voices, mono"),
            2 => t("Boosted voices, stereo"),
            8 => t("7.1 boosted voices"),
            _ => t("5.1 boosted voices"),
        }
    }
    /// Title of the new audio track.
    pub fn track_title(&self, channels: u32) -> String {
        if self.track_title.trim().is_empty() {
            Self::default_title(channels).into()
        } else {
            self.track_title.clone()
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            ambiance_db: -12.0,
            overlap: 4,
            use_gpu: true,
            eq_enabled: true,
            eq_strength: 50.0,
            raise_quiet: 0.0,
            lower_loud: 0.0,
            eq_points: vec![
                (20.0, -40.0),
                (80.0, -12.0),
                (150.0, -4.0),
                (300.0, -2.0),
                (1000.0, 0.0),
                (2000.0, 3.0),
                (3500.0, 5.0),
                (6000.0, 3.0),
                (8000.0, 0.0),
                (20000.0, 0.0),
            ],
            voice_processing: true,
            loudness1_lufs: -23.0,
            comp_threshold_db: -30.0,
            comp_ratio: 3.0,
            comp_knee_db: 8.0,
            comp_attack_ms: 15.0,
            comp_release_ms: 250.0,
            loudness2_lufs: -18.0,
            voice_limit_db: -3.0,
            voice_ceiling_db: -1.0,
            duck_enabled: true,
            duck_db: -12.0,
            duck_threshold_db: -36.0,
            duck_max_pause: 1.5,
            duck_fade_down: 0.4,
            duck_fade_up: 0.5,
            limiter_db: -1.0,
            final_db: [-3.0, -3.0, 0.0, 0.0, -3.0, -3.0],
            video_format: FileFormat::Mkv,
            sound_format: FileFormat::Mka,
            channels: Channels::C51,
            codec: Codec::Ac3,
            bitrate: Bitrate::Source,
            keep_original_audio: true,
            forced_subtitles: true,
            keep_other_subtitles: true,
            track_title: String::new(),
            language: "system".into(),
            model_path: default_model_path(),
            ignored_model: None,
            work_dir: default_work_dir(),
            precision: Precision::Auto,
            theme: "system".into(),
            excerpt_seconds: 30,
        }
    }
}

fn dirs() -> Option<directories::ProjectDirs> {
    directories::ProjectDirs::from("", "", "boost-voices")
}

pub fn default_model_path() -> PathBuf {
    if let Some(p) = std::env::var_os("BOOST_VOICES_MODEL") {
        return PathBuf::from(p);
    }
    for d in crate::resource_dirs() {
        let p = d.join("bandit.onnx");
        if p.exists() {
            return p;
        }
    }
    dirs()
        .map(|d| d.data_dir().join("bandit.onnx"))
        .unwrap_or_else(|| "bandit.onnx".into())
}

pub fn default_work_dir() -> PathBuf {
    dirs()
        .map(|d| d.cache_dir().to_path_buf())
        .unwrap_or_else(std::env::temp_dir)
}

/// Result of the last speed test of the graphics card.
pub fn speed_test_file() -> Option<PathBuf> {
    dirs().map(|d| d.config_dir().join("speed-test.txt"))
}

fn config_file() -> Option<PathBuf> {
    dirs().map(|d| d.config_dir().join("settings.json"))
}

/// Name used by version 0.1, still read when settings.json does not exist yet.
fn old_config_file() -> Option<PathBuf> {
    dirs().map(|d| d.config_dir().join("reglages.json"))
}

/// The default settings saved by the user, when there are some.
pub fn user_defaults_file() -> Option<PathBuf> {
    dirs().map(|d| d.config_dir().join("defaults.json"))
}

impl Settings {
    /// The user's own default settings, None while none are saved.
    pub fn user_defaults() -> Option<Settings> {
        user_defaults_file()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
    }
    /// These settings with what belongs to this computer and to the
    /// Preferences taken from `current`: never part of the defaults.
    pub fn with_preferences_of(self, current: &Settings) -> Settings {
        Settings {
            language: current.language.clone(),
            theme: current.theme.clone(),
            precision: current.precision,
            model_path: current.model_path.clone(),
            ignored_model: current.ignored_model.clone(),
            work_dir: current.work_dir.clone(),
            excerpt_seconds: current.excerpt_seconds,
            ..self
        }
    }
    /// Uses the model supplied with the program, whatever path the settings
    /// file holds: an old copy may lack the fp16 variants. Another path is
    /// kept only when the program has no model of its own.
    pub fn use_supplied_model(&mut self, supplied: PathBuf) {
        if self.model_path == supplied || (!supplied.exists() && self.model_path.exists()) {
            return;
        }
        let old = std::mem::replace(&mut self.model_path, supplied);
        // Named in the log only if it is really another file: the folder of
        // an AppImage, for example, changes at every start.
        if let (Ok(a), Ok(b)) = (old.canonicalize(), self.model_path.canonicalize()) {
            if a != b {
                self.ignored_model = Some(old);
            }
        }
    }
    /// What to say in the log when a saved model path is not used.
    pub fn ignored_model_note(&self) -> Option<String> {
        self.ignored_model.as_ref().map(|old| {
            tf(
                "The model {old}, saved in the settings by an earlier version, is no longer used: the program uses the one supplied with it ({new}).",
                &[("old", &old.display()), ("new", &self.model_path.display())],
            )
        })
    }
    /// The settings at start-up: the user's defaults, or, while none are
    /// saved, the last settings used.
    pub fn load() -> Self {
        let last = Self::load_last();
        match Self::user_defaults() {
            Some(d) => d.with_preferences_of(&last),
            None => last,
        }
    }
    fn load_last() -> Self {
        config_file()
            .and_then(|p| std::fs::read(p).ok())
            .or_else(|| old_config_file().and_then(|p| std::fs::read(p).ok()))
            .and_then(|b| serde_json::from_slice::<Settings>(&b).ok())
            .map(|mut s| {
                s.use_supplied_model(default_model_path());
                s
            })
            .unwrap_or_default()
    }
    pub fn save(&self) {
        if let Some(p) = config_file() {
            let _ = self.write(&p);
        }
    }
    /// Keeps these settings as the user's defaults (see `load`).
    pub fn save_as_defaults(&self) -> std::io::Result<()> {
        let p = user_defaults_file().ok_or(std::io::ErrorKind::NotFound)?;
        self.write(&p)
    }
    fn write(&self, p: &std::path::Path) -> std::io::Result<()> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(p, serde_json::to_vec_pretty(self)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitrate_follows_the_processed_track() {
        let mut s = Settings::default();
        assert_eq!((s.codec, s.bitrate), (Codec::Ac3, Bitrate::Source));
        for (bps, kbps) in [
            (384_000, 384),
            (448_000, 448),
            (447_968, 448),
            (640_000, 640),
            // DTS, TrueHD: the most AC3 allows.
            (1_509_000, 640),
            (4_000_000, 640),
            // Stereo AAC: enough for the 5.1 track built from it.
            (128_000, 384),
            // Not told by the film.
            (0, 640),
        ] {
            assert_eq!(s.kbps(6, bps), Some(kbps), "{bps}");
        }
        assert_eq!(
            s.codec_args(6, 448_000),
            ["-c:a:0", "ac3", "-b:a:0", "448k"]
        );
        assert_eq!(s.format_name(6, 448_000), "AC3 448 kb/s");
        s.codec = Codec::Eac3;
        assert_eq!(s.kbps(6, 768_000), Some(768));
        assert_eq!(s.kbps(6, 1_509_000), Some(1024));
        assert_eq!(s.kbps(6, 0), Some(1024));
        s.bitrate = Bitrate::K448;
        assert_eq!(s.kbps(6, 1_509_000), Some(448));
        s.bitrate = Bitrate::K640;
        assert_eq!(s.kbps(6, 448_000), Some(640));
        s.codec = Codec::Flac;
        assert_eq!(s.kbps(6, 448_000), None);
        assert!(!s.codec_args(6, 448_000).contains(&"-b:a:0".to_string()));
    }

    #[test]
    fn asks_only_when_the_bitrate_is_too_high() {
        let track = |codec: &str, bit_rate| AudioStream {
            audio_index: 0,
            codec: codec.into(),
            channels: 6,
            layout: "5.1(side)".into(),
            sample_rate: 48000,
            bit_rate,
            language: String::new(),
            title: String::new(),
        };
        let mut s = Settings::default();
        assert!(s.bitrate_question(&track("ac3", 448_000)).is_none());
        assert!(s.bitrate_question(&track("ac3", 640_000)).is_none());
        // Unknown but lossy (AAC in Matroska): nothing to ask.
        assert!(s.bitrate_question(&track("aac", 0)).is_none());
        let q = s.bitrate_question(&track("dts", 1_509_000)).unwrap();
        assert!(q.contains("DTS 1509 kb/s") && q.contains("\n\n"), "{q}");
        assert!(s.bitrate_question(&track("truehd", 0)).is_some());
        s.bitrate = Bitrate::K448;
        assert!(s.bitrate_question(&track("dts", 1_509_000)).is_none());
        s.bitrate = Bitrate::Source;
        s.codec = Codec::Eac3;
        assert!(s.bitrate_question(&track("eac3", 768_000)).is_none());
        assert!(s.bitrate_question(&track("dts", 1_509_000)).is_some());
        s.codec = Codec::Flac;
        assert!(s.bitrate_question(&track("dts", 1_509_000)).is_none());
    }

    #[test]
    fn defaults_leave_the_preferences_alone() {
        let current = Settings {
            language: "fr".into(),
            theme: "dark".into(),
            precision: Precision::Fp16,
            work_dir: "/w".into(),
            duck_db: -3.0,
            ..Default::default()
        };
        let mine = Settings {
            duck_db: -9.0,
            keep_other_subtitles: false,
            ..Default::default()
        };
        let s = mine.with_preferences_of(&current);
        assert_eq!((s.duck_db, s.keep_other_subtitles), (-9.0, false));
        assert_eq!((s.language.as_str(), s.theme.as_str()), ("fr", "dark"));
        assert_eq!(s.precision, Precision::Fp16);
        assert_eq!(s.work_dir, PathBuf::from("/w"));
    }

    #[test]
    fn the_supplied_model_replaces_a_saved_path() {
        let dir = std::env::temp_dir().join(format!("boost-voices-model-{}", std::process::id()));
        let (old, new) = (dir.join("old.onnx"), dir.join("bandit.onnx"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&old, b"old").unwrap();
        let saved = serde_json::json!({ "model_path": old }).to_string();
        let read = || serde_json::from_str::<Settings>(&saved).unwrap();

        // No model supplied (built from source): the saved one is kept.
        let mut s = read();
        s.use_supplied_model(new.clone());
        assert_eq!((&s.model_path, &s.ignored_model), (&old, &None));

        std::fs::write(&new, b"new").unwrap();
        let mut s = read();
        s.use_supplied_model(new.clone());
        assert_eq!(
            (&s.model_path, &s.ignored_model),
            (&new, &Some(old.clone()))
        );
        let note = s.ignored_model_note().unwrap();
        assert!(note.contains("old.onnx") && note.contains("bandit.onnx"));
        // The path is not saved any more.
        assert!(!serde_json::to_string(&s).unwrap().contains("model"));

        // A path that no longer exists is replaced without a word.
        std::fs::remove_file(&old).unwrap();
        let mut s = read();
        s.use_supplied_model(new.clone());
        assert_eq!((&s.model_path, &s.ignored_model), (&new, &None));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn settings_of_an_older_version_get_the_default_bitrate() {
        let s: Settings = serde_json::from_str(r#"{"codec":"Ac3"}"#).unwrap();
        assert_eq!(s.bitrate, Bitrate::Source);
    }
}
