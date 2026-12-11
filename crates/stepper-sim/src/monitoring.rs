//! Observer-only electrical limit monitoring at accepted analog segment endpoints.
//! Durations count intervals with at least one offending endpoint, not exact
//! threshold-crossing times. Unknown histories are accounted for separately.

/// Configured absolute pin voltage bounds, independent of ADC selection.
#[derive(Clone, Copy, Debug)]
pub struct PinLimits {
    /// Lower bound, volts.
    pub min_v: f64,
    /// Upper bound, volts.
    pub max_v: f64,
}

/// Cumulative per-pin sampled diagnostics.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PinStats {
    /// Minimum known endpoint observed, volts.
    pub min_v: Option<f64>,
    /// Maximum known endpoint observed, volts.
    pub max_v: Option<f64>,
    /// Number of consecutive sampled excursion episodes entered.
    pub excursions: u64,
    /// Duration of segments with either endpoint outside bounds, seconds.
    pub flagged_segment_s: f64,
    /// Duration with unknown capacitor history, seconds.
    pub unknown_s: f64,
    outside: bool,
}

impl PinStats {
    pub(crate) fn record(&mut self, limits: PinLimits, start: f64, end: f64, dt: f64, known: bool) {
        if !known {
            self.unknown_s += dt;
            self.outside = false;
            return;
        }
        let lo = start.min(end);
        let hi = start.max(end);
        self.min_v = Some(self.min_v.map_or(lo, |v| v.min(lo)));
        self.max_v = Some(self.max_v.map_or(hi, |v| v.max(hi)));
        let a = start < limits.min_v || start > limits.max_v;
        let b = end < limits.min_v || end > limits.max_v;
        if a && !self.outside {
            self.excursions = self.excursions.saturating_add(1);
        }
        if b && !a {
            self.excursions = self.excursions.saturating_add(1);
        }
        if a || b {
            self.flagged_segment_s += dt;
        }
        self.outside = b;
    }
}
