use crate::{math::scalar, storage::Neurons, Signal};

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

    pub fn output(&self) -> Signal {
        self.output
    }

    pub fn activity(&self) -> u16 {
        self.activity
    }

    pub fn potential(&self) -> i32 {
        self.potential
    }

    pub fn advance(&mut self, input: i64) -> Signal {
        let mut population = Neurons::new([*self]);
        scalar::advance(&mut population, &[input.clamp(-262144, 262144) as i32]);
        *self = population.snapshot(0);
        self.output
    }
}
