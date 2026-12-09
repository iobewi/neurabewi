//! Reuse hardware contracts; this module is a physical adapter, not a second driver.
//! No privileged position is part of child measurements.
use crate::{Drive, Error, Load, Motor, Parameters};
use hw_ads1115::{Conversion, Ticket};
use hw_hr8833::{Duty, Excitation};
use hw_ina240::{Current, CurrentSense};
use hw_ntc::{NtcTable, RailFault, Temperature};
use hw_rc_divider::{RcDivider, SensorDivider};
use hw_stepper::{StepperMotor, Winding};

/// Parameters not described by hw-stepper (must be supplied by experiment).
pub struct Environment {
    pub supply_v: f64,
    pub extra_inertia_kg_m2: f64,
    /// Independent calibrated torque constant; holding torque alone is ambiguous.
    pub torque_constant: f64,
    pub viscous_nm_s: f64,
    pub ambient_c: f64,
    pub thermal_capacity_j_k: f64,
    pub thermal_resistance_k_w: f64,
    pub copper_temp_coefficient: f64,
    pub max_substep_s: f64,
}

/// Derive plant quantities from the hardware description, without silent defaults.
pub fn parameters(spec: &StepperMotor, env: &Environment) -> Result<Parameters, Error> {
    if spec.validate().is_err()
        || spec.winding != Winding::Bipolar
        || spec.phases != 2
        || !env.extra_inertia_kg_m2.is_finite()
        || env.extra_inertia_kg_m2 < 0.0
    {
        return Err(Error::InvalidParameters);
    }
    let rotor = spec.rotor_inertia_g_cm2.ok_or(Error::InvalidParameters)?;
    let detent = spec.detent_torque_mnm.ok_or(Error::InvalidParameters)?;
    let p = Parameters {
        resistance_ohm: f64::from(spec.phase.resistance_mohm) / 1000.0,
        inductance_h: f64::from(spec.phase.inductance_uh) / 1e6,
        torque_constant: env.torque_constant,
        electrical_cycles_per_rev: spec.electrical_cycles_per_rev(),
        detent_torque_nm: f64::from(detent) / 1000.0,
        inertia_kg_m2: f64::from(rotor) * 1e-7 + env.extra_inertia_kg_m2,
        viscous_nm_s: env.viscous_nm_s,
        ambient_c: env.ambient_c,
        thermal_capacity_j_k: env.thermal_capacity_j_k,
        thermal_resistance_k_w: env.thermal_resistance_k_w,
        copper_temp_coefficient: env.copper_temp_coefficient,
        supply_v: env.supply_v,
        max_substep_s: env.max_substep_s,
    };
    if !p.valid() {
        return Err(Error::InvalidParameters);
    }
    Ok(p)
}

/// Same PWM contract as the physical driver. Only ideal averaged slow decay is
/// supported here: reject coast and fast decay instead of pretending they brake.
pub fn averaged_slow_decay(excitation: Excitation) -> Option<i16> {
    match excitation {
        Excitation::Brake => Some(0),
        Excitation::Pwm {
            decay: hw_hr8833::Decay::Slow,
            ..
        } => {
            let (Duty(a), Duty(b)) = excitation.duties();
            let q = (i64::from(a) - i64::from(b)) * 32768 / 65535;
            Some(q.clamp(-32768, 32767) as i16)
        }
        _ => None,
    }
}

/// Unsupported bridge modes are explicit errors, with no plant advance.
pub fn step_slow_decay(
    motor: &mut Motor,
    a: Excitation,
    b: Excitation,
    load: Load,
    dt: f64,
) -> Result<(), Error> {
    let a = averaged_slow_decay(a).ok_or(Error::UnsupportedBridgeMode)?;
    let b = averaged_slow_decay(b).ok_or(Error::UnsupportedBridgeMode)?;
    motor.step(Drive { a, b }, load, dt)
}

/// Ideal INA240 output and reconstruction using the actual hardware conversion.
/// ADC sampling, noise and latency are not modeled here.
pub fn current_sample(
    sense: &CurrentSense,
    actual_ua: i32,
    min_uv: i32,
    max_uv: i32,
) -> Option<Current> {
    if min_uv >= max_uv {
        return None;
    }
    Some(sense.measure(sense.output_uv(actual_ua), min_uv, max_uv))
}

/// Instantaneous ideal ADS1115 code through the same differential divider and PGA.
/// No claim of single-shot scheduling or input common-mode validation.
pub fn voltage_sample(divider: &RcDivider, ticket: Ticket, actual_uv: i32) -> (Conversion, i32) {
    let divided = divider.divided_uv(actual_uv);
    let fs = f64::from(ticket.pga.full_scale_uv());
    let raw = (f64::from(divided) * 32768.0 / fs)
        .round()
        .clamp(-32768.0, 32767.0) as i16;
    let conversion = Conversion { ticket, raw };
    let reconstructed = divider.input_uv(conversion.microvolts());
    (conversion, reconstructed)
}

/// Forward resistive divider followed by the shared hardware NTC reconstruction.
/// Caller supplies resistance from the physical thermal/NTC model.
pub fn temperature_sample(
    bridge: &SensorDivider,
    table: &NtcTable<'_>,
    actual_ohm: u32,
) -> Result<Temperature, RailFault> {
    hw_ntc::temperature_from_output(bridge, table, bridge.output_uv(actual_ohm))
}

/// Parent-only ideal encoder code. Use hw_as5600::AngleTracker for tracking.
pub fn parent_raw_angle(motor: &Motor) -> u16 {
    let fraction =
        motor.observe().angle_rad.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU;
    ((fraction * hw_as5600::CODES_PER_REV as f64).floor() as u16) & 0x0fff
}
