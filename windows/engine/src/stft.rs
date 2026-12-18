//! STFT / iSTFT identical to torch.stft / torch.istft with
//! n_fft = win = 2048, hop = 512, periodic Hann window, center = true,
//! pad_mode = "constant", normalized = true, onesided = true.

use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use std::sync::Arc;

pub const N_FFT: usize = 2048;
pub const HOP: usize = 512;
pub const N_FREQ: usize = N_FFT / 2 + 1;

pub struct Stft {
    window: Vec<f32>,
    fwd: Arc<dyn RealToComplex<f32>>,
    inv: Arc<dyn ComplexToReal<f32>>,
}

impl Stft {
    pub fn new() -> Self {
        let window = (0..N_FFT)
            .map(|n| {
                (0.5 - 0.5 * (2.0 * std::f64::consts::PI * n as f64 / N_FFT as f64).cos()) as f32
            })
            .collect();
        let mut planner = RealFftPlanner::<f32>::new();
        Stft {
            window,
            fwd: planner.plan_fft_forward(N_FFT),
            inv: planner.plan_fft_inverse(N_FFT),
        }
    }

    pub fn n_frames(len: usize) -> usize {
        1 + len / HOP
    }

    /// Returns the spectrogram laid out as [freq][frame][re, im] (C-contiguous),
    /// i.e. the (F, T, 2) part of the model input.
    pub fn forward(&self, x: &[f32]) -> Vec<f32> {
        let len = x.len();
        let t = Self::n_frames(len);
        let pad = N_FFT / 2;
        let scale = 1.0 / (N_FFT as f32).sqrt();
        let mut out = vec![0f32; N_FREQ * t * 2];
        let mut buf = self.fwd.make_input_vec();
        let mut spec = self.fwd.make_output_vec();
        for f in 0..t {
            let start = (f * HOP) as isize - pad as isize;
            for n in 0..N_FFT {
                let idx = start + n as isize;
                let v = if idx >= 0 && (idx as usize) < len {
                    x[idx as usize]
                } else {
                    0.0
                };
                buf[n] = v * self.window[n];
            }
            self.fwd.process(&mut buf, &mut spec).expect("fft");
            for k in 0..N_FREQ {
                let o = (k * t + f) * 2;
                out[o] = spec[k].re * scale;
                out[o + 1] = spec[k].im * scale;
            }
        }
        out
    }

    /// Inverse of `forward` for a spectrogram of `t` frames laid out as [freq][frame][re, im].
    pub fn inverse(&self, s: &[f32], t: usize, len: usize) -> Vec<f32> {
        let pad = N_FFT / 2;
        let total = N_FFT + HOP * (t - 1);
        let mut acc = vec![0f32; total];
        let mut wsum = vec![0f32; total];
        let scale = (N_FFT as f32).sqrt() / N_FFT as f32;
        let mut spec = self.inv.make_input_vec();
        let mut buf = self.inv.make_output_vec();
        for f in 0..t {
            for k in 0..N_FREQ {
                let o = (k * t + f) * 2;
                spec[k] = Complex32::new(s[o], s[o + 1]);
            }
            spec[0].im = 0.0;
            spec[N_FREQ - 1].im = 0.0;
            self.inv.process(&mut spec, &mut buf).expect("ifft");
            let base = f * HOP;
            for n in 0..N_FFT {
                let w = self.window[n];
                acc[base + n] += buf[n] * scale * w;
                wsum[base + n] += w * w;
            }
        }
        (0..len)
            .map(|i| {
                let j = i + pad;
                if j < total && wsum[j] > 1e-11 {
                    acc[j] / wsum[j]
                } else {
                    0.0
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_is_identity() {
        let s = Stft::new();
        let x: Vec<f32> = (0..20000)
            .map(|i| ((i * 7919) % 1000) as f32 / 1000.0 - 0.5)
            .collect();
        let t = Stft::n_frames(x.len());
        let y = s.inverse(&s.forward(&x), t, x.len());
        let err = x
            .iter()
            .zip(&y)
            .map(|(a, b)| (a - b).abs())
            .fold(0f32, f32::max);
        assert!(err < 1e-5, "{err}");
    }
}
