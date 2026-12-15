#![forbid(unsafe_code)]
//! Host-only physical plant. Floating point MUST NOT enter neural-core.
//! No commutation policy, position controller, reward or learning is provided.
//! Ground truth is reserved for the parent and experimental observer.

pub mod autonomous;
pub mod bench;
pub mod bridge;
mod electrical;
pub mod hardware;
mod integration;
mod mechanical;
pub mod monitoring;
mod position;
pub mod sensors;
mod thermal;
pub mod validation;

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
            && integration::static_envelope(&self)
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
    /// Phase A terminal voltage (averaged or switched), in volt.
    pub voltage_a: f64,
    /// Phase B terminal voltage (averaged or switched), in volt.
    pub voltage_b: f64,
    /// Mechanical rotor angle, in radians (unwrapped). At large magnitudes
    /// the spacing of this observation grows with the number of turns.
    pub angle_rad: f64,
    /// Mechanical rotor velocity, in rad/s.
    pub velocity_rad_s: f64,
    /// Winding temperature, in °C.
    pub temperature_c: f64,
    /// Electromagnetic torque at this instant, in N·m.
    pub torque_nm: f64,
    /// Phase A back EMF at this instant, in volt.
    pub back_emf_a_v: f64,
    /// Phase B back EMF at this instant, in volt.
    pub back_emf_b_v: f64,
}

/// Plant construction and integration errors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A parameter is non-finite, out of range, or the substep is too coarse.
    InvalidParameters,
    /// The initial angle is non-finite or outside the supported range.
    InvalidInitialAngle,
    /// The step duration or the load is invalid, or needs too many substeps.
    InvalidStep,
    /// The bridge excitation is not representable by the averaged model.
    UnsupportedBridgeMode,
    /// A substep exceeds the supported local numerical envelope.
    UnstableStep,
    /// Integration produced an invalid state; the previous state is kept.
    NumericalFailure,
}

/// Internal snapshot for RK4 and the transactional bridge solvers.
#[derive(Clone, Copy)]
struct IntegratedState {
    // All the physical fields of State, with angle_rad stored in [-π, π).
    local: State,
    turns: i64,
}

impl IntegratedState {
    fn observe(self) -> State {
        State {
            angle_rad: position::unwrapped(self.turns, self.local.angle_rad),
            ..self.local
        }
    }
}

/// Simulated motor: parameters plus privileged ground-truth state.
pub struct Motor {
    params: Parameters,
    state: IntegratedState,
}

impl Motor {
    /// Builds an unpowered motor at rest at `initial_angle_rad`.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidParameters`] if `params` is invalid, and
    /// [`Error::InvalidInitialAngle`] if the angle is non-finite or has a
    /// magnitude of at least 2^50 turns (the input is an unwrapped `f64`).
    pub fn new(params: Parameters, initial_angle_rad: f64) -> Result<Self, Error> {
        if !params.valid() {
            return Err(Error::InvalidParameters);
        }
        let (turns, angle_rad) = position::from_radians(initial_angle_rad)?;
        Ok(Self {
            params,
            state: IntegratedState {
                turns,
                local: State {
                    time_s: 0.0,
                    current_a: 0.0,
                    current_b: 0.0,
                    voltage_a: 0.0,
                    voltage_b: 0.0,
                    angle_rad,
                    velocity_rad_s: 0.0,
                    temperature_c: params.ambient_c,
                    torque_nm: 0.0,
                    back_emf_a_v: 0.0,
                    back_emf_b_v: 0.0,
                },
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
        self.state.observe()
    }

    /// Advance with constant averaged voltage and parent torque over dt.
    /// Failure leaves the previous state intact. No hidden clipping of current or torque.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidStep`] for a non-finite or non-positive `dt_s`, an
    /// invalid load, or more than 100 000 substeps; [`Error::NumericalFailure`]
    /// if the integration leaves the finite domain or the turn counter overflows; [`Error::UnstableStep`]
    /// if a stage exceeds the supported local numerical envelope.
    pub fn step(&mut self, drive: Drive, load: Load, dt_s: f64) -> Result<(), Error> {
        self.step_voltages(
            electrical::voltage(drive.a, self.params.supply_v),
            electrical::voltage(drive.b, self.params.supply_v),
            load,
            dt_s,
        )
    }

    fn step_voltages(&mut self, va: f64, vb: f64, load: Load, dt_s: f64) -> Result<(), Error> {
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
        s.local.voltage_a = va;
        s.local.voltage_b = vb;
        for _ in 0..count {
            s = integration::advance(&p, s, load, h)?;
        }
        let end_time = self.state.local.time_s + dt_s;
        if !end_time.is_finite() || end_time <= self.state.local.time_s {
            return Err(Error::NumericalFailure);
        }
        s.local.time_s = end_time;
        self.state = s;
        Ok(())
    }

    /// Legacy ideal projection for plant diagnostics. The controller receives
    /// only the raw sensor observations in [`bench::ChildFrame`].
    #[must_use]
    pub fn perceive(&self, scale: &sensors::SensorScale) -> sensors::Perception {
        scale.sample(&self.state.local, self.params.supply_v)
    }
}
