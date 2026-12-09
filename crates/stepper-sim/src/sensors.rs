//! Candidate ideal quantization boundary. No privileged angle or velocity.
use crate::State;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Perception {
    pub current_a: i16,
    pub current_b: i16,
    pub voltage_a: i16,
    pub voltage_b: i16,
    pub supply: i16,
    pub temperature: i16,
}

#[derive(Clone, Copy, Debug)]
pub struct SensorScale {
    current_full_scale_a: f64,
    voltage_full_scale_v: f64,
    temperature_full_scale_c: f64,
}

impl SensorScale {
    pub fn new(current_a: f64, voltage_v: f64, temperature_c: f64) -> Option<Self> {
        if [current_a, voltage_v, temperature_c]
            .iter()
            .all(|v| v.is_finite() && *v > 0.0)
        {
            Some(Self {
                current_full_scale_a: current_a,
                voltage_full_scale_v: voltage_v,
                temperature_full_scale_c: temperature_c,
            })
        } else {
            None
        }
    }

    pub(crate) fn sample(&self, s: &State, supply: f64) -> Perception {
        Perception {
            current_a: quantize(s.current_a, self.current_full_scale_a),
            current_b: quantize(s.current_b, self.current_full_scale_a),
            voltage_a: quantize(s.voltage_a, self.voltage_full_scale_v),
            voltage_b: quantize(s.voltage_b, self.voltage_full_scale_v),
            supply: quantize(supply, self.voltage_full_scale_v),
            temperature: quantize(s.temperature_c, self.temperature_full_scale_c),
        }
    }
}

fn quantize(value: f64, full_scale: f64) -> i16 {
    (value / full_scale * 32768.0)
        .round()
        .clamp(-32768.0, 32767.0) as i16
}
