#![forbid(unsafe_code)]
//! Host-only physical plant. Floating point MUST NOT enter neural-core.
//! No commutation policy, position controller, reward or learning is provided.
//! Ground truth is reserved for the parent and experimental observer.

mod electrical;
pub mod hardware;
mod mechanical;
pub mod sensors;
mod thermal;

use std::f64::consts::TAU;

/// Physical constants of the simulated two-phase plant, in SI units.
#[derive(Clone, Copy, Debug)]
pub struct Parameters {
    /// Phase resistance at ambient temperature, in ohm.
    pub resistance_ohm: f64,
    /// Phase inductance, in henry.
    pub inductance_h: f64,
    /// Torque constant / flux derivative, SI reciprocal back-EMF constant.
    pub torque_constant: f64,
    /// Electrical cycles per mechanical revolution (rotor pole pairs).
    pub electrical_cycles_per_rev: u32,
    /// Detent torque amplitude, in N·m.
    pub detent_torque_nm: f64,
    /// Total inertia seen by the rotor, in kg·m².
    pub inertia_kg_m2: f64,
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
    /// DC bus voltage, in volt.
    pub supply_v: f64,
    /// Largest integration substep, in seconds.
    pub max_substep_s: f64,
}

impl Parameters {
    /// Illustrative NEMA17-like parameters, NOT measured or qualified.
    #[must_use]
    pub fn experimental() -> Self {
        Self {
            resistance_ohm: 4.1 / 1.5,
            inductance_h: 0.003,
            torque_constant: 0.18,
            electrical_cycles_per_rev: 50,
            detent_torque_nm: 0.01,
            inertia_kg_m2: 5e-6,
            viscous_nm_s: 0.0001,
            ambient_c: 25.0,
            thermal_capacity_j_k: 25.0,
            thermal_resistance_k_w: 8.0,
            copper_temp_coefficient: 0.00393,
            supply_v: 4.1,
            max_substep_s: 0.00001,
        }
    }

    fn valid(self) -> bool {
        let positive = [
            self.resistance_ohm,
            self.inductance_h,
            self.torque_constant,
            self.inertia_kg_m2,
            self.thermal_capacity_j_k,
            self.thermal_resistance_k_w,
            self.supply_v,
            self.max_substep_s,
        ];
        let nonnegative = [
            self.detent_torque_nm,
            self.viscous_nm_s,
            self.copper_temp_coefficient,
        ];
        positive.iter().all(|v| v.is_finite() && *v > 0.0)
            && nonnegative.iter().all(|v| v.is_finite() && *v >= 0.0)
            && self.ambient_c.is_finite()
            && self.electrical_cycles_per_rev > 0
            && self.max_substep_s <= 0.1 * self.inductance_h / self.resistance_ohm
    }
}

/// Signed averaged bridge voltage command, normalized to the supply.
/// This is NOT a transistor-level HR8833 model or a four-pin truth table.
#[derive(Clone, Copy, Debug, Default)]
pub struct Drive {
    /// Phase A command, Q15 fraction of the supply voltage.
    pub a: i16,
    /// Phase B command, Q15 fraction of the supply voltage.
    pub b: i16,
}

/// External torque plus gravity from a rigid arm; zero angle is vertically down.
/// Gravity coefficient is m*g*l in N*m; inertia is configured separately.
#[derive(Clone, Copy, Debug, Default)]
pub struct Load {
    /// External torque applied by the parent, in N·m.
    pub parent_torque_nm: f64,
    /// Gravity torque amplitude m·g·l, in N·m (non-negative).
    pub gravity_nm: f64,
}

/// Privileged ground truth. Never feed this structure into the child network.
#[derive(Clone, Copy, Debug)]
pub struct State {
    /// Simulated time, in seconds.
    pub time_s: f64,
    /// Phase A current, in ampere.
    pub current_a: f64,
    /// Phase B current, in ampere.
    pub current_b: f64,
    /// Averaged phase A terminal voltage, in volt.
    pub voltage_a: f64,
    /// Averaged phase B terminal voltage, in volt.
    pub voltage_b: f64,
    /// Mechanical rotor angle, in radian (unwrapped).
    pub angle_rad: f64,
    /// Mechanical rotor velocity, in rad/s.
    pub velocity_rad_s: f64,
    /// Winding temperature, in °C.
    pub temperature_c: f64,
}

/// Plant construction and integration errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A parameter is non-finite, out of range, or the substep is too coarse.
    InvalidParameters,
    /// The initial angle is not finite.
    InvalidInitialAngle,
    /// The step duration or the load is invalid, or needs too many substeps.
    InvalidStep,
    /// The bridge excitation is not representable by the averaged model.
    UnsupportedBridgeMode,
    /// Integration produced a non-finite state; the previous state is kept.
    NumericalFailure,
}

/// Simulated motor: parameters plus privileged ground-truth state.
pub struct Motor {
    params: Parameters,
    state: State,
}

impl Motor {
    /// Builds an unpowered motor at rest at `initial_angle_rad`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidParameters`] if `params` is invalid, and
    /// [`Error::InvalidInitialAngle`] if the angle is not finite.
    pub fn new(params: Parameters, initial_angle_rad: f64) -> Result<Self, Error> {
        if !params.valid() {
            return Err(Error::InvalidParameters);
        }
        if !initial_angle_rad.is_finite() {
            return Err(Error::InvalidInitialAngle);
        }
        Ok(Self {
            params,
            state: State {
                time_s: 0.0,
                current_a: 0.0,
                current_b: 0.0,
                voltage_a: 0.0,
                voltage_b: 0.0,
                angle_rad: initial_angle_rad,
                velocity_rad_s: 0.0,
                temperature_c: params.ambient_c,
            },
        })
    }

    /// Parameters the motor was built with.
    #[must_use]
    pub fn parameters(&self) -> Parameters {
        self.params
    }

    /// Privileged observer interface, separate from electrical perceptions.
    #[must_use]
    pub fn observe(&self) -> State {
        self.state
    }

    /// Advance with constant averaged voltage and parent torque over dt.
    /// Failure leaves the previous state intact. No hidden clipping of current or torque.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidStep`] for a non-finite or non-positive `dt_s`, an
    /// invalid load, or more than 100 000 substeps; [`Error::NumericalFailure`]
    /// if the integration leaves the finite domain.
    pub fn step(&mut self, drive: Drive, load: Load, dt_s: f64) -> Result<(), Error> {
        if !dt_s.is_finite()
            || dt_s <= 0.0
            || !load.parent_torque_nm.is_finite()
            || !load.gravity_nm.is_finite()
            || load.gravity_nm < 0.0
        {
            return Err(Error::InvalidStep);
        }
        let count = (dt_s / self.params.max_substep_s).ceil();
        if !count.is_finite() || count > 100_000.0 {
            return Err(Error::InvalidStep);
        }
        // `count` is finite and within [0, 100 000]: the conversion is exact.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let count = (count as u32).max(1);
        let h = dt_s / f64::from(count);
        let p = self.params;
        let mut s = self.state;
        s.voltage_a = electrical::voltage(drive.a, p.supply_v);
        s.voltage_b = electrical::voltage(drive.b, p.supply_v);
        for _ in 0..count {
            let phi = (s.angle_rad.rem_euclid(TAU) * f64::from(p.electrical_cycles_per_rev))
                .rem_euclid(TAU);
            let (sin, cos) = phi.sin_cos();
            let resistance = thermal::resistance(&p, s.temperature_c);
            if !resistance.is_finite() || resistance <= 0.0 {
                return Err(Error::NumericalFailure);
            }
            // FCEM évaluée à l'angle du milieu du sous-pas : la geler à l'angle
            // initial déphase le courant de ωe·h/2 (erreur d'ordre 1, SIM-01/MOT-06).
            let phi_mid = phi + 0.5 * h * s.velocity_rad_s * f64::from(p.electrical_cycles_per_rev);
            let (sin_mid, cos_mid) = phi_mid.sin_cos();
            let emf_a = -p.torque_constant * s.velocity_rad_s * sin_mid;
            let emf_b = p.torque_constant * s.velocity_rad_s * cos_mid;
            let torque = p.torque_constant * (-s.current_a * sin + s.current_b * cos);
            let heat = resistance * (s.current_a * s.current_a + s.current_b * s.current_b);
            let ia = electrical::advance(
                s.current_a,
                s.voltage_a,
                emf_a,
                resistance,
                p.inductance_h,
                h,
            );
            let ib = electrical::advance(
                s.current_b,
                s.voltage_b,
                emf_b,
                resistance,
                p.inductance_h,
                h,
            );
            let velocity = mechanical::advance(&p, &s, load, torque, phi, h);
            let temperature = thermal::advance(&p, s.temperature_c, heat, h);
            s.angle_rad += h * velocity;
            s.velocity_rad_s = velocity;
            s.current_a = ia;
            s.current_b = ib;
            s.temperature_c = temperature;
            s.time_s += h;
            if ![s.angle_rad, velocity, ia, ib, temperature, s.time_s]
                .iter()
                .all(|v| v.is_finite())
            {
                return Err(Error::NumericalFailure);
            }
        }
        self.state = s;
        Ok(())
    }

    /// Ideal quantized perception of the electrical state, without privileged angle.
    #[must_use]
    pub fn perceive(&self, scale: &sensors::SensorScale) -> sensors::Perception {
        scale.sample(&self.state, self.params.supply_v)
    }
}
