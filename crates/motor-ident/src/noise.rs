//! Acquisition-domain perturbations. Held observations retain identical codes.

use crate::measurement::{Record, Source};
use crate::population::Random;
use stepper_sim::bench::ChildCommand;

/// Bounded uniform integer noise on valid, unsaturated published codes.
/// No timestamps, tickets, sequences or quality flags are changed.
/// Codes are clipped to the interior of the converter range; this is a
/// bounded digital perturbation, not an analog noise or saturation model.
pub struct Noisy<S> {
    source: S,
    seed: u64,
    amplitude: u16,
}

// A stream identifier occupies the upper 29 bits, channel the next three,
// and sequence the lower 32. For the campaign's 64 streams the encoding
// is injective; different inputs may still produce the same bounded offset.
fn acquisition_key(stream: u64, channel: usize, sequence: u32) -> u64 {
    (stream << 35) | (u64::try_from(channel).unwrap() << 32) | u64::from(sequence)
}

impl<S> Noisy<S> {
    /// Wrap a source with deterministic per-acquisition noise in LSB.
    /// Stream identifiers must be below 2^29 for distinct streams.
    pub const fn new(source: S, seed: u64, amplitude: u16) -> Self {
        Self {
            source,
            seed,
            amplitude,
        }
    }

    fn offset(&self, channel: usize, sequence: u32) -> i32 {
        let key = acquisition_key(self.seed, channel, sequence);
        let width = 2 * u64::from(self.amplitude) + 1;
        i32::try_from(Random::new(key).next_word() % width).unwrap() - i32::from(self.amplitude)
    }

    fn perturb(&self, record: &mut Record) {
        use stepper_sim::bench::Quality;

        if self.amplitude == 0 {
            return;
        }
        let sar = &mut record.frame.sar;
        if !(2..=16).contains(&sar.adc_bits) {
            return;
        }
        let max = (1_i32 << sar.adc_bits) - 1;
        for (channel, reading) in sar
            .current
            .iter_mut()
            .chain(std::iter::once(&mut sar.bus))
            .chain(std::iter::once(&mut sar.temperature))
            .enumerate()
        {
            if reading.quality != Quality::Fresh && reading.quality != Quality::Stale {
                continue;
            }
            if let Some(o) = &mut reading.observation {
                if let Ok(sample) = &mut o.value {
                    if !sample.saturated {
                        sample.raw = u16::try_from(
                            (i32::from(sample.raw) + self.offset(channel, o.sequence))
                                .clamp(1, max - 1),
                        )
                        .unwrap();
                    }
                }
            }
        }
        for (phase, reading) in record.frame.phase.iter_mut().enumerate() {
            if reading.quality != Quality::Fresh && reading.quality != Quality::Stale {
                continue;
            }
            if let Some(o) = &mut reading.observation {
                if let Ok(sample) = &mut o.value {
                    if !sample.saturated() {
                        sample.raw = i16::try_from(
                            (i32::from(sample.raw) + self.offset(phase + 4, o.sequence))
                                .clamp(i32::from(i16::MIN) + 1, i32::from(i16::MAX) - 1),
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
}

impl<S: Source> Source for Noisy<S> {
    type Error = S::Error;

    fn advance(&mut self, command: ChildCommand) -> Result<Record, Self::Error> {
        let mut record = self.source.advance(command)?;
        self.perturb(&mut record);
        Ok(record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campaign_keys_do_not_overlap() {
        let mut keys = std::collections::HashSet::new();
        for stream in 0..64 {
            for channel in 0..6 {
                for sequence in 0..600 {
                    assert!(keys.insert(acquisition_key(stream, channel, sequence)));
                }
            }
        }
    }

    #[test]
    fn offsets_are_stable_and_bounded() {
        let noise = Noisy::new((), 42, 2);
        for sequence in 0..100 {
            let a = noise.offset(4, sequence);
            assert!((-2..=2).contains(&a));
            assert_eq!(a, noise.offset(4, sequence));
        }
    }
}
