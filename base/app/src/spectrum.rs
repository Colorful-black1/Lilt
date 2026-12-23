//! Real-time spectrum measured from the decoded left channel.
//!
//! A Hann-windowed radix-2 FFT runs on the audio thread in fixed preallocated
//! buffers, then publishes 64 logarithmic frequency samples through atomics.
//! The UI only reads those atomics, keeping transform work off the paint path.

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering};

pub const BANDS: usize = 64;
pub const FFT_SIZE: usize = 1_024;
pub const LOW_BAND_COUNT: usize = 7;
const MIN_FREQ: f32 = 60.0;
const MAX_FREQ: f32 = 12_000.0;

fn band_frequency(index: usize, count: usize, max_freq: f32) -> f32 {
    MIN_FREQ * (max_freq / MIN_FREQ).powf(index as f32 / (count - 1) as f32)
}

pub struct Spectrum {
    bars: [AtomicU32; BANDS],
}

impl Default for Spectrum {
    fn default() -> Self {
        Self {
            bars: std::array::from_fn(|_| AtomicU32::new(0)),
        }
    }
}

impl Spectrum {
    pub fn publish(&self, values: &[f32; BANDS]) {
        for (slot, value) in self.bars.iter().zip(values.iter()) {
            slot.store(value.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        }
    }

    pub fn values(&self) -> [f32; BANDS] {
        std::array::from_fn(|index| {
            f32::from_bits(self.bars[index].load(Ordering::Relaxed)).clamp(0.0, 1.0)
        })
    }

    pub fn level(&self) -> f32 {
        let values = self.values();
        values.iter().sum::<f32>() / BANDS as f32
    }
}

/// Averages the low-bass bands (~60–100 Hz) for ambient cover motion.
pub fn low_band_energy(values: &[f32; BANDS]) -> f32 {
    let count = LOW_BAND_COUNT.min(values.len());
    if count == 0 {
        return 0.0;
    }
    values[..count].iter().sum::<f32>() / count as f32
}

/// Fixed per-strand gain variation. It never changes over time, so neighbours
/// separate into fine filaments without inventing frame-to-frame noise.
pub fn strand_gain(index: usize) -> f32 {
    let mut x = (index as u32).wrapping_mul(0x9E37_79B9) ^ 0xA5A5_5A5A;
    x ^= x >> 16;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    0.78 + 0.22 * ((x & 0xFFFF) as f32 / 65_535.0)
}

/// Smooth Catmull-Rom sampling of a band snapshot at a fractional band position.
pub fn spectrum_strand_level(values: &[f32], position: f32) -> f32 {
    if values.is_empty() || !position.is_finite() {
        return 0.0;
    }
    let last = (values.len() - 1) as f32;
    let p = position.clamp(0.0, last);
    let i1 = p.floor() as usize;
    let i2 = (i1 + 1).min(values.len() - 1);
    let i0 = i1.saturating_sub(1);
    let i3 = (i2 + 1).min(values.len() - 1);
    let t = p - i1 as f32;
    let (p0, p1, p2, p3) = (values[i0], values[i1], values[i2], values[i3]);
    let value = 0.5
        * ((2.0 * p1)
            + (-p0 + p2) * t
            + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t
            + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t * t * t);
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub struct SpectrumTap {
    block: [f32; FFT_SIZE],
    re: [f32; FFT_SIZE],
    im: [f32; FFT_SIZE],
    window: [f32; FFT_SIZE],
    rev: [usize; FFT_SIZE],
    cos_table: [f32; FFT_SIZE / 2],
    sin_table: [f32; FFT_SIZE / 2],
    band_start: [usize; BANDS],
    band_end: [usize; BANDS],
    smoothed: [f32; BANDS],
    frame_count: usize,
    energy: f32,
}

impl SpectrumTap {
    pub fn new(sample_rate: u32) -> Self {
        let rate = sample_rate.max(1) as f32;
        let max_freq = MAX_FREQ.min(rate * 0.45).max(MIN_FREQ * 1.2);
        let max_bin = ((max_freq * FFT_SIZE as f32 / rate) as usize)
            .min(FFT_SIZE / 2 - 1)
            .max(4);
        // Each band owns the FFT bins inside its geometric midpoints and takes
        // their peak magnitude. Low bands may share an FFT bin (the FFT bin
        // spacing is ~43 Hz), which keeps every band anchored to its frequency
        // while high bands never skip a narrow peak between sample points.
        let mut band_start = [0usize; BANDS];
        let mut band_end = [0usize; BANDS];
        for index in 0..BANDS {
            let center = band_frequency(index, BANDS, max_freq);
            let lower_freq = if index == 0 {
                center * 0.85
            } else {
                (band_frequency(index - 1, BANDS, max_freq) * center).sqrt()
            };
            let upper_freq = if index + 1 == BANDS {
                center * 1.15
            } else {
                (center * band_frequency(index + 1, BANDS, max_freq)).sqrt()
            };
            let start = ((lower_freq * FFT_SIZE as f32 / rate) as usize).clamp(1, max_bin);
            let ceil_end = (upper_freq * FFT_SIZE as f32 / rate).ceil() as usize;
            band_start[index] = start;
            band_end[index] = (start + 1).max(ceil_end).min(max_bin + 1).max(start + 1);
        }

        let mut window = [0.0f32; FFT_SIZE];
        let mut cos_table = [0.0f32; FFT_SIZE / 2];
        let mut sin_table = [0.0f32; FFT_SIZE / 2];
        for i in 0..FFT_SIZE / 2 {
            let angle = TAU * i as f32 / FFT_SIZE as f32;
            cos_table[i] = angle.cos();
            sin_table[i] = (-angle).sin();
        }
        for i in 0..FFT_SIZE {
            window[i] = 0.5 - 0.5 * (TAU * i as f32 / FFT_SIZE as f32).cos();
        }
        let mut rev = [0usize; FFT_SIZE];
        let bits = FFT_SIZE.trailing_zeros();
        for (i, slot) in rev.iter_mut().enumerate() {
            *slot = ((i as u32).reverse_bits() >> (u32::BITS - bits)) as usize;
        }

        Self {
            block: [0.0; FFT_SIZE],
            re: [0.0; FFT_SIZE],
            im: [0.0; FFT_SIZE],
            window,
            rev,
            cos_table,
            sin_table,
            band_start,
            band_end,
            smoothed: [0.0; BANDS],
            frame_count: 0,
            energy: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.block = [0.0; FFT_SIZE];
        self.frame_count = 0;
        self.energy = 0.0;
    }

    pub fn push(&mut self, sample: f32, spectrum: &Spectrum) {
        if !sample.is_finite() {
            return;
        }
        self.energy += sample * sample;
        self.block[self.frame_count] = sample;
        self.frame_count += 1;
        if self.frame_count >= FFT_SIZE {
            self.publish(spectrum);
        }
    }

    fn transform(&mut self) {
        for i in 0..FFT_SIZE {
            self.re[i] = self.block[i] * self.window[i];
            self.im[i] = 0.0;
        }
        for i in 0..FFT_SIZE {
            let j = self.rev[i];
            if j > i {
                self.re.swap(i, j);
                self.im.swap(i, j);
            }
        }
        let mut size = 2usize;
        while size <= FFT_SIZE {
            let half = size / 2;
            let stride = FFT_SIZE / size;
            let mut base = 0usize;
            while base < FFT_SIZE {
                for offset in 0..half {
                    let tw = offset * stride;
                    let wr = self.cos_table[tw];
                    let wi = self.sin_table[tw];
                    let a = base + offset;
                    let b = a + half;
                    let tr = self.re[b] * wr - self.im[b] * wi;
                    let ti = self.re[b] * wi + self.im[b] * wr;
                    self.re[b] = self.re[a] - tr;
                    self.im[b] = self.im[a] - ti;
                    self.re[a] += tr;
                    self.im[a] += ti;
                }
                base += size;
            }
            size <<= 1;
        }
    }

    fn publish(&mut self, spectrum: &Spectrum) {
        self.transform();
        let scale = 4.0 / FFT_SIZE as f32;
        for band in 0..BANDS {
            let mut peak_power = 0.0f32;
            for bin in self.band_start[band]..self.band_end[band] {
                let power = self.re[bin] * self.re[bin] + self.im[bin] * self.im[bin];
                if power > peak_power {
                    peak_power = power;
                }
            }
            let amplitude = peak_power.sqrt() * scale;
            let db = 20.0 * (amplitude + 1e-6).log10();
            let normalized = ((db + 58.0) / 58.0).clamp(0.0, 1.0).powf(1.35);
            let tilt = 1.0 + band as f32 / (BANDS - 1) as f32 * 0.35;
            let target = (normalized * tilt).clamp(0.0, 1.0);
            let current = self.smoothed[band];
            self.smoothed[band] = if target > current {
                current * 0.15 + target * 0.85
            } else {
                current * 0.62 + target * 0.38
            };
        }
        let _level = (self.energy / FFT_SIZE as f32).sqrt().clamp(0.0, 1.0);
        spectrum.publish(&self.smoothed);
        self.frame_count = 0;
        self.energy = 0.0;
        self.block.fill(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_lands_in_the_expected_band() {
        let spectrum = Spectrum::default();
        let mut tap = SpectrumTap::new(44_100);
        for index in 0..FFT_SIZE * 3 {
            let phase = TAU * 1050.0 * index as f32 / 44_100.0;
            tap.push(phase.sin() * 0.5, &spectrum);
        }
        let values = spectrum.values();
        let peak = values
            .iter()
            .enumerate()
            .max_by(|left, right| left.1.total_cmp(right.1))
            .map(|(index, _)| index)
            .unwrap();
        let expected_freq = MIN_FREQ * (MAX_FREQ / MIN_FREQ).powf(peak as f32 / (BANDS - 1) as f32);
        assert!(
            (expected_freq - 1050.0).abs() < 95.0,
            "expected a peak near 1 kHz, got {expected_freq} Hz at {peak}: {values:?}"
        );
        assert!(values[peak] > 0.3);
    }

    #[test]
    fn silence_publishes_zeros_and_spectrum_is_clamped() {
        let spectrum = Spectrum::default();
        let mut tap = SpectrumTap::new(48_000);
        for _ in 0..FFT_SIZE * 2 {
            tap.push(0.0, &spectrum);
        }
        assert!(spectrum.values().iter().all(|value| *value == 0.0));

        spectrum.publish(&[2.0; BANDS]);
        assert_eq!(spectrum.values(), [1.0; BANDS]);
    }

    #[test]
    fn low_band_energy_ignores_treble_and_strands_are_bounded() {
        let mut values = [0.0f32; BANDS];
        values[BANDS - 1] = 1.0;
        assert_eq!(low_band_energy(&values), 0.0);
        values[1] = 0.7;
        assert!((low_band_energy(&values) - 0.7 / LOW_BAND_COUNT as f32).abs() < 1e-6);

        let gains: Vec<f32> = (0..96).map(strand_gain).collect();
        assert!(gains.iter().all(|g| (0.78..=1.0).contains(g)));
        assert!(gains
            .windows(2)
            .any(|pair| (pair[0] - pair[1]).abs() > 0.01));
        assert_eq!(spectrum_strand_level(&[0.0; BANDS], 12.0), 0.0);
        for i in 0..96 {
            let level = spectrum_strand_level(&values, i as f32 * 63.0 / 95.0);
            assert!((0.0..=1.0).contains(&level) && level.is_finite());
        }
    }
}
