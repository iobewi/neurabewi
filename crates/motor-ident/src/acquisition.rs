//! Equivalent-time current sampling for periodic stationary excitation.

/// Public acquisition schedule, independent of plant parameters.
#[derive(Clone, Copy, Debug)]
pub struct Sweep<const N: usize> {
    /// Current aperture positions in nanoseconds within a period.
    pub offsets_ns: [u64; N],
}

impl<const N: usize> Sweep<N> {
    /// Aperture for a cycle of the sweep, or none for an empty schedule.
    #[must_use]
    pub fn at(self, cycle: usize) -> Option<(usize, u64)> {
        if N == 0 {
            return None;
        }
        let index = cycle % N;
        Some((index, self.offsets_ns[index]))
    }
}

/// Ten equal-duration strata of the nominal 50 us PWM period.
/// Last aperture is shifted 1 us earlier to allow publication by cycle end.
/// Validity against the actual PWM edges and SAR schedule remains mandatory.
pub const NOMINAL_SWEEP: Sweep<10> = Sweep {
    offsets_ns: [
        2_500, 7_500, 12_500, 17_500, 22_500, 27_500, 32_500, 37_500, 42_500, 46_500,
    ],
};
