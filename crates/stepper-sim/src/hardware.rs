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
    /// DC bus voltage, in volt.
    pub supply_v: f64,
    /// Load inertia added to the rotor inertia, in kg·m².
    pub extra_inertia_kg_m2: f64,
    /// Independent calibrated torque constant; holding torque alone is ambiguous.
    pub torque_constant: f64,
    /// Viscous friction coefficient, in N·m·s/rad.
    pub viscous_nm_s: f64,
    /// Ambient temperature, in °C.
    pub ambient_c: f64,
    /// Lumped thermal capacity of the windings, in J/K.
    pub thermal_capacity_j_k: f64,
    /// Thermal resistance from windings to ambient, in K/W.
    pub thermal_resistance_k_w: f64,
    /// Copper resistance temperature coefficient, in 1/K.
    pub copper_temp_coefficient: f64,
    /// Largest integration substep, in seconds.
    pub max_substep_s: f64,
}

/// Derive plant quantities from the hardware description, without silent defaults.
///
/// # Errors
///
/// [`Error::InvalidParameters`] if the description is invalid, is not a
/// two-phase bipolar motor, lacks rotor inertia or detent torque, or if the
/// resulting parameters are invalid.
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
#[must_use]
pub fn averaged_slow_decay(excitation: Excitation) -> Option<i16> {
    match excitation {
        Excitation::Brake => Some(0),
        Excitation::Pwm {
            decay: hw_hr8833::Decay::Slow,
            ..
        } => {
            let (Duty(a), Duty(b)) = excitation.duties();
            let q = (i64::from(a) - i64::from(b)) * 32768 / 65535;
            i16::try_from(q.clamp(-32768, 32767)).ok()
        }
        _ => None,
    }
}

/// Unsupported bridge modes are explicit errors, with no plant advance.
///
/// # Errors
///
/// [`Error::UnsupportedBridgeMode`] for coast or fast decay, otherwise the
/// errors of [`Motor::step`].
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
#[must_use]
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
#[must_use]
pub fn voltage_sample(divider: &RcDivider, ticket: Ticket, actual_uv: i32) -> (Conversion, i32) {
    let attenuated_uv = divider.divided_uv(actual_uv);
    let fs = f64::from(ticket.pga.full_scale_uv());
    // Rounded and clamped to the i16 range first: the conversion is exact.
    #[allow(clippy::cast_possible_truncation)]
    let raw = (f64::from(attenuated_uv) * 32768.0 / fs)
        .round()
        .clamp(-32768.0, 32767.0) as i16;
    let conversion = Conversion { ticket, raw };
    let reconstructed = divider.input_uv(conversion.microvolts());
    (conversion, reconstructed)
}

/// Forward resistive divider followed by the shared hardware NTC reconstruction.
/// Caller supplies resistance from the physical thermal/NTC model.
///
/// # Errors
///
/// The [`RailFault`] reported by `hw_ntc` when the output sits on a rail.
pub fn temperature_sample(
    bridge: &SensorDivider,
    table: &NtcTable<'_>,
    actual_ohm: u32,
) -> Result<Temperature, RailFault> {
    hw_ntc::temperature_from_output(bridge, table, bridge.output_uv(actual_ohm))
}

/// Parent-only ideal encoder code. Use `hw_as5600::AngleTracker` for tracking.
#[must_use]
pub fn parent_raw_angle(motor: &Motor) -> u16 {
    let fraction =
        motor.observe().angle_rad.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU;
    // 4096 codes per revolution: exact in f64.
    #[allow(clippy::cast_precision_loss)]
    let codes = hw_as5600::CODES_PER_REV as f64;
    // `fraction` is in [0, 1], so the floored value is in [0, 4096].
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let code = (fraction * codes).floor() as u16;
    code & 0x0fff
}
