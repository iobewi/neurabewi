//! Candidate ideal quantization boundary. No privileged angle or velocity.
use crate::State;

/// Physical sensor transfer laws and raw acquisition building blocks.
pub mod physical;

/// Virtual time, conversion windows and publication contracts.
pub mod timing;

/// Q15 perceptions available to the child, each relative to its full scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Perception {
    /// Phase A current.
    pub current_a: i16,
    /// Phase B current.
    pub current_b: i16,
    /// Phase A averaged voltage.
    pub voltage_a: i16,
    /// Phase B averaged voltage.
    pub voltage_b: i16,
    /// DC bus voltage.
    pub supply: i16,
    /// Winding temperature.
    pub temperature: i16,
}

/// Full scales mapping physical quantities to Q15 perceptions.
#[derive(Clone, Copy, Debug)]
pub struct SensorScale {
    current_full_scale_a: f64,
    voltage_full_scale_v: f64,
    temperature_full_scale_c: f64,
}

impl SensorScale {
    /// Full scales in ampere, volt and °C; `None` unless all are finite and positive.
    #[must_use]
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
    // Rounded and clamped to the i16 range first: the conversion is exact.
    #[allow(clippy::cast_possible_truncation)]
    let q = (value / full_scale * 32768.0)
        .round()
        .clamp(-32768.0, 32767.0) as i16;
    q
}
