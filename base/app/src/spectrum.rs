//! Real-time spectrum measured from the decoded left channel.
//!
//! The audio source publishes a smoothed snapshot at roughly 40 Hz; the UI
//! only reads the atomics. This keeps FFT/filter work off the paint path and
//! makes the visualizer follow the actual signal rather than a timer.

use std::sync::atomic::{AtomicU32, Ordering};

pub const BANDS: usize = 16;
const BLOCK_FRAMES: u32 = 1024;
const FREQUENCIES: [f32; BANDS] = [
    60.0, 90.0, 130.0, 190.0, 270.0, 390.0, 560.0, 780.0, 1050.0, 1400.0, 1900.0, 2600.0, 3600.0,
    5000.0, 7200.0, 10_000.0,
];

#[derive(Default)]
pub struct Spectrum {
    bars: [AtomicU32; BANDS],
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

pub struct SpectrumTap {
    coefficient: [f32; BANDS],
    s1: [f32; BANDS],
    s2: [f32; BANDS],
    smoothed: [f32; BANDS],
    frame_count: u32,
    energy: f32,
}

impl SpectrumTap {
    pub fn new(sample_rate: u32) -> Self {
        let rate = sample_rate.max(1) as f32;
        let coefficient = std::array::from_fn(|index| {
            2.0 * (std::f32::consts::TAU * FREQUENCIES[index].min(rate * 0.45) / rate).cos()
        });
        Self {
            coefficient,
            s1: [0.0; BANDS],
            s2: [0.0; BANDS],
            smoothed: [0.0; BANDS],
            frame_count: 0,
            energy: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.s1 = [0.0; BANDS];
        self.s2 = [0.0; BANDS];
        self.frame_count = 0;
        self.energy = 0.0;
    }

    pub fn push(&mut self, sample: f32, spectrum: &Spectrum) {
        if !sample.is_finite() {
            return;
        }
        self.energy += sample * sample;
        for band in 0..BANDS {
            let value = sample + self.coefficient[band] * self.s1[band] - self.s2[band];
            self.s2[band] = self.s1[band];
            self.s1[band] = value;
        }
        self.frame_count += 1;
        if self.frame_count >= BLOCK_FRAMES {
            self.publish(spectrum);
        }
    }

    fn publish(&mut self, spectrum: &Spectrum) {
        let count = self.frame_count.max(1) as f32;
        for band in 0..BANDS {
            let power = (self.s1[band] * self.s1[band] + self.s2[band] * self.s2[band]
                - self.coefficient[band] * self.s1[band] * self.s2[band])
                .max(0.0);
            let magnitude = power.sqrt() / count;
            let db = 20.0 * (magnitude + 1e-6).log10();
            let normalized = ((db + 58.0) / 58.0).clamp(0.0, 1.0).powf(1.35);
            let tilt = 1.0 + band as f32 / BANDS as f32 * 0.18;
            let target = (normalized * tilt).clamp(0.0, 1.0);
            self.smoothed[band] = target.max(self.smoothed[band] * 0.70);
        }
        let _level = (self.energy / count).sqrt().clamp(0.0, 1.0);
        spectrum.publish(&self.smoothed);
        self.frame_count = 0;
        self.energy = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_lands_in_the_expected_band() {
        let spectrum = Spectrum::default();
        let mut tap = SpectrumTap::new(44_100);
        for index in 0..BLOCK_FRAMES {
            let phase = std::f32::consts::TAU * 1050.0 * index as f32 / 44_100.0;
            tap.push(phase.sin() * 0.5, &spectrum);
        }
        let values = spectrum.values();
        let peak = values
            .iter()
            .enumerate()
            .max_by(|left, right| left.1.total_cmp(right.1))
            .map(|(index, _)| index)
            .unwrap();
        assert!(
            (7..=9).contains(&peak),
            "expected a peak near the 1 kHz band, got {peak}: {values:?}"
        );
        assert!(values[peak] > 0.2);
    }

    #[test]
    fn published_values_are_clamped() {
        let spectrum = Spectrum::default();
        spectrum.publish(&[2.0; BANDS]);
        assert_eq!(spectrum.values(), [1.0; BANDS]);
    }
}
