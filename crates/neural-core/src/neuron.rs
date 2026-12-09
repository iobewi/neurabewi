use crate::{scale, signal, Signal, ONE};

/// All coefficients are unsigned Q15, clamped to unity.
#[derive(Clone, Copy, Debug)]
pub struct Neuron {
    potential: i32,
    activity: u16,
    output: Signal,
    retention: u16,
    activity_retention: u16,
    adaptation_gain: u16,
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
        let v = scale(i64::from(self.potential), self.retention)
            + input.clamp(-262144, 262144);
        self.potential = v.clamp(-262144, 262144) as i32;
        let attenuation = scale(i64::from(self.activity), self.adaptation_gain) as u16;
        self.output = signal(scale(i64::from(signal(i64::from(self.potential))), ONE - attenuation));
        let retention = self.activity_retention.min(ONE);
        let magnitude = i64::from(self.output).abs();
        self.activity = (scale(i64::from(self.activity), retention)
            + scale(magnitude, ONE - retention)).clamp(0, i64::from(ONE)) as u16;
        self.output
    }
}
