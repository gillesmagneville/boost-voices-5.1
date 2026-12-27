//! Settings suggested for a file, for those who do not want to look for them.
//! Samples of the file are separated (`pipeline::analyse`); this module keeps
//! what was measured on them (`Measures`), chooses the settings (`suggest`) and
//! explains them (`explain`).
//!
//! What is aimed at does not depend on loudspeakers nor on a room, only on
//! differences of level inside the file:
//! - the ambiance about 14 LU below the voices while people speak. Torcoli et
//!   al. (JAES 67-12, 2019) recommend 10 LU at least over music, and found that
//!   listeners who are not sound engineers prefer 4 LU more;
//! - the file as a whole at most 5 LU louder than its dialogue (EBU R 128 s4,
//!   for films heard in a living room);
//! - quiet lines not much below the others, some difference being left.

use crate::balance::{self, Line, Meter, Shares, lufs, mean};
use crate::i18n::{t, tf};
use crate::report;
use crate::separate::MODEL_SR;
use crate::settings::Settings;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

/// Samples of 6 seconds (one block of the model): 6 minutes of a film.
pub const SAMPLES: usize = 60;
/// Speech needed to suggest anything (s).
const ENOUGH_SPEECH: f64 = 8.0;

/// Voice above ambiance during the dialogue (LU).
const CLEAR: f32 = 14.0;
/// The Centre and the other channels each take half of that ambiance.
const CLEAR_CENTRE: f32 = CLEAR + 3.0;
/// Share of the dialogue that must be this clear: the rest is under explosions.
const MOST: f64 = 0.75;
/// Whole file above its dialogue, at most (LU).
const LOUDER_FILE: f32 = 5.0;
/// Distance to the usual level left to the quietest and loudest lines (dB).
const QUIET_LEFT: f32 = 6.0;
const LOUD_LEFT: f32 = 8.0;

/// The compressor suggested: gentler than the original one (3:1, 250 ms),
/// whose gain is heard moving inside the lines.
const RATIO: f32 = 2.0;
const RELEASE_MS: f32 = 500.0;
/// How much it holds the voice back (dB): what is in the Centre between two
/// lines is that much louder than during them.
const HELD_BACK: f32 = 8.0;
/// Weight of the rear channels in a loudness (BS.1770).
const REAR: f64 = 1.41;

/// The voices of 250 to 630 Hz and of 2 to 5 kHz: the difference (dB) in
/// ordinary speech (average spectrum of Byrne et al., 1994).
const ORDINARY_TONE: f32 = 14.0;

/// Measures the channels around the Centre, sample by sample.
pub struct Around {
    channels: usize,
    /// Stereo: half the difference of the two channels. 5.1 and 7.1: every
    /// channel but the Centre and the LFE. Mono: nothing.
    meters: Vec<Meter>,
}

impl Around {
    pub fn new(channels: usize) -> Self {
        let count = match channels {
            1 => 0,
            2 => 1,
            n => n - 2,
        };
        Around {
            channels,
            meters: (0..count).map(|_| Meter::default()).collect(),
        }
    }
    pub fn push(&mut self, sound: &[f32]) {
        for frame in sound.chunks_exact(self.channels) {
            match self.channels {
                1 => {}
                2 => self.meters[0].push(0.5 * (frame[0] - frame[1])),
                _ => {
                    let others = frame[..2].iter().chain(&frame[4..]);
                    for (meter, x) in self.meters.iter_mut().zip(others) {
                        meter.push(*x);
                    }
                }
            }
        }
    }
    /// Power of these channels at a step, before the ducking and the final
    /// levels. `ambiance`: that of the separated ambiance. From stereo and
    /// mono, they are those of the 5.1 built (`upmix_graph`): the terms with
    /// both the ambiance and the difference cancel out between left and right.
    fn power(&self, step: usize, ambiance: f64) -> f64 {
        let at = |m: &Meter| m.steps.get(step).copied().unwrap_or(0.0);
        match self.channels {
            1 => (1.0 + REAR * 0.245) * ambiance,
            2 => (2.0 + REAR * 0.18) * ambiance + (2.0 + REAR * 1.62) * at(&self.meters[0]),
            _ => {
                let (fronts, rears) = self.meters.split_at(2);
                fronts.iter().map(at).sum::<f64>() + REAR * rears.iter().map(at).sum::<f64>()
            }
        }
    }
    /// What covers the voice in the original, for a voice counted once.
    fn original(&self, step: usize, ambiance: f64) -> f64 {
        match self.channels {
            1 => ambiance,
            2 => ambiance + self.meters[0].steps.get(step).copied().unwrap_or(0.0),
            _ => ambiance + self.power(step, ambiance),
        }
    }
}

/// A line of dialogue and what is heard with it (LUFS).
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Spoken {
    line: Line,
    /// Ambiance of the Centre, and the channels around it.
    centre: f32,
    around: f32,
    /// All the ambiance of the original.
    original: f32,
}

/// What was measured on the samples.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Measures {
    version: u32,
    channels: usize,
    /// Length of the samples (s).
    listened: f64,
    lines: Vec<Spoken>,
    /// Without speech, by stretches of 0.4 s: Centre and around (LUFS).
    silent: Vec<(f32, f32)>,
    /// Low voice above high voice (dB).
    tone: f32,
}

/// Changed with what is measured: older measurements are then made again.
const VERSION: u32 = 1;

impl Measures {
    /// `voice`, `ambiance`: the steps (`balance::measure`) of the separated files.
    pub fn new(
        voice: &[f64],
        ambiance: &[f64],
        around: &Around,
        lines: &[Line],
        tone: f32,
    ) -> Self {
        let ambiance_at = |i: usize| ambiance.get(i).copied().unwrap_or(0.0);
        let mut silent_steps: Vec<bool> = vec![true; voice.len()];
        let spoken = lines
            .iter()
            .map(|line| {
                let steps = line.steps().start..line.steps().end.min(voice.len());
                silent_steps[steps.clone()].fill(false);
                let level = |f: &dyn Fn(usize) -> f64| lufs(mean(steps.clone().map(f)));
                Spoken {
                    line: *line,
                    centre: level(&ambiance_at),
                    around: level(&|i| around.power(i, ambiance_at(i))),
                    original: level(&|i| around.original(i, ambiance_at(i))),
                }
            })
            .collect();
        let silent: Vec<usize> = (0..voice.len()).filter(|&i| silent_steps[i]).collect();
        Measures {
            version: VERSION,
            channels: around.channels,
            listened: voice.len() as f64 * balance::STEP_S,
            lines: spoken,
            silent: silent
                .chunks(8)
                .map(|c| {
                    (
                        lufs(mean(c.iter().map(|&i| ambiance_at(i)))),
                        lufs(mean(c.iter().map(|&i| around.power(i, ambiance_at(i))))),
                    )
                })
                .collect(),
            tone,
        }
    }
    pub fn read(json: &[u8]) -> Option<Self> {
        serde_json::from_slice::<Measures>(json)
            .ok()
            .filter(|m| m.version == VERSION)
    }
    fn lines(&self) -> Vec<Line> {
        self.lines.iter().map(|l| l.line).collect()
    }
    fn speech(&self) -> f64 {
        self.lines.iter().map(|l| l.line.length()).sum()
    }
    /// The value under which a `share` of the dialogue is.
    fn quantile(&self, share: f64, value: impl Fn(&Spoken) -> f32) -> f32 {
        let mut values: Vec<(f32, f64)> = self
            .lines
            .iter()
            .map(|l| (value(l), l.line.length()))
            .collect();
        values.sort_by(|a, b| a.0.total_cmp(&b.0));
        let limit = share * self.speech();
        let mut sum = 0.0;
        values
            .iter()
            .find(|(_, length)| {
                sum += length;
                sum >= limit
            })
            .or(values.last())
            .map_or(0.0, |v| v.0)
    }
    /// How far below and above the usual level the quiet and loud lines are.
    fn spread(&self, usual: f32) -> (f32, f32) {
        let level = |l: &Spoken| l.line.level;
        (
            usual - self.quantile(0.1, level),
            self.quantile(0.9, level) - usual,
        )
    }
}

/// How bright the voices are: their level from 250 to 630 Hz above that from
/// 2 to 5 kHz (dB), in the lines of a voice file (raw f32 mono at MODEL_SR).
pub fn tone(voice: &Path, lines: &[Line]) -> Result<f32> {
    let mut bytes = Vec::new();
    BufReader::new(File::open(voice)?).read_to_end(&mut bytes)?;
    let step = MODEL_SR as f64 * balance::STEP_S;
    let (mut low, mut high) = (0.0, 0.0);
    for line in lines {
        let place = |s: usize| ((s as f64 * step) as usize * 4).min(bytes.len());
        let steps = line.steps();
        let sound: Vec<f64> = bytes[place(steps.start)..place(steps.end)]
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]) as f64)
            .collect();
        low += band_energy(&sound, 250.0, 630.0);
        high += band_energy(&sound, 2000.0, 5000.0);
    }
    Ok((10.0 * (low.max(1e-12) / high.max(1e-12)).log10()) as f32)
}

/// Energy of `sound` between two frequencies, by blocks of 2048 samples.
fn band_energy(sound: &[f64], from: f64, to: f64) -> f64 {
    const SIZE: usize = 2048;
    let bin = MODEL_SR as f64 / SIZE as f64;
    let fft = realfft::RealFftPlanner::<f64>::new().plan_fft_forward(SIZE);
    let mut spectrum = fft.make_output_vec();
    let mut energy = 0.0;
    for part in sound.chunks_exact(SIZE) {
        let mut windowed: Vec<f64> = part
            .iter()
            .enumerate()
            .map(|(i, x)| {
                x * (std::f64::consts::PI * i as f64 / SIZE as f64)
                    .sin()
                    .powi(2)
            })
            .collect();
        if fft.process(&mut windowed, &mut spectrum).is_ok() {
            energy += spectrum[(from / bin) as usize..=(to / bin) as usize]
                .iter()
                .map(|c| c.norm_sqr())
                .sum::<f64>();
        }
    }
    energy
}

/// The levels after the processing, as far as they can be foreseen: checked
/// against real exports (see PROJECT_CONTEXT.md).
struct Forecast<'a> {
    measures: &'a Measures,
    usual: f32,
    shares: Shares,
    /// Loudness of the voices once processed.
    voice: f32,
    /// Gain of the Centre during the dialogue.
    gain: f32,
}

impl Forecast<'_> {
    /// Level of a line against the usual one, once levelled.
    fn gap(&self, l: &Spoken) -> f32 {
        l.line.level + balance::gain(&l.line, self.usual, self.shares) - self.usual
    }
    /// What the compressor adds to a line, compared with a usual one: it holds
    /// the quiet ones back less. It works on the whole Centre, so that the
    /// ambiance heard under a quiet line rises with it.
    fn compressor(&self, l: &Spoken) -> f32 {
        (self.gap(l) * (1.0 / RATIO - 1.0)).min(HELD_BACK)
    }
    /// A line after the processing.
    fn line(&self, l: &Spoken) -> f32 {
        self.voice + self.gap(l) + self.compressor(l)
    }
    /// The ambiance above the voice (dB) that `MOST` of the dialogue stays under.
    fn covered(&self, ambiance: Option<f32>, around: Option<f32>) -> f32 {
        let power = |db: f32| 10f64.powf(db as f64 / 10.0);
        self.measures.quantile(MOST, |l| {
            let centre = ambiance.map_or(0.0, |a| {
                power(l.centre + self.gain + self.compressor(l) + a)
            });
            let around = around.map_or(0.0, |a| power(l.around + a));
            (10.0 * (centre + around).max(1e-12).log10()) as f32 - self.line(l)
        })
    }
    /// Loudness of the whole file (BS.1770, with its gates) above the voices.
    fn file_above_voice(&self, ambiance: Option<f32>, level: f32) -> f32 {
        let power = |db: f32| 10f64.powf(db as f64 / 10.0);
        let mut parts: Vec<(f64, f64)> = self
            .measures
            .lines
            .iter()
            .map(|l| (l.line.length(), power(self.line(l))))
            .collect();
        parts.extend(self.measures.silent.iter().map(|&(centre, around)| {
            let centre = ambiance.map_or(0.0, |a| power(centre + self.gain + HELD_BACK + a));
            (0.4, centre + power(around + level))
        }));
        let over = |limit: f64| {
            let kept = parts.iter().filter(|(_, p)| *p > limit);
            let (time, sum) = kept.fold((0.0, 0.0), |(t, s), (d, p)| (t + d, s + d * p));
            sum / f64::max(time, 1e-9)
        };
        let loudness = over(over(power(-70.0)) / 10.0);
        (10.0 * loudness.max(1e-12).log10()) as f32 - self.voice
    }
}

/// The values from `first` down to `last`, by steps of 1 dB: the first that
/// is `enough`, else the last.
fn lowered(first: i32, last: i32, enough: impl Fn(f32) -> bool) -> f32 {
    (last..=first)
        .rev()
        .map(|v| v as f32)
        .find(|&v| enough(v))
        .unwrap_or(last as f32)
}

/// A share in %, by steps of 5, that leaves `left` dB out of `gap`.
fn share(gap: f32, left: f32, most: f32) -> f32 {
    let needed = 100.0 * (1.0 - left / gap.max(left));
    ((needed / 5.0).round() * 5.0).min(most)
}

/// `current` with every setting that touches the sound of the voices and of
/// the ambiance chosen for the file. What depends on the equipment or on taste
/// (channels, formats, tracks, quality) is left alone. None with too little
/// speech to tell.
pub fn suggest(m: &Measures, current: &Settings) -> Option<Settings> {
    let lines = m.lines();
    let usual = balance::usual_level(&lines).filter(|_| m.speech() >= ENOUGH_SPEECH)?;
    let (below, above) = m.spread(usual);
    let shares = Shares {
        raise_quiet: share(below, QUIET_LEFT, 70.0),
        lower_loud: share(above, LOUD_LEFT, 50.0),
    };
    let original = Settings::default();
    let voice = original.loudness2_lufs + original.voice_ceiling_db - original.voice_limit_db;
    let f = Forecast {
        measures: m,
        usual,
        shares,
        voice,
        gain: voice - balance::loudness(&lines, usual, shares)?,
    };
    // From stereo and mono, the Centre built holds the voices alone.
    let upmix = m.channels <= 2;
    let ambiance_db = if upmix {
        original.ambiance_db
    } else {
        lowered(-8, -20, |a| f.covered(Some(a), None) <= -CLEAR_CENTRE)
    };
    let ambiance = (!upmix).then_some(ambiance_db);
    let level = lowered(-3, -8, |v| f.file_above_voice(ambiance, v) <= LOUDER_FILE);
    let duck_db = lowered(-3, -18, |d| f.covered(ambiance, Some(level + d)) <= -CLEAR);
    let quietest = m.quantile(0.1, |l| f.line(l));
    let mut final_db = original.final_db;
    for c in [0, 1, 4, 5] {
        final_db[c] = level;
    }
    // The bass follows the other channels.
    final_db[3] = level - original.final_db[0];
    Some(Settings {
        ambiance_db,
        raise_quiet: shares.raise_quiet,
        lower_loud: shares.lower_loud,
        eq_enabled: true,
        eq_points: original.eq_points,
        // Dull voices get more of it, bright ones less.
        eq_strength: ((50.0 + 4.0 * (m.tone - ORDINARY_TONE)) / 5.0)
            .round()
            .clamp(6.0, 14.0)
            * 5.0,
        voice_processing: true,
        loudness1_lufs: original.loudness1_lufs,
        comp_threshold_db: original.comp_threshold_db,
        comp_ratio: RATIO,
        comp_knee_db: original.comp_knee_db,
        comp_attack_ms: original.comp_attack_ms,
        comp_release_ms: RELEASE_MS,
        loudness2_lufs: original.loudness2_lufs,
        voice_limit_db: original.voice_limit_db,
        voice_ceiling_db: original.voice_ceiling_db,
        duck_enabled: true,
        duck_db,
        // Low enough for the quietest lines, pauses between words included.
        duck_threshold_db: (quietest - 16.0).round().clamp(-48.0, -36.0),
        // Fewer rises and falls of the ambiance between two lines.
        duck_max_pause: 2.5,
        duck_fade_down: original.duck_fade_down,
        duck_fade_up: 1.0,
        limiter_db: original.limiter_db,
        final_db,
        ..current.clone()
    })
}

/// What the analysis found and what it suggests, to show to the user.
pub fn explain(m: &Measures, current: &Settings, suggested: Option<&Settings>) -> String {
    let minutes = |s: f64| crate::hms(s);
    let mut parts = vec![tf(
        "{speech} of dialogue found in {listened} of samples spread over the file.",
        &[
            ("speech", &minutes(m.speech())),
            ("listened", &minutes(m.listened)),
        ],
    )];
    let Some(suggested) = suggested else {
        parts.push(t("This is too little to choose settings: yours have not been changed.").into());
        return parts.join("\n\n");
    };
    let clear = m.quantile(0.5, |l| l.line.level - l.original);
    let clear = clear.round() as i32;
    let n = [("n", &clear as &dyn std::fmt::Display)];
    let mut found = vec![if clear >= CLEAR as i32 {
        tf(
            "• The voices already stand out well: {n} dB above the ambiance.",
            &n,
        )
    } else if clear >= 7 {
        tf(
            "• The ambiance is rather loud: the voices are only {n} dB above it.",
            &n,
        )
    } else if clear > 0 {
        tf(
            "• The ambiance partly covers the voices, which are only {n} dB above it.",
            &n,
        )
    } else {
        t("• The ambiance covers the voices: it is as loud as they are, or louder.").into()
    }];
    if let Some(usual) = balance::usual_level(&m.lines()) {
        let (below, above) = m.spread(usual);
        found.push(tf(
            "• The quiet lines are {below} dB below the usual level of the voices, the loud ones {above} dB above it.",
            &[
                ("below", &format!("{below:.0}")),
                ("above", &format!("{above:.0}")),
            ],
        ));
    }
    parts.push(found.join("\n"));
    let changes = report::changes(current, suggested);
    if changes.is_empty() {
        parts.push(t("Your settings already suit this file.").into());
        return parts.join("\n\n");
    }
    parts.push(format!(
        "{}\n{}",
        t("Suggested settings (current value → suggested value):"),
        changes
            .iter()
            .map(|c| format!("• {c}"))
            .collect::<Vec<_>>()
            .join("\n")
    ));
    parts.push(
        t("They aim at clear dialogue in an ordinary, quiet room. It is a starting point: listen to an excerpt, then change what you like. They suit this file only: analyse each file.")
            .into(),
    );
    parts.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn power(level: f32) -> f64 {
        10f64.powf((level as f64 + 0.691) / 10.0)
    }

    /// Lines of 3 s, one second apart, of these levels; the ambiance of the
    /// Centre and each channel around it have a constant level.
    fn film(channels: usize, levels: &[f32], centre: f32, each: f32) -> Measures {
        let mut voice = Vec::new();
        for &l in levels {
            voice.extend(vec![power(l); 60]);
            voice.extend(vec![0.0; 20]);
        }
        let mut around = Around::new(channels);
        for m in &mut around.meters {
            m.steps = vec![power(each); voice.len()];
        }
        let ambiance = vec![power(centre); voice.len()];
        let lines = balance::lines(&voice);
        Measures::new(&voice, &ambiance, &around, &lines, ORDINARY_TONE)
    }

    fn suggested(m: &Measures) -> Settings {
        suggest(m, &Settings::default()).unwrap()
    }

    #[test]
    fn the_louder_the_ambiance_the_more_it_is_lowered() {
        let lines = [-27.0; 10];
        let quiet = suggested(&film(6, &lines, -60.0, -60.0));
        let medium = suggested(&film(6, &lines, -36.0, -30.0));
        let loud = suggested(&film(6, &lines, -27.0, -20.0));
        // A file already clear keeps its ambiance.
        assert_eq!((quiet.ambiance_db, quiet.duck_db), (-8.0, -3.0));
        assert_eq!((quiet.raise_quiet, quiet.lower_loud), (0.0, 0.0));
        assert!(medium.duck_db < quiet.duck_db && loud.duck_db < medium.duck_db);
        assert!(loud.ambiance_db < medium.ambiance_db);
        assert!(loud.duck_db >= -18.0 && loud.ambiance_db >= -20.0);
    }

    #[test]
    fn the_ambiance_rises_with_the_quiet_lines() {
        // A third of the dialogue is quiet: `MOST` counts it.
        let mut levels = [-27.0; 12];
        for i in [1, 4, 7, 10] {
            levels[i] = -39.0;
        }
        let even = suggested(&film(6, &[-27.0; 12], -36.0, -60.0));
        let quiet = suggested(&film(6, &levels, -36.0, -60.0));
        // 6 dB below the others after `raise_quiet`: 3 dB for the compressor
        // on the voice, 3 dB on the ambiance.
        assert!(
            quiet.ambiance_db <= even.ambiance_db - 5.0,
            "{} {}",
            quiet.ambiance_db,
            even.ambiance_db
        );
    }

    #[test]
    fn a_file_of_a_lower_level_needs_less_ducking() {
        // The processing brings the voices to the same level in both, and
        // leaves the other channels at theirs.
        let a = suggested(&film(6, &[-20.0; 10], -33.0, -24.0));
        let b = suggested(&film(6, &[-30.0; 10], -43.0, -34.0));
        assert_eq!(a.ambiance_db, b.ambiance_db);
        assert!(a.duck_db < b.duck_db, "{} {}", a.duck_db, b.duck_db);
    }

    #[test]
    fn whispers_are_raised_more_than_shouts_are_lowered() {
        let m = film(
            6,
            &[-25.0, -25.0, -45.0, -25.0, -12.0, -25.0, -45.0, -12.0],
            -50.0,
            -50.0,
        );
        let s = suggested(&m);
        assert_eq!(s.raise_quiet, 70.0);
        assert!(s.lower_loud > 0.0 && s.lower_loud < s.raise_quiet);
        assert!(s.duck_threshold_db < -36.0);
    }

    #[test]
    fn loud_scenes_lower_the_other_channels() {
        let mut m = film(6, &[-30.0; 10], -60.0, -60.0);
        assert_eq!(suggested(&m).final_db, Settings::default().final_db);
        m.silent = vec![(-60.0, -2.0); 100];
        let s = suggested(&m);
        assert_eq!(s.final_db, [-8.0, -8.0, 0.0, -5.0, -8.0, -8.0]);
    }

    #[test]
    fn stereo_and_mono_keep_the_ambiance_of_the_centre() {
        for channels in [1, 2] {
            let s = suggested(&film(channels, &[-20.0; 10], -20.0, -26.0));
            assert_eq!(s.ambiance_db, Settings::default().ambiance_db);
            assert!(s.duck_db <= -6.0, "{channels}: {}", s.duck_db);
        }
    }

    #[test]
    fn what_is_not_about_the_voices_is_left_alone() {
        let current = Settings {
            channels: crate::settings::Channels::Stereo,
            overlap: 2,
            keep_original_audio: false,
            duck_db: -30.0,
            ..Default::default()
        };
        let s = suggest(&film(6, &[-27.0; 10], -40.0, -40.0), &current).unwrap();
        assert_eq!(
            (s.channels, s.overlap, s.keep_original_audio),
            (current.channels, 2, false)
        );
        assert_ne!(s.duck_db, -30.0);
    }

    #[test]
    fn too_little_speech_changes_nothing() {
        let m = film(6, &[-27.0; 2], -40.0, -40.0);
        assert!(suggest(&m, &Settings::default()).is_none());
        assert!(suggest(&film(6, &[], -40.0, -40.0), &Settings::default()).is_none());
        let text = explain(&m, &Settings::default(), None);
        assert!(text.contains("too little"), "{text}");
    }

    #[test]
    fn measurements_are_kept_and_explained() {
        let m = film(6, &[-27.0; 10], -30.0, -35.0);
        let again = Measures::read(&serde_json::to_vec(&m).unwrap()).unwrap();
        assert_eq!(suggested(&m), suggested(&again));
        assert!(Measures::read(b"{}").is_none());
        let current = Settings::default();
        let text = explain(&m, &current, suggest(&m, &current).as_ref());
        assert!(
            text.contains("Reduction during dialogue: -12 dB →"),
            "{text}"
        );
        let s = suggested(&m);
        let text = explain(&m, &s, Some(&s));
        assert!(text.contains("already suit"), "{text}");
    }
}
