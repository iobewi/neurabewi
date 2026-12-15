//! Means of raw published codes with explicit temporal coverage.

use stepper_sim::bench::{Quality, Reading};

/// Raw-code accumulator for equally weighted acquisition strata.
#[derive(Clone, Debug)]
pub struct Binned<const N: usize> {
    sums: [i64; N],
    counts: [u32; N],
    last: Option<u32>,
}

impl<const N: usize> Default for Binned<N> {
    fn default() -> Self {
        Self {
            sums: [0; N],
            counts: [0; N],
            last: None,
        }
    }
}

impl<const N: usize> Binned<N> {
    /// Accept a new, fresh acquisition belonging to the requested aperture/window.
    /// Held observations, invalid samples and out-of-window timestamps are ignored.
    ///
    /// # Errors
    /// Invalid bin or accumulator overflow.
    pub fn push<T: Copy>(
        &mut self,
        bin: usize,
        reading: Reading<T>,
        window: std::ops::Range<u64>,
        now: u64,
        code: impl FnOnce(T) -> Option<i32>,
    ) -> Result<(), &'static str> {
        if bin >= N {
            return Err("invalid bin");
        }
        let Some(o) = reading.observation else {
            return Ok(());
        };
        if reading.quality != Quality::Fresh
            || o.t_start < window.start
            || o.t_start >= window.end
            || o.t_ready > window.end
            || o.t_start > o.t_ready
            || o.t_ready > o.t_available
            || o.t_available > now
            || self.last.is_some_and(|last| o.sequence <= last)
        {
            return Ok(());
        }
        let Some(raw) = o.value.ok().and_then(code) else {
            return Ok(());
        };
        let sum = self.sums[bin]
            .checked_add(i64::from(raw))
            .ok_or("sum overflow")?;
        let count = self.counts[bin].checked_add(1).ok_or("count overflow")?;
        self.sums[bin] = sum;
        self.counts[bin] = count;
        self.last = Some(o.sequence);
        Ok(())
    }

    /// Count of distinct usable acquisitions per bin.
    #[must_use]
    pub const fn counts(&self) -> [u32; N] {
        self.counts
    }

    /// Equal-stratum mean, absent unless every stratum was measured.
    #[must_use]
    pub fn mean(&self) -> Option<f64> {
        let n = u32::try_from(N).ok()?;
        if n == 0 || self.counts.contains(&0) {
            return None;
        }
        #[allow(clippy::cast_precision_loss)]
        let sum: f64 = self
            .sums
            .iter()
            .zip(self.counts)
            .map(|(&s, n)| s as f64 / f64::from(n))
            .sum();
        Some(sum / f64::from(n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stepper_sim::sensors::timing::Observation;

    fn reading(sequence: u32, at: u64, raw: i32) -> Reading<i32> {
        Reading {
            observation: Some(Observation {
                sequence,
                t_start: at,
                t_ready: at + 1,
                t_available: at + 2,
                value: Ok(raw),
            }),
            quality: Quality::Fresh,
        }
    }

    #[test]
    fn coverage_and_deduplication() {
        let mut bins = Binned::<2>::default();
        bins.push(0, reading(1, 10, 100), 0..100, 20, Some)
            .unwrap();
        bins.push(1, reading(1, 10, 100), 0..100, 20, Some)
            .unwrap();
        assert_eq!(bins.counts(), [1, 0]);
        assert!(bins.mean().is_none());
        bins.push(1, reading(2, 20, 200), 0..100, 30, Some)
            .unwrap();
        bins.push(1, reading(3, 99, 900), 0..99, 102, Some)
            .unwrap();
        assert_eq!(bins.counts(), [1, 1]);
        assert!(bins.mean().is_some_and(|v| (v - 150.0).abs() < 1e-12));
    }
}
