//! Whisper 80-band Slaney log-mel spectrogram over a 30-second frame (`[1, 80, 3000]`).
//!
//! Matches OpenAI Whisper and `experiments/whisper-npu/trial.py`: 16 kHz audio, 400-point Hann
//! STFT with 160-sample hop, reflect-padded start, Slaney-normalised 80-band triangular mel
//! filters, base-10 log clamped to `max - 8`, scaled as `(mel + 4) / 4`.

use std::f64::consts::PI;
use std::sync::Arc;

use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};

use crate::f16;

pub const SAMPLE_RATE: usize = 16_000;
pub const FRAME_SECONDS: usize = 30;
pub const FFT_SIZE: usize = 400;
pub const HOP_LENGTH: usize = 160;
pub const N_MELS: usize = 80;
pub const N_BINS: usize = FFT_SIZE / 2 + 1;
pub const N_FRAMES: usize = FRAME_SECONDS * SAMPLE_RATE / HOP_LENGTH;

pub struct MelExtractor {
    /// Row-major `[N_MELS, N_BINS]` Slaney mel filterbank.
    filters: Vec<f64>,
    /// Periodic Hann window (`np.hanning(FFT_SIZE + 1)[:-1]`).
    window: [f64; FFT_SIZE],
    fft: Arc<dyn Fft<f64>>,
}

impl MelExtractor {
    pub fn new() -> Self {
        let mut planner = FftPlanner::<f64>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let mut window = [0.0; FFT_SIZE];
        for (i, w) in window.iter_mut().enumerate() {
            *w = 0.5 * (1.0 - (2.0 * PI * (i as f64) / (FFT_SIZE as f64)).cos());
        }
        Self {
            filters: slaney_filters(),
            window,
            fft,
        }
    }

    /// Compute the `[1, 80, 3000]` log-mel spectrogram as IEEE 754 binary16 (`u16` bits).
    pub fn log_mel_f16(&self, samples: &[f32]) -> Vec<u16> {
        let mel = self.log_mel_f32(samples);
        mel.into_iter().map(f16::from_f32).collect()
    }

    /// Compute the `[1, 80, 3000]` log-mel spectrogram as `f32`, layout `mel[band * 3000 + frame]`.
    pub fn log_mel_f32(&self, samples: &[f32]) -> Vec<f32> {
        let max_samples = FRAME_SECONDS * SAMPLE_RATE;
        let clipped = &samples[..samples.len().min(max_samples)];

        // Whisper reflect-pads the first FFT_SIZE/2 samples (samples[200..=1] reversed) and
        // zero-pads the tail so the last samples sit under the full window.
        let half = FFT_SIZE / 2;
        let mut sound = Vec::with_capacity(half + clipped.len() + FFT_SIZE);
        for offset in (1..=half).rev() {
            let sample = if offset < clipped.len() {
                f64::from(clipped[offset])
            } else {
                0.0
            };
            sound.push(sample);
        }
        sound.extend(clipped.iter().map(|&s| f64::from(s)));
        sound.resize(sound.len() + FFT_SIZE, 0.0);

        let total_slices = if sound.len() >= FFT_SIZE {
            (sound.len() - FFT_SIZE) / HOP_LENGTH + 1
        } else {
            0
        };
        let n_frames = total_slices.min(N_FRAMES);

        let mut mel = vec![1e-10_f64; N_MELS * N_FRAMES];
        let mut buf = vec![Complex::new(0.0, 0.0); FFT_SIZE];
        let mut scratch = vec![Complex::new(0.0, 0.0); self.fft.get_inplace_scratch_len()];
        let mut power = [0.0_f64; N_BINS];

        for frame in 0..n_frames {
            let start = frame * HOP_LENGTH;
            for i in 0..FFT_SIZE {
                buf[i] = Complex::new(sound[start + i] * self.window[i], 0.0);
            }
            self.fft.process_with_scratch(&mut buf, &mut scratch);
            for (k, bin) in power.iter_mut().enumerate() {
                *bin = buf[k].norm_sqr();
            }
            for band in 0..N_MELS {
                let row = &self.filters[band * N_BINS..(band + 1) * N_BINS];
                let mut sum = 0.0_f64;
                for k in 0..N_BINS {
                    sum += row[k] * power[k];
                }
                mel[band * N_FRAMES + frame] = sum.max(1e-10);
            }
        }

        let mut max_log = f64::NEG_INFINITY;
        for value in &mut mel {
            let logged = value.log10();
            if logged > max_log {
                max_log = logged;
            }
            *value = logged;
        }

        let floor = max_log - 8.0;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "log-mel energies are scaled into roughly [-1.5, 2.0] for float32/float16 input"
        )]
        mel.into_iter()
            .map(|v| ((v.max(floor) + 4.0) / 4.0) as f32)
            .collect()
    }
}

/// Slaney's 80 triangular mel filters from 0 to 8 kHz over 201 FFT bins.
fn slaney_filters() -> Vec<f64> {
    let nyquist = (SAMPLE_RATE as f64) / 2.0;
    let max_mel = hz_to_mel(nyquist);
    let mut edges = [0.0_f64; N_MELS + 2];
    for (i, edge) in edges.iter_mut().enumerate() {
        let m = max_mel * (i as f64) / ((N_MELS + 1) as f64);
        *edge = mel_to_hz(m);
    }

    let mut freqs = [0.0_f64; N_BINS];
    for (k, freq) in freqs.iter_mut().enumerate() {
        *freq = nyquist * (k as f64) / ((N_BINS - 1) as f64);
    }

    let mut filters = vec![0.0_f64; N_MELS * N_BINS];
    for band in 0..N_MELS {
        let left = edges[band];
        let middle = edges[band + 1];
        let right = edges[band + 2];
        let norm = 2.0 / (right - left);
        let row = &mut filters[band * N_BINS..(band + 1) * N_BINS];
        for k in 0..N_BINS {
            let f = freqs[k];
            let rising = (f - left) / (middle - left);
            let falling = (right - f) / (right - middle);
            row[k] = rising.min(falling).max(0.0) * norm;
        }
    }
    filters
}

fn hz_to_mel(hz: f64) -> f64 {
    if hz < 1000.0 {
        hz * 3.0 / 200.0
    } else {
        15.0 + 27.0 * (hz / 1000.0).ln() / 6.4_f64.ln()
    }
}

fn mel_to_hz(mel: f64) -> f64 {
    if mel < 15.0 {
        mel * 200.0 / 3.0
    } else {
        1000.0 * 6.4_f64.powf((mel - 15.0) / 27.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_and_short_clips_produce_finite_full_frame() {
        let extractor = MelExtractor::new();
        for len in [0, 10, 200, 16_000, 480_000, 500_000] {
            let samples = vec![0.0_f32; len];
            let mel = extractor.log_mel_f32(&samples);
            assert_eq!(mel.len(), N_MELS * N_FRAMES);
            assert!(mel.iter().all(|v| v.is_finite()));
            // Pure silence is constant -10 -> (-10 + 4) / 4 = -1.5.
            assert!(
                (mel[0] - (-1.5)).abs() < 1e-5,
                "len={len} mel[0]={}",
                mel[0]
            );
        }
    }

    #[test]
    fn sine_wave_peaks_in_expected_frequency_band() {
        let extractor = MelExtractor::new();
        // 1 kHz sine wave for 1 second.
        let samples: Vec<f32> = (0..SAMPLE_RATE)
            .map(|i| {
                (2.0 * std::f32::consts::PI * 1000.0 * (i as f32) / (SAMPLE_RATE as f32)).sin()
            })
            .collect();
        let mel = extractor.log_mel_f32(&samples);
        // Pick the band with highest energy at frame 50 (0.5 s).
        let (peak_band, _) = (0..N_MELS)
            .map(|b| (b, mel[b * N_FRAMES + 50]))
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        // 1 kHz sits around mel 15 out of ~45.95 -> band ~25..27.
        assert!((24..=28).contains(&peak_band), "peak_band={peak_band}");
        // Silence after 1.5 s is clamped to max - 8 -> 2.0 below the peak.
        let peak_val = mel[peak_band * N_FRAMES + 50];
        let silent_val = mel[peak_band * N_FRAMES + 2000];
        assert!(
            (peak_val - silent_val - 2.0).abs() < 0.05,
            "peak={peak_val} silent={silent_val}"
        );
    }
}
