//! Sample-level processing done in Rust: Audacity-compatible auto-duck,
//! look-ahead peak limiter, final gains.

use std::collections::VecDeque;

pub fn db(v: f32) -> f32 {
    10f32.powf(v / 20.0)
}

/// Duck regions in samples, computed exactly like Audacity's Auto Duck
/// (100-sample RMS window, maximum pause, outer fades, no inner fades).
pub struct Ducker {
    regions: Vec<(i64, i64)>,
    amount_db: f32,
    fade_down: f64,
    fade_up: f64,
    cursor: usize,
}

pub struct DuckDetector {
    threshold: f64,
    window: [f32; 100],
    pos: usize,
    sum: f64,
    start: i64,
    end: i64,
    min_pause: i64,
    in_region: bool,
    region_start: i64,
    pause: i64,
    out_down: i64,
    out_up: i64,
    pub regions: Vec<(i64, i64)>,
}

impl DuckDetector {
    pub fn new(
        sr: f64,
        total: i64,
        threshold_db: f32,
        max_pause: f32,
        fade_down: f32,
        fade_up: f32,
    ) -> Self {
        let t = db(threshold_db) as f64;
        let max_pause = (max_pause as f64).max((fade_down + fade_up) as f64);
        let out_down = (fade_down as f64 * sr).round() as i64;
        let out_up = (fade_up as f64 * sr).round() as i64;
        DuckDetector {
            threshold: t * t * 100.0,
            window: [0.0; 100],
            pos: 0,
            sum: 0.0,
            start: out_down,
            end: total - out_up,
            min_pause: (max_pause * sr).round() as i64,
            in_region: false,
            region_start: 0,
            pause: 0,
            out_down,
            out_up,
            regions: Vec::new(),
        }
    }

    /// Feeds control samples starting at absolute sample index `at`.
    pub fn feed(&mut self, at: i64, x: &[f32]) {
        for (k, &v) in x.iter().enumerate() {
            let i = at + k as i64;
            if i < self.start || i >= self.end {
                continue;
            }
            self.sum -= self.window[self.pos] as f64;
            self.window[self.pos] = v * v;
            self.sum += self.window[self.pos] as f64;
            self.pos = (self.pos + 1) % 100;
            let over = self.sum > self.threshold;
            if over {
                self.pause = 0;
                if !self.in_region {
                    self.in_region = true;
                    self.region_start = i;
                }
            } else if self.in_region {
                self.pause += 1;
                if self.pause >= self.min_pause {
                    self.regions.push((
                        self.region_start - self.out_down,
                        i - self.pause + self.out_up,
                    ));
                    self.in_region = false;
                }
            }
        }
    }

    pub fn finish(mut self) -> Vec<(i64, i64)> {
        if self.in_region {
            self.regions.push((
                self.region_start - self.out_down,
                self.end - self.pause + self.out_up,
            ));
        }
        self.regions
    }
}

impl Ducker {
    pub fn new(
        regions: Vec<(i64, i64)>,
        sr: f64,
        amount_db: f32,
        fade_down: f32,
        fade_up: f32,
    ) -> Self {
        Ducker {
            regions,
            amount_db,
            fade_down: ((fade_down as f64 * sr).round()).max(1.0),
            fade_up: ((fade_up as f64 * sr).round()).max(1.0),
            cursor: 0,
        }
    }
    pub fn none() -> Self {
        Ducker {
            regions: Vec::new(),
            amount_db: 0.0,
            fade_down: 1.0,
            fade_up: 1.0,
            cursor: 0,
        }
    }
    /// Linear gain at absolute sample `i` (calls must be in increasing order).
    pub fn gain(&mut self, i: i64) -> f32 {
        while self.cursor < self.regions.len() && self.regions[self.cursor].1 <= i {
            self.cursor += 1;
        }
        let mut g_db = 0.0f32;
        let mut k = self.cursor;
        while k < self.regions.len() && self.regions[k].0 <= i {
            let (s, e) = self.regions[k];
            if i >= s && i < e {
                let down = (self.amount_db as f64 / self.fade_down * (i - s) as f64) as f32;
                let up = (self.amount_db as f64 / self.fade_up * (e - i) as f64) as f32;
                let g = down.max(up).max(self.amount_db);
                g_db += g;
            }
            k += 1;
        }
        if g_db == 0.0 { 1.0 } else { db(g_db) }
    }
}

/// Look-ahead peak limiter with a fixed delay (so channels with different
/// look-ahead stay aligned). Gain never lets a sample exceed `ceiling`.
pub struct Limiter {
    ceiling: f32,
    la: usize,
    delay: usize,
    release_coef: f32,
    input: VecDeque<f32>,
    mins: VecDeque<(usize, f32)>,
    minvals: VecDeque<f32>,
    avg_sum: f64,
    gains: VecDeque<f32>,
    n: usize,
    env: f32,
}

impl Limiter {
    /// `delay` must be at least the look-ahead in samples; use the largest
    /// look-ahead of all channels so that they stay aligned.
    pub fn new(sr: f64, ceiling_db: f32, lookahead_ms: f32, release_ms: f32, delay: usize) -> Self {
        let la = Self::lookahead(sr, lookahead_ms);
        Limiter {
            ceiling: db(ceiling_db),
            la,
            delay: delay.max(la),
            release_coef: 1.0 - (-1.0 / (release_ms as f64 / 1000.0 * sr).max(1.0)).exp() as f32,
            input: VecDeque::new(),
            mins: VecDeque::new(),
            minvals: VecDeque::new(),
            avg_sum: 0.0,
            gains: VecDeque::new(),
            n: 0,
            env: 1.0,
        }
    }

    pub fn lookahead(sr: f64, lookahead_ms: f32) -> usize {
        ((lookahead_ms as f64 / 1000.0 * sr).round() as usize).max(1)
    }

    /// Pushes one sample; returns the limited sample `delay` samples later
    /// (None while the delay line fills). Feed `delay` zeros at the end.
    pub fn process(&mut self, x: f32) -> Option<f32> {
        let a = x.abs();
        let g = if a > self.ceiling {
            self.ceiling / a
        } else {
            1.0
        };
        let idx = self.n;
        self.n += 1;
        self.input.push_back(x);
        while let Some(&(_, v)) = self.mins.back() {
            if v >= g {
                self.mins.pop_back();
            } else {
                break;
            }
        }
        self.mins.push_back((idx, g));
        if idx >= self.la {
            // min of required gains over [k, k + la] for k = idx - la
            let k = idx - self.la;
            while let Some(&(j, _)) = self.mins.front() {
                if j < k {
                    self.mins.pop_front();
                } else {
                    break;
                }
            }
            let m = self.mins.front().map(|&(_, v)| v).unwrap_or(1.0);
            // average of those minima over [k - la, k]: never above the gain required at k
            self.minvals.push_back(m);
            self.avg_sum += m as f64;
            if self.minvals.len() > self.la + 1 {
                self.avg_sum -= self.minvals.pop_front().unwrap() as f64;
            }
            let avg = (self.avg_sum / self.minvals.len() as f64) as f32;
            self.gains.push_back(avg.min(1.0));
        }
        if self.input.len() > self.delay {
            let s = self.input.pop_front().unwrap();
            let target = self.gains.pop_front().unwrap_or(1.0);
            let rel = self.env + (1.0 - self.env) * self.release_coef;
            self.env = target.min(rel);
            let y = s * self.env;
            return Some(if y.abs() > self.ceiling {
                y.signum() * self.ceiling
            } else {
                y
            });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limiter_never_exceeds_ceiling_and_keeps_length() {
        let sr = 48000.0;
        let delay = Limiter::lookahead(sr, 10.0);
        let mut l = Limiter::new(sr, -1.0, 5.0, 50.0, delay);
        let x: Vec<f32> = (0..48000)
            .map(|i| 2.0 * (i as f32 * 0.05).sin() * if i % 9000 < 300 { 1.0 } else { 0.2 })
            .collect();
        let mut y = Vec::new();
        for &v in x.iter().chain(std::iter::repeat(&0.0).take(delay)) {
            if let Some(o) = l.process(v) {
                y.push(o);
            }
        }
        assert_eq!(y.len(), x.len());
        let ceiling = db(-1.0);
        assert!(y.iter().all(|v| v.abs() <= ceiling + 1e-6));
        // quiet parts far from peaks pass unchanged
        let k = 8500;
        assert!(
            (y[k] - x[k]).abs() <= 0.03 * x[k].abs() + 1e-4,
            "{} vs {}",
            y[k],
            x[k]
        );
    }

    #[test]
    fn ducker_matches_audacity_shape() {
        let sr = 1000.0;
        let mut d = Ducker::new(vec![(1000, 3000)], sr, -12.0, 0.4, 0.5);
        assert_eq!(d.gain(500), 1.0);
        assert!((d.gain(1200) - db(-6.0)).abs() < 1e-4); // halfway through the 400-sample fade
        assert!((d.gain(2000) - db(-12.0)).abs() < 1e-6);
        assert!((d.gain(2750) - db(-6.0)).abs() < 1e-4); // halfway through the 500-sample fade
        assert_eq!(d.gain(3000), 1.0);
    }

    #[test]
    fn detector_finds_a_spoken_region() {
        let sr = 1000.0;
        let mut det = DuckDetector::new(sr, 10000, -36.0, 1.5, 0.4, 0.5);
        let x: Vec<f32> = (0..10000)
            .map(|i| if (3000..5000).contains(&i) { 0.5 } else { 0.0 })
            .collect();
        det.feed(0, &x);
        let r = det.finish();
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].0, 3000 - 400);
        // the 100-sample RMS window keeps the region open 99 samples after the signal stops
        assert!((r[0].1 - (5000 + 99 + 500)).abs() <= 1, "{:?}", r);
    }
}
