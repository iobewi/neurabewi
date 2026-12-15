//! Adapter for the existing simulated bench.

use crate::measurement::{Frame, Record, Source};
use hw_hr8833::Excitation;
use neurabewi_lab::profile::{BenchProfile, build_profile};
use stepper_sim::Load;
use stepper_sim::bench::{Bench, ChildCommand, Environment};

/// Independent simulation limits. Current checks cover accepted segment
/// endpoints, not guaranteed extrema between them.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Maximum absolute phase current in amperes.
    pub current_a: f64,
    /// Maximum winding and case temperature in Celsius.
    pub temperature_c: f64,
    /// Maximum experiment duration in nanoseconds.
    pub duration_ns: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            current_a: 0.9,
            temperature_c: 45.0,
            duration_ns: 100_000_000,
        }
    }
}

/// A simulation source with an inaccessible private plant.
pub struct SimSource {
    bench: Bench<'static>,
    load: Load,
    limits: Limits,
    period_ns: u64,
    stopped: bool,
}

impl SimSource {
    /// Construct a source from a profile. Only the source owner needs the profile.
    ///
    /// # Errors
    /// Invalid profile or safety limits.
    pub fn new(profile: &BenchProfile, limits: Limits) -> Result<Self, String> {
        if !limits.current_a.is_finite()
            || limits.current_a <= 0.0
            || !limits.temperature_c.is_finite()
            || limits.duration_ns == 0
        {
            return Err("invalid experiment limits".into());
        }
        Ok(Self {
            bench: build_profile(profile)?.without_parent(),
            load: Load {
                parent_torque_nm: 0.0,
                gravity_nm: profile.gravity_nm,
            },
            limits,
            period_ns: u64::from(profile.period_ns),
            stopped: false,
        })
    }

    fn bounded(excitation: Excitation) -> bool {
        match excitation {
            Excitation::Coast => true,
            Excitation::Brake => false,
            Excitation::Pwm { duty, .. } => duty.0 <= u16::MAX / 4,
        }
    }

    fn checked_advance(&mut self, command: ChildCommand) -> Result<Record, String> {
        let start_ns = self.bench.now();
        if !Self::bounded(command.a)
            || !Self::bounded(command.b)
            || start_ns
                .checked_add(self.period_ns)
                .is_none_or(|end| end > self.limits.duration_ns)
        {
            return Err("command or duration limit".into());
        }
        let before = self.bench.observe();
        if before.motor.temperature_c > self.limits.temperature_c
            || before
                .case_temperature_c
                .is_none_or(|t| t > self.limits.temperature_c)
        {
            return Err("initial temperature limit".into());
        }
        let segments = self
            .bench
            .run_cycle_observed(command, self.load, Environment::default())
            .map_err(|e| format!("bench: {e:?}"))?;
        let state = self.bench.observe();
        if segments.iter().any(|segment| {
            segment
                .current_a
                .iter()
                .flatten()
                .any(|i| i.abs() > self.limits.current_a)
        }) || state.motor.temperature_c > self.limits.temperature_c
            || state
                .case_temperature_c
                .is_none_or(|t| t > self.limits.temperature_c)
        {
            return Err("physical safety limit".into());
        }
        Ok(Record {
            start_ns,
            command,
            frame: Frame {
                sar: self.bench.child_frame(),
                phase: self.bench.phase_voltage_frame(),
            },
        })
    }
}

impl Source for SimSource {
    type Error = String;

    fn advance(&mut self, command: ChildCommand) -> Result<Record, Self::Error> {
        if self.stopped {
            return Err("experiment stopped".into());
        }
        let result = self.checked_advance(command);
        self.stopped = result.is_err();
        result
    }
}
