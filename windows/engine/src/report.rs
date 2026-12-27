//! What the log says at the start of each task: the film, the track and every
//! setting used, so that a saved log is enough to find good settings again or
//! to look for a problem.

use crate::i18n::{t, tf};
use crate::pipeline::{Job, Progress};
use crate::settings::{Settings, channel_names};
use crate::{hms, version};

/// Logs the task `action` (the name of its button) and what it works with.
/// `excerpt`: where the excerpt starts, in seconds, when there is only one.
pub fn log_start(job: &Job, action: &str, excerpt: Option<f64>, progress: &Progress) {
    progress.log(&text(job, action, excerpt));
}

fn text(job: &Job, action: &str, excerpt: Option<f64>) -> String {
    let mut lines = vec![
        format!("══ {action} · Boost voices 5.1 {}", version()),
        format!("{} {}", t("File to process:"), job.input.display()),
        format!("{} {}", t("Audio track:"), job.stream.describe()),
    ];
    if let Some(start) = excerpt {
        lines.push(format!(
            "{} {} ({} s)",
            t("Excerpt from:"),
            hms(start),
            job.settings.excerpt_seconds
        ));
    } else {
        lines.push(format!("{} {}", t("Output file:"), job.output.display()));
    }
    lines.push(t("Settings used:").into());
    lines.extend(settings_lines(&job.settings));
    lines.join("\n    ")
}

/// One line per setting; those changed also say their original value.
fn settings_lines(s: &Settings) -> Vec<String> {
    let original = Settings::default();
    rows(s)
        .into_iter()
        .zip(rows(&original))
        .map(|((name, value), (_, original))| {
            if value == original {
                format!("  {name} {value}")
            } else {
                let was = tf("original value: {value}", &[("value", &original)]);
                format!("  {name} {value} ({was})")
            }
        })
        .collect()
}

/// "Setting: before → after" for each setting that differs.
pub fn changes(before: &Settings, after: &Settings) -> Vec<String> {
    rows(before)
        .into_iter()
        .zip(rows(after))
        .filter(|((_, a), (_, b))| a != b)
        .map(|((name, a), (_, b))| format!("{name} {a} → {b}"))
        .collect()
}

/// The name and the value of every setting that touches the result. No `..`
/// in the pattern: a new setting does not compile until it is dealt with here.
fn rows(s: &Settings) -> Vec<(&'static str, String)> {
    let Settings {
        ambiance_db,
        overlap,
        use_gpu,
        eq_enabled,
        eq_points,
        eq_strength,
        raise_quiet,
        lower_loud,
        voice_processing,
        loudness1_lufs,
        comp_threshold_db,
        comp_ratio,
        comp_knee_db,
        comp_attack_ms,
        comp_release_ms,
        loudness2_lufs,
        voice_limit_db,
        voice_ceiling_db,
        duck_enabled,
        duck_db,
        duck_threshold_db,
        duck_max_pause,
        duck_fade_down,
        duck_fade_up,
        limiter_db,
        final_db,
        codec,
        bitrate,
        keep_original_audio,
        forced_subtitles,
        keep_other_subtitles,
        channels,
        track_title: _,
        precision,
        // The extension of the output file decides.
        video_format: _,
        sound_format: _,
        // Said elsewhere in the log, or without effect on the result.
        excerpt_seconds: _,
        work_dir: _,
        model_path: _,
        ignored_model: _,
        language: _,
        theme: _,
    } = s;
    let yes = |b: &bool| String::from(if *b { t("yes") } else { t("no") });
    let db = |v: &f32| format!("{v} dB");
    let lufs = |v: &f32| format!("{v} LUFS");
    let ms = |v: &f32| format!("{v} ms");
    let secs = |v: &f32| format!("{v} s");
    // The window does not change the curve: written only when a settings file does.
    let curve = if *eq_points == Settings::default().eq_points {
        String::new()
    } else {
        let points: Vec<String> = eq_points
            .iter()
            .map(|(hz, gain)| format!("{hz} Hz {gain:+}"))
            .collect();
        format!(" [{}]", points.join(", "))
    };
    vec![
        (t("Ambiance kept in the Centre:"), db(ambiance_db)),
        (t("Clarity EQ on the voice:"), {
            if *eq_enabled {
                format!("{eq_strength} %{curve}")
            } else {
                yes(eq_enabled)
            }
        }),
        (t("Raise the quiet voices:"), format!("{raise_quiet} %")),
        (t("Lower the loud voices:"), format!("{lower_loud} %")),
        (t("Even voice level:"), yes(voice_processing)),
        (
            t("Voice loudness before compression:"),
            lufs(loudness1_lufs),
        ),
        (t("Compressor threshold:"), db(comp_threshold_db)),
        (t("Compression ratio:"), format!("{comp_ratio} : 1")),
        (t("Compressor knee:"), db(comp_knee_db)),
        (t("Attack:"), ms(comp_attack_ms)),
        (t("Release:"), ms(comp_release_ms)),
        (t("Final voice loudness:"), lufs(loudness2_lufs)),
        (t("Voice limiter threshold:"), db(voice_limit_db)),
        (t("Voice peak level:"), db(voice_ceiling_db)),
        (t("Ducking:"), yes(duck_enabled)),
        (t("Reduction during dialogue:"), db(duck_db)),
        (t("Voice detection threshold:"), db(duck_threshold_db)),
        (
            t("Ducking: longest pause within dialogue:"),
            secs(duck_max_pause),
        ),
        (t("Ducking: fade-down time:"), secs(duck_fade_down)),
        (t("Ducking: fade-up time:"), secs(duck_fade_up)),
        (t("Final levels:"), {
            let levels: Vec<String> = channel_names()
                .iter()
                .zip(final_db)
                .map(|(name, v)| format!("{name} {v}"))
                .collect();
            format!("{} dB", levels.join(", "))
        }),
        (t("Anti-clipping ceiling:"), db(limiter_db)),
        (t("Channels:"), channels.label().into()),
        (t("Audio format:"), codec.short().into()),
        (t("Bit rate:"), bitrate.label().into()),
        (
            t("Separation quality:"),
            String::from(if *overlap >= 4 {
                t("best")
            } else {
                t("fast (2× shorter)")
            }),
        ),
        (t("Graphics card:"), yes(use_gpu)),
        (t("Calculation precision:"), precision.short().into()),
        (t("Original audio tracks kept:"), yes(keep_original_audio)),
        (
            t("Forced subtitles shown by default:"),
            yes(forced_subtitles),
        ),
        (t("Other subtitles kept:"), yes(keep_other_subtitles)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_every_setting_and_what_was_changed() {
        let lines = settings_lines(&Settings {
            duck_db: -7.5,
            ..Default::default()
        });
        let changed: Vec<&String> = lines
            .iter()
            .filter(|l| l.contains("original value"))
            .collect();
        assert_eq!(
            changed,
            ["  Reduction during dialogue: -7.5 dB (original value: -12 dB)"]
        );
        assert!(lines.contains(&"  Compression ratio: 3 : 1".to_string()));
        let mut levels = Settings::default();
        levels.final_db[5] = -5.0;
        assert!(settings_lines(&levels).iter().any(|l| {
            l.contains("Rear right -5 dB (original value:") && l.contains("Rear right -3 dB)")
        }));
    }
}
