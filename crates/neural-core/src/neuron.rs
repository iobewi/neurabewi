use crate::{Signal, math::scalar, storage::Neurons};

/// Leaky neuron with activity-dependent attenuation.
/// All coefficients are unsigned Q15, clamped to unity.
#[derive(Clone, Copy, Debug)]
pub struct Neuron {
    pub(crate) potential: i32,
    pub(crate) activity: u16,
    pub(crate) output: Signal,
    pub(crate) retention: u16,
    pub(crate) activity_retention: u16,
    pub(crate) adaptation_gain: u16,
}

impl Neuron {
    /// Create a neuron with zero potential, activity and output.
    #[must_use]
    pub const fn new(retention: u16, activity_retention: u16, adaptation_gain: u16) -> Self {
        Self {
            potential: 0,
            activity: 0,
            output: 0,
            retention,
            activity_retention,
            adaptation_gain,
        }
    }

    /// Last signed Q15 output.
    #[must_use]
    pub fn output(&self) -> Signal {
        self.output
    }

    /// Smoothed absolute activity in unsigned Q15.
    #[must_use]
    pub fn activity(&self) -> u16 {
        self.activity
    }

    /// Internal potential before output clipping and attenuation.
    #[must_use]
    pub fn potential(&self) -> i32 {
        self.potential
    }

    /// Advance one tick with the given drive and return the new output.
    #[expect(clippy::cast_possible_truncation, reason = "clamped drive fits i32")]
    pub fn advance(&mut self, input: i64) -> Signal {
        let mut population = Neurons::new([*self]);
        scalar::advance(&mut population, &[input.clamp(-262_144, 262_144) as i32]);
        *self = population.snapshot(0);
        self.output
    }
}
