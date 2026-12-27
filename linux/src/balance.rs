//! Voice levelling: measures each line of dialogue on the separated voice,
//! raises the quiet ones and lowers the loud ones by shares of their distance
//! to the usual level of the dialogue. The gain is constant during a line and
//! glides between two lines, unlike that of a compressor, which follows every
//! syllable.

use crate::i18n::t;
use crate::pipeline::Progress;
use crate::separate::MODEL_SR;
use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

/// The level is measured on steps of 50 ms.
const STEP: usize = MODEL_SR as usize / 20;
pub const STEP_S: f64 = 0.05;
/// Rate of the gain file: a whole fraction of MODEL_SR, to stay aligned.
pub const GAIN_SR: u32 = MODEL_SR / 100;

/// Below this level (LUFS), never a voice.
const SILENCE: f32 = -65.0;
/// Further below the usual level than this, what is left in the separated
/// voice is rather breath and remains of music: not raised.
const VOICE_RANGE: f32 = 30.0;
/// A pause this long (in steps) can separate two lines.
const PAUSE: usize = 5;
/// Neighbours closer than this in time (s) and in level (dB) are one line:
/// the inflexions of a sentence are left alone.
const SAME_LINE_S: f64 = 1.0;
const SAME_LINE_DB: f32 = 6.0;
/// A quiet scrap shorter than this (s) is the end of a sentence, not a whisper.
const SCRAP_S: f64 = 0.5;
/// Raising a voice also raises its breath and the flaws of the separation.
pub const MAX_RAISE: f32 = 10.0;
pub const MAX_LOWER: f32 = 10.0;
/// Shortest glide from one line to the next, and glide to and from the
/// original level around a long silence (s).
const GLIDE: f64 = 0.3;
const LONG_GLIDE: f64 = 0.7;
const LONG_SILENCE: f64 = 2.0;
/// Speech needed for the usual level to mean something (s).
const ENOUGH_SPEECH: f64 = 8.0;

/// A stretch of speech of one level.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub start: f64,
    pub end: f64,
    /// LUFS (K-weighted, measured on the speech only).
    pub level: f32,
}

impl Line {
    pub fn length(&self) -> f64 {
        self.end - self.start
    }
    /// Its steps in what `measure` gives.
    pub fn steps(&self) -> std::ops::Range<usize> {
        (self.start / STEP_S).round() as usize..(self.end / STEP_S).round() as usize
    }
}

/// Second-order filter.
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    z: [f64; 2],
}

impl Biquad {
    fn run(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

/// The two filters of ITU-R BS.1770 (what the ear perceives), for `sr`.
fn k_weighting(sr: f64) -> [Biquad; 2] {
    let k = (std::f64::consts::PI * 1_681.974_450_955_533 / sr).tan();
    let q = 0.707_175_236_955_419_6;
    let vh = 10f64.powf(3.999_843_853_973_347 / 20.0);
    let vb = vh.powf(0.499_666_774_154_541_6);
    let a0 = 1.0 + k / q + k * k;
    let shelf = Biquad {
        b: [
            (vh + vb * k / q + k * k) / a0,
            2.0 * (k * k - vh) / a0,
            (vh - vb * k / q + k * k) / a0,
        ],
        a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
        z: [0.0; 2],
    };
    let k = (std::f64::consts::PI * 38.135_470_876_024_44 / sr).tan();
    let q = 0.500_327_037_323_877_3;
    let a0 = 1.0 + k / q + k * k;
    let high_pass = Biquad {
        b: [1.0, -2.0, 1.0],
        a: [2.0 * (k * k - 1.0) / a0, (1.0 - k / q + k * k) / a0],
        z: [0.0; 2],
    };
    [shelf, high_pass]
}

/// Measures sound given piece by piece: the K-weighted power of each step.
pub struct Meter {
    filters: [Biquad; 2],
    sum: f64,
    count: usize,
    pub steps: Vec<f64>,
}

impl Default for Meter {
    fn default() -> Self {
        Meter {
            filters: k_weighting(MODEL_SR as f64),
            sum: 0.0,
            count: 0,
            steps: Vec::new(),
        }
    }
}

impl Meter {
    pub fn push(&mut self, x: f32) {
        let [shelf, high_pass] = &mut self.filters;
        self.sum += high_pass.run(shelf.run(x as f64)).powi(2);
        self.count += 1;
        if self.count == STEP {
            self.end();
        }
    }
    /// Ends the current step, even incomplete.
    fn end(&mut self) {
        if self.count > 0 {
            self.steps.push(self.sum / self.count as f64);
        }
        (self.sum, self.count) = (0.0, 0);
    }
}

pub fn lufs(power: f64) -> f32 {
    (-0.691 + 10.0 * power.max(1e-12).log10()) as f32
}

pub fn mean(values: impl Iterator<Item = f64>) -> f64 {
    let (n, sum) = values.fold((0usize, 0.0), |(n, s), v| (n + 1, s + v));
    if n == 0 { 0.0 } else { sum / n as f64 }
}

/// Power of each step of a voice file (raw f32 mono at MODEL_SR).
pub fn measure(voice: &Path, progress: &Progress) -> Result<Vec<f64>> {
    let mut file = BufReader::with_capacity(1 << 20, File::open(voice)?);
    let mut meter = Meter::default();
    let mut bytes = Vec::with_capacity(STEP * 4);
    loop {
        bytes.clear();
        (&mut file).take(STEP as u64 * 4).read_to_end(&mut bytes)?;
        if bytes.len() < 4 {
            meter.end();
            return Ok(meter.steps);
        }
        if progress.cancelled() {
            bail!(t("stopped by the user"));
        }
        for c in bytes.chunks_exact(4) {
            meter.push(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
        }
    }
}

/// The lines of dialogue found in the steps of `measure`.
pub fn lines(steps: &[f64]) -> Vec<Line> {
    // The level of the dialogue, as BS.1770 does: the mean without what is
    // silent, then without what is far below that mean.
    let above = |limit: f32| mean(steps.iter().copied().filter(|&p| lufs(p) > limit));
    let dialogue = lufs(above(lufs(above(SILENCE)) - 10.0));
    let gate = (dialogue - VOICE_RANGE).max(SILENCE);

    let mut found: Vec<(usize, usize)> = Vec::new();
    for (i, _) in steps.iter().enumerate().filter(|(_, p)| lufs(**p) > gate) {
        match found.last_mut() {
            Some((_, end)) if i - *end < PAUSE => *end = i + 1,
            _ => found.push((i, i + 1)),
        }
    }
    let level = |(a, b): (usize, usize)| {
        let powers = &steps[a..b];
        // Without the short pauses inside the line.
        let floor = mean(powers.iter().copied()) / 10.0;
        lufs(mean(powers.iter().copied().filter(|&p| p >= floor)))
    };
    // Loud enough, but too short to be a word: a click, a remain of an effect.
    found.retain(|(a, b)| b - a > 2);

    let mut merged: Vec<(usize, usize)> = Vec::new();
    for piece in found {
        if let Some(last) = merged.last_mut() {
            let close = ((piece.0 - last.1) as f64) * STEP_S < SAME_LINE_S;
            let below = level(*last) - level(piece);
            let scrap = (piece.1 - piece.0) as f64 * STEP_S < SCRAP_S;
            if close && (below.abs() < SAME_LINE_DB || (scrap && below > 0.0)) {
                last.1 = piece.1;
                continue;
            }
        }
        merged.push(piece);
    }
    merged
        .into_iter()
        .map(|piece| Line {
            start: piece.0 as f64 * STEP_S,
            end: piece.1 as f64 * STEP_S,
            level: level(piece),
        })
        .collect()
}

/// The usual level of the dialogue: half of the speech is above, half below.
/// A mean would follow the shouts. None with too little speech to tell.
pub fn usual_level(lines: &[Line]) -> Option<f32> {
    let total: f64 = lines.iter().map(Line::length).sum();
    if total < ENOUGH_SPEECH {
        return None;
    }
    let mut sorted = lines.to_vec();
    sorted.sort_by(|a, b| a.level.total_cmp(&b.level));
    let mut sum = 0.0;
    sorted
        .iter()
        .find(|l| {
            sum += l.length();
            sum >= total / 2.0
        })
        .map(|l| l.level)
}

/// Shares (%) of the distance to the usual level that are taken away. Two of
/// them, because the compressor that follows already holds the shouts back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shares {
    pub raise_quiet: f32,
    pub lower_loud: f32,
}

impl Shares {
    pub fn any(self) -> bool {
        self.raise_quiet > 0.0 || self.lower_loud > 0.0
    }
}

/// Gain (dB) of a line.
pub fn gain(line: &Line, usual: f32, shares: Shares) -> f32 {
    let below = usual - line.level;
    let share = if below > 0.0 {
        shares.raise_quiet
    } else {
        shares.lower_loud
    };
    (below * share.clamp(0.0, 100.0) / 100.0).clamp(-MAX_LOWER, MAX_RAISE)
}

/// Loudness of all the lines together, once levelled. None without a line.
pub fn loudness(lines: &[Line], usual: f32, shares: Shares) -> Option<f32> {
    let level = |l: &Line| l.level + gain(l, usual, shares);
    let over = |limit: f32| {
        let (mut time, mut power) = (0.0, 0.0);
        for l in lines.iter().filter(|l| level(l) > limit) {
            time += l.length();
            power += l.length() * 10f64.powf(level(l) as f64 / 10.0);
        }
        (time > 0.0).then(|| (10.0 * (power / time).log10()) as f32)
    };
    over(over(f32::NEG_INFINITY)? - 10.0)
}

/// The gain over `duration` seconds: raw f32 factors at GAIN_SR.
pub fn curve(lines: &[Line], usual: f32, shares: Shares, duration: f64) -> Vec<f32> {
    // (time, dB) points, joined by straight lines.
    let mut points: Vec<(f64, f32)> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let g = gain(l, usual, shares);
        let from = match i.checked_sub(1).map(|p| lines[p].end) {
            Some(end) if l.start - end < LONG_SILENCE => {
                // From one line to the next, over the pause between them.
                let middle = (end + l.start) / 2.0;
                let half = ((l.start - end) / 2.0).max(GLIDE / 2.0);
                if let Some(last) = points.last_mut() {
                    last.0 = middle - half;
                }
                middle + half
            }
            previous => {
                // Silence or music: back to the original level.
                if let Some(end) = previous {
                    points.push((end + LONG_GLIDE, 0.0));
                }
                points.push((l.start - LONG_GLIDE - STEP_S, 0.0));
                l.start - STEP_S
            }
        };
        points.push((from, g));
        points.push((l.end, g));
    }
    if let Some(&(end, _)) = points.last() {
        points.push((end + LONG_GLIDE, 0.0));
    }
    // Pauses shorter than the glide can put two points in the wrong order.
    for i in 1..points.len() {
        points[i].0 = points[i].0.max(points[i - 1].0);
    }
    let mut next = 0;
    // One second more: the sound must never end with this file.
    (0..((duration + 1.0) * GAIN_SR as f64) as usize)
        .map(|i| {
            let at = i as f64 / GAIN_SR as f64;
            while next < points.len() && points[next].0 <= at {
                next += 1;
            }
            let db = match (next.checked_sub(1).map(|p| points[p]), points.get(next)) {
                (Some(a), Some(b)) => a.1 + (b.1 - a.1) * ((at - a.0) / (b.0 - a.0)) as f32,
                _ => 0.0,
            };
            crate::dsp::db(db)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn both(share: f32) -> Shares {
        Shares {
            raise_quiet: share,
            lower_loud: share,
        }
    }

    /// Steps of speech or silence: (seconds, level in LUFS).
    fn steps(parts: &[(f64, f32)]) -> Vec<f64> {
        let power = |l: f32| 10f64.powf((l as f64 + 0.691) / 10.0);
        parts
            .iter()
            .flat_map(|&(s, l)| vec![power(l); (s / STEP_S).round() as usize])
            .collect()
    }

    fn gain_at(curve: &[f32], at: f64) -> f32 {
        20.0 * curve[(at * GAIN_SR as f64) as usize].log10()
    }

    #[test]
    fn half_the_distance_between_lines_is_left() {
        // Normal, whisper, normal, shout, normal.
        let film = steps(&[
            (4.0, -25.0),
            (0.6, -90.0),
            (2.0, -40.0),
            (0.6, -90.0),
            (4.0, -25.0),
            (0.6, -90.0),
            (2.0, -15.0),
            (0.6, -90.0),
            (4.0, -25.0),
        ]);
        let lines = lines(&film);
        assert_eq!(lines.len(), 5, "{lines:?}");
        let usual = usual_level(&lines).unwrap();
        assert!((usual + 25.0).abs() < 0.1);
        let c = curve(&lines, usual, both(50.0), 18.4);
        assert!(gain_at(&c, 2.0).abs() < 0.1);
        assert!((gain_at(&c, 5.6) - 7.5).abs() < 0.1);
        assert!((gain_at(&c, 12.8) + 5.0).abs() < 0.1);
        // The quiet lines alone: the shout keeps its level.
        let quiet = Shares {
            raise_quiet: 50.0,
            lower_loud: 0.0,
        };
        assert!((gain(&lines[1], usual, quiet) - 7.5).abs() < 0.1);
        assert_eq!(gain(&lines[3], usual, quiet), 0.0);
        // Never more than the limit, and nothing at 0 %.
        assert_eq!(gain(&lines[1], usual, both(100.0)), MAX_RAISE);
        assert!(
            curve(&lines, usual, both(0.0), 18.4)
                .iter()
                .all(|&g| g == 1.0)
        );
        // The gain glides: no jump from one point to the next.
        assert!(
            c.windows(2)
                .all(|w| (20.0 * (w[1] / w[0]).log10()).abs() < 0.2)
        );
        assert_eq!(c.len(), (19.4 * GAIN_SR as f64) as usize);
    }

    #[test]
    fn a_sentence_keeps_its_inflexions_and_silence_its_level() {
        let lines = lines(&steps(&[
            (1.0, -90.0),
            (2.0, -25.0),
            (0.3, -90.0),
            (2.0, -29.0),
            (0.3, -90.0),
            (0.3, -38.0), // the last word, said lower
            (6.0, -90.0),
            (2.0, -40.0),
            (3.0, -90.0),
        ]));
        assert_eq!(lines.len(), 2, "{lines:?}");
        let c = curve(&lines, -25.0, both(50.0), 16.9);
        // Back to the original level in the long silence, then up again
        // before the first word of the whisper.
        assert_eq!(gain_at(&c, 9.0), 0.0);
        assert!((gain_at(&c, 11.9) - 7.5).abs() < 0.2);
        assert_eq!(gain_at(&c, 16.0), 0.0);
    }

    #[test]
    fn remains_of_music_are_not_raised() {
        let lines = lines(&steps(&[(10.0, -25.0), (5.0, -60.0), (2.0, -25.0)]));
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(lines.iter().all(|l| l.level > -26.0));
    }

    #[test]
    fn too_little_speech_gives_no_level() {
        assert_eq!(usual_level(&lines(&steps(&[(3.0, -25.0)]))), None);
        assert_eq!(loudness(&[], -25.0, both(50.0)), None);
        assert!(curve(&[], -25.0, both(50.0), 1.0).iter().all(|&g| g == 1.0));
    }

    #[test]
    fn the_level_is_the_one_ffmpeg_measures() {
        // BS.1770: a sine of 997 Hz at 0 dBFS, on one channel, is -3.01 LUFS.
        let file = std::env::temp_dir().join(format!("boost-voices-k-{}", std::process::id()));
        let sine: Vec<u8> = (0..MODEL_SR * 2)
            .flat_map(|i| {
                let w = 2.0 * std::f64::consts::PI * 997.0 / MODEL_SR as f64;
                ((i as f64 * w).sin() as f32).to_le_bytes()
            })
            .collect();
        std::fs::write(&file, sine).unwrap();
        let steps = measure(&file, &Progress::default()).unwrap();
        std::fs::remove_file(&file).unwrap();
        assert_eq!(steps.len(), 40);
        assert!((lufs(steps[20]) + 3.01).abs() < 0.05, "{}", lufs(steps[20]));
    }
}
