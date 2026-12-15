//! Raw-domain stationary-window evidence, not proof of zero rotor speed.

use crate::averaging::Binned;
use crate::measurement::Record;
use stepper_sim::bench::Quality;

/// Criteria expressed exclusively in acquisition codes and sample counts.
#[derive(Clone, Copy, Debug)]
pub struct Criteria {
    /// Minimum distinct current observations in each of ten strata.
    pub min_current_per_bin: u32,
    /// Minimum distinct ADS observations per phase.
    pub min_ads: u32,
    /// Maximum absolute inactive-phase ADS code in a window.
    pub max_inactive_code: i32,
    /// Maximum inactive-phase SAR departure from calibrated zero.
    pub max_inactive_current: f64,
    /// Minimum active current departure from calibrated zero.
    pub min_active_current: f64,
    /// Minimum absolute active voltage code.
    pub min_active_voltage: f64,
    /// Maximum relative change of centered active current and voltage means.
    pub max_relative_change: f64,
}

/// Measured window summary. No physical state is available here.
#[derive(Clone, Copy, Debug)]
pub struct Window {
    /// Centered active current mean in SAR codes.
    pub current: f64,
    /// Active signed voltage mean in ADS codes.
    pub voltage: f64,
    /// Maximum absolute inactive voltage code.
    pub inactive_peak: i32,
    /// Maximum inactive current departure from zero.
    pub inactive_current_peak: f64,
    /// Minimum count over current strata.
    pub current_min_count: u32,
    /// Distinct ADS counts, active and inactive.
    pub ads_counts: [u32; 2],
}

/// Accumulate one non-overlapping measurement window.
#[derive(Default)]
pub struct Accumulator {
    current: Binned<10>,
    voltage: Binned<1>,
    inactive: Binned<1>,
    inactive_peak: i32,
    inactive_current_peak: f64,
    inactive_current_count: u32,
}

impl Accumulator {
    /// Consume one snapshot, with the expected active current aperture.
    ///
    /// # Errors
    /// Invalid phase, bin, time arithmetic or accumulation overflow.
    pub fn push(
        &mut self,
        record: &Record,
        phase: usize,
        bin: usize,
        offset: u64,
        window: std::ops::Range<u64>,
        zero: f64,
    ) -> Result<(), &'static str> {
        if phase >= 2 {
            return Err("invalid phase");
        }
        let now = record.frame.sar.now;
        let at = record.start_ns.checked_add(offset).ok_or("time overflow")?;
        let end = at.checked_add(1_001).ok_or("time overflow")?;
        if at < window.start || end > window.end {
            return Err("current aperture outside window");
        }
        self.current.push(
            bin,
            record.frame.sar.current[phase],
            at..end,
            now,
            |s| (!s.saturated).then_some(i32::from(s.raw)),
        )?;
        let reading = record.frame.sar.current[1 - phase];
        if reading.quality == Quality::Fresh {
            if let Some(o) = reading.observation {
                if o.t_start >= record.start_ns
                    && o.t_start < now
                    && o.t_start <= o.t_ready
                    && o.t_ready <= o.t_available
                    && o.t_available <= now
                {
                    if let Ok(s) = o.value {
                        if !s.saturated {
                            self.inactive_current_peak = self
                                .inactive_current_peak
                                .max((f64::from(s.raw) - zero).abs());
                            self.inactive_current_count = self
                                .inactive_current_count
                                .checked_add(1)
                                .ok_or("count overflow")?;
                        }
                    }
                }
            }
        }
        let code = |s: hw_ads1115::Conversion| {
            (!s.saturated()).then_some(i32::from(s.raw))
        };
        self.voltage.push(0, record.frame.phase[phase], window.clone(), now, code)?;
        let before = self.inactive.counts()[0];
        let inactive = record.frame.phase[1 - phase];
        self.inactive.push(0, inactive, window, now, code)?;
        if self.inactive.counts()[0] > before {
            if let Some(raw) = inactive.observation.and_then(|o| o.value.ok()).and_then(code) {
                self.inactive_peak = self.inactive_peak.max(raw.abs());
            }
        }
        Ok(())
    }

    /// Finish only when all current strata and both voltage channels exist.
    /// The inactive current must have at least the active total sample count.
    #[must_use]
    pub fn finish(&self, zero: f64) -> Option<Window> {
        let counts = self.current.counts();
        let total: u64 = counts.into_iter().map(u64::from).sum();
        if u64::from(self.inactive_current_count) < total {
            return None;
        }
        self.inactive.mean()?;
        Some(Window {
            current: self.current.mean()? - zero,
            voltage: self.voltage.mean()?,
            inactive_peak: self.inactive_peak,
            inactive_current_peak: self.inactive_current_peak,
            current_min_count: counts.into_iter().min()?,
            ads_counts: [self.voltage.counts()[0], self.inactive.counts()[0]],
        })
    }
}

/// Require two successive complete windows with matching current and voltage
/// signs, low inactive-phase activity and small relative changes.
/// Missing/nonfinite inputs never produce acceptance.
#[must_use]
pub fn settled(previous: Option<Window>, current: Option<Window>, c: Criteria) -> bool {
    let (Some(a), Some(b)) = (previous, current) else {
        return false;
    };
    let valid = |w: Window| {
        w.current.is_finite()
            && w.voltage.is_finite()
            && w.inactive_current_peak.is_finite()
            && w.current.abs() >= c.min_active_current
            && w.voltage.abs() >= c.min_active_voltage
            && w.current_min_count >= c.min_current_per_bin
            && w.ads_counts.into_iter().all(|n| n >= c.min_ads)
            && w.inactive_peak <= c.max_inactive_code
            && w.inactive_current_peak <= c.max_inactive_current
    };
    let change = |x: f64, y: f64| {
        x.signum() == y.signum()
            && (x - y).abs() <= c.max_relative_change * x.abs().max(y.abs())
    };
    valid(a) && valid(b) && change(a.current, b.current) && change(a.voltage, b.voltage)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_motion_and_drift() {
        let c = Criteria {
            min_current_per_bin: 10,
            min_ads: 2,
            max_inactive_code: 20,
            max_inactive_current: 2.0,
            min_active_current: 10.0,
            min_active_voltage: 10.0,
            max_relative_change: 0.01,
        };
        let w = Window {
            current: 100.0,
            voltage: 200.0,
            inactive_peak: 10,
            inactive_current_peak: 0.5,
            current_min_count: 10,
            ads_counts: [2, 2],
        };
        assert!(settled(Some(w), Some(w), c));
        assert!(!settled(None, Some(w), c));
        assert!(!settled(Some(w), Some(Window { inactive_peak: 21, ..w }), c));
        assert!(!settled(Some(w), Some(Window { current: 102.0, ..w }), c));
        assert!(!settled(Some(w), Some(Window { ads_counts: [2, 1], ..w }), c));
    }
}
