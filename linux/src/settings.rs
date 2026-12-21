use crate::i18n::t;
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

    pub codec: Codec,
    pub keep_original_audio: bool,
    /// Empty = the translated default name.
    pub track_title: String,
    /// "system", "en", "fr", "de" or "es" (applied at the next start).
    pub language: String,
    pub model_path: PathBuf,
    pub work_dir: PathBuf,
    /// Number format of the model on the graphics card.
    pub precision: Precision,
    /// Interface theme: "system", "dark" or "light".
    pub theme: String,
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
pub enum Codec {
    Ac3,
    Eac3,
    Flac,
}

impl Codec {
    pub const ALL: [Codec; 3] = [Codec::Ac3, Codec::Eac3, Codec::Flac];
    pub fn label(self) -> &'static str {
        match self {
            Codec::Ac3 => t("AC3 640 kb/s (plays everywhere)"),
            Codec::Eac3 => t("E-AC3 1024 kb/s (better quality)"),
            Codec::Flac => t("FLAC (lossless, large file)"),
        }
    }
    pub fn args(self) -> Vec<String> {
        let v: &[&str] = match self {
            Codec::Ac3 => &["-c:a:0", "ac3", "-b:a:0", "640k"],
            Codec::Eac3 => &["-c:a:0", "eac3", "-b:a:0", "1024k"],
            Codec::Flac => &["-c:a:0", "flac", "-sample_fmt:a:0", "s32"],
        };
        v.iter().map(|s| s.to_string()).collect()
    }
}

impl Settings {
    /// Title of the new audio track.
    pub fn track_title(&self) -> String {
        if self.track_title.trim().is_empty() {
            t("5.1 boosted voices").into()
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
            codec: Codec::Ac3,
            keep_original_audio: true,
            track_title: String::new(),
            language: "system".into(),
            model_path: default_model_path(),
            work_dir: default_work_dir(),
            precision: Precision::Auto,
            theme: "system".into(),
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

impl Settings {
    pub fn load() -> Self {
        config_file()
            .and_then(|p| std::fs::read(p).ok())
            .or_else(|| old_config_file().and_then(|p| std::fs::read(p).ok()))
            .and_then(|b| serde_json::from_slice::<Settings>(&b).ok())
            .map(|mut s| {
                // The program may have moved (archive, .deb, AppImage).
                if !s.model_path.exists() {
                    s.model_path = default_model_path();
                }
                s
            })
            .unwrap_or_default()
    }
    pub fn save(&self) {
        if let Some(p) = config_file() {
            if let Some(d) = p.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            if let Ok(b) = serde_json::to_vec_pretty(self) {
                let _ = std::fs::write(p, b);
            }
        }
    }
}
