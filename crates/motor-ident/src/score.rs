//! Compare published codes without reconstructing physical units.

use crate::measurement::Record;
use stepper_sim::bench::{Quality, Reading};
use stepper_sim::sensors::physical::RawSarSample;

/// A sum of squared residuals in native codes, separated by channel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Score {
    /// INA A/B, VM, NTC, ADS A/B.
    pub squared: [f64; 6],
    /// Number of distinct usable acquisitions per channel.
    pub count: [u64; 6],
}

impl Score {
    /// Equal-channel mean squared error in LSB units.
    ///
    /// # Errors
    /// No usable channel.
    pub fn mean_lsb_squared(self) -> Result<f64, &'static str> {
        let mut sum = 0.0;
        let mut channels = 0_u32;
        for (squared, count) in self.squared.into_iter().zip(self.count) {
            if count > 0 {
                // Acquisition sequence numbers are u32, so count fits exactly.
                let count = u32::try_from(count).map_err(|_| "too many samples")?;
                sum += squared / f64::from(count);
                channels += 1;
            }
        }
        if channels == 0 {
            return Err("no usable observations");
        }
        Ok(sum / f64::from(channels))
    }
}

/// Accumulate aligned, distinct publications. A missing candidate acquisition
/// cannot improve the score by silently dropping a usable target sample.
#[derive(Clone, Copy, Default)]
pub struct Comparator {
    score: Score,
    last: [Option<u32>; 6],
}

impl Comparator {
    /// Compare one pair of snapshots at the same command boundary.
    ///
    /// # Errors
    /// Incompatible timing, configuration or missing candidate samples.
    pub fn push(&mut self, target: &Record, candidate: &Record) -> Result<(), &'static str> {
        let a = &target.frame;
        let b = &candidate.frame;
        if target.start_ns != candidate.start_ns
            || a.sar.now != b.sar.now
            || a.sar.adc_bits != b.sar.adc_bits
        {
            return Err("incompatible snapshot");
        }
        let ar = [
            a.sar.current[0],
            a.sar.current[1],
            a.sar.bus,
            a.sar.temperature,
        ];
        let br = [
            b.sar.current[0],
            b.sar.current[1],
            b.sar.bus,
            b.sar.temperature,
        ];
        let mut pending = *self;
        for i in 0..4 {
            pending.channel(i, ar[i], br[i], a.sar.now, |s: RawSarSample| {
                (!s.saturated).then_some((i32::from(s.raw), ()))
            })?;
        }
        for i in 0..2 {
            pending.channel(i + 4, a.phase[i], b.phase[i], a.sar.now, |s| {
                (!s.saturated()).then_some((i32::from(s.raw), s.ticket))
            })?;
        }
        *self = pending;
        Ok(())
    }

    fn channel<T: Copy, K: PartialEq>(
        &mut self,
        channel: usize,
        target: Reading<T>,
        candidate: Reading<T>,
        now: u64,
        code: impl Fn(T) -> Option<(i32, K)>,
    ) -> Result<(), &'static str> {
        let Some(a) = target.observation else {
            return Ok(());
        };
        if target.quality != Quality::Fresh
            || a.t_start > a.t_ready
            || a.t_ready > a.t_available
            || a.t_available > now
        {
            return Ok(());
        }
        let Some((av, acquisition)) = a.value.ok().and_then(&code) else {
            return Ok(());
        };
        if self.last[channel].is_some_and(|seq| seq >= a.sequence) {
            return Ok(());
        }
        let b = candidate
            .observation
            .ok_or("missing candidate observation")?;
        if candidate.quality != Quality::Fresh
            || (a.sequence, a.t_start, a.t_ready, a.t_available)
                != (b.sequence, b.t_start, b.t_ready, b.t_available)
        {
            return Err("candidate acquisition mismatch");
        }
        let (bv, candidate_acquisition) = b
            .value
            .ok()
            .and_then(code)
            .ok_or("invalid candidate code")?;
        if acquisition != candidate_acquisition {
            return Err("candidate converter configuration mismatch");
        }
        let delta = f64::from(av - bv);
        self.score.squared[channel] += delta * delta;
        self.score.count[channel] += 1;
        self.last[channel] = Some(a.sequence);
        Ok(())
    }

    /// Return the accumulated channel statistics.
    #[must_use]
    pub const fn finish(self) -> Score {
        self.score
    }
}
