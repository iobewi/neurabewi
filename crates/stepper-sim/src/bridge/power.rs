//! SIM-02c: coupled two-phase plant, conducting paths and a common DC link.
//! All parameters are explicit; no device protection or calibration is implied.

use super::coast::{Diodes, Path, scan_events};
use super::for_intervals;
use crate::integration::{self, Boundary};
use crate::{Error, IntegratedState, Load, Motor, Parameters, State};
use hw_hr8833::{Drive, Excitation};

/// Effective resistances of the complete logical bridge current paths.
/// For paralleled physical bridges, use the equivalent path resistances.
#[derive(Clone, Copy, Debug)]
pub struct BridgeModel {
    /// Total on-resistance of the driven path, in ohms.
    pub drive_resistance_ohm: f64,
    /// Total on-resistance of the shorting path, in ohms.
    pub brake_resistance_ohm: f64,
    /// Constant forward drop of one conducting body diode.
    pub diodes: Diodes,
}

/// Electrical source connected to the bus capacitor.
#[derive(Clone, Copy, Debug)]
pub enum Source {
    /// Charged capacitor with no external source or sink.
    Isolated,
    /// Ideal voltage source behind a series resistance.
    Thevenin {
        /// Open-circuit source voltage, in volts.
        voltage_v: f64,
        /// Positive source series resistance, in ohms.
        resistance_ohm: f64,
        /// Whether current may flow back into the source.
        allow_reverse: bool,
    },
}

impl Source {
    fn current(self, bus_v: f64) -> f64 {
        match self {
            Self::Isolated => 0.0,
            Self::Thevenin {
                voltage_v,
                resistance_ohm,
                allow_reverse,
            } => {
                let current = (voltage_v - bus_v) / resistance_ohm;
                if allow_reverse {
                    current
                } else {
                    current.max(0.0)
                }
            }
        }
    }

    fn powers(self, current: f64) -> (f64, f64) {
        match self {
            Self::Isolated => (0.0, 0.0),
            Self::Thevenin {
                voltage_v,
                resistance_ohm,
                ..
            } => (voltage_v * current, resistance_ohm * current * current),
        }
    }

    fn valid(self, capacitance: f64, h: f64) -> bool {
        match self {
            Self::Isolated => true,
            Self::Thevenin {
                voltage_v,
                resistance_ohm,
                ..
            } => {
                let tau = resistance_ohm * capacitance;
                voltage_v.is_finite()
                    && voltage_v >= 0.0
                    && resistance_ohm.is_finite()
                    && resistance_ohm > 0.0
                    && tau.is_normal()
                    && h / tau <= 0.1
            }
        }
    }
}

/// Common capacitive DC bus for both logical bridges.
#[derive(Clone, Copy, Debug)]
pub struct BusModel {
    /// DC link capacitance, in farads.
    pub capacitance_f: f64,
    /// Initial charged bus voltage, in volts.
    pub initial_voltage_v: f64,
    /// Source/sink behavior.
    pub source: Source,
}

/// Integrated electrical work since construction, in joules.
/// Gross bus draw/return are summed per phase, not netted across phases.
#[derive(Clone, Copy, Debug, Default)]
pub struct Energy {
    /// Signed work delivered by the ideal upstream source (negative when sinking).
    pub source_work_j: f64,
    /// Dissipation in the source series resistance.
    pub source_loss_j: f64,
    /// Dissipation in driven and braking MOSFET paths.
    pub switch_loss_j: f64,
    /// Dissipation in the two conducting body diodes.
    pub diode_loss_j: f64,
    /// Gross energy drawn from the common bus by both bridges.
    pub bus_drawn_j: f64,
    /// Gross energy returned to the common bus by both bridges.
    pub bus_returned_j: f64,
}

/// Privileged observation, not a child-network sensor interface.
#[derive(Clone, Copy, Debug)]
pub struct PoweredState {
    /// Carcass temperature when the optional two-node network is enabled.
    pub case_temperature_c: Option<f64>,
    /// Coupled motor state at the same simulated instant.
    pub motor: State,
    /// Actual common bus voltage, in volts.
    pub bus_voltage_v: f64,
    /// Cumulative electrical energy accounting.
    pub energy: Energy,
}

#[derive(Clone, Copy)]
struct PoweredPlantState {
    case_temperature_c: Option<f64>,
    motor: IntegratedState,
    bus_voltage_v: f64,
    energy: Energy,
}

type Vector = [f64; 12];

fn motor_vector(s: State) -> [f64; 5] {
    [
        s.current_a,
        s.current_b,
        s.angle_rad,
        s.velocity_rad_s,
        s.temperature_c,
    ]
}

fn pack(s: PoweredPlantState) -> Vector {
    let [ia, ib, angle, omega, temperature] = motor_vector(s.motor.local);
    let e = s.energy;
    [
        ia,
        ib,
        angle,
        omega,
        temperature,
        s.bus_voltage_v,
        e.source_work_j,
        e.source_loss_j,
        e.switch_loss_j,
        e.diode_loss_j,
        e.bus_drawn_j,
        e.bus_returned_j,
    ]
}

fn phase(s: PoweredPlantState, index: usize) -> (f64, f64) {
    if index == 0 {
        (s.motor.local.current_a, s.motor.local.back_emf_a_v)
    } else {
        (s.motor.local.current_b, s.motor.local.back_emf_b_v)
    }
}

impl Path {
    fn powered_boundary(self, bridge: BridgeModel, bus_v: f64, clamp: f64) -> Boundary {
        match self {
            Self::Forward => Boundary::Series {
                rail_v: bus_v,
                resistance_ohm: bridge.drive_resistance_ohm,
            },
            Self::Reverse => Boundary::Series {
                rail_v: -bus_v,
                resistance_ohm: bridge.drive_resistance_ohm,
            },
            Self::Brake => Boundary::Series {
                rail_v: 0.0,
                resistance_ohm: bridge.brake_resistance_ohm,
            },
            Self::Positive => Boundary::Fixed(-clamp),
            Self::Negative => Boundary::Fixed(clamp),
            Self::Open => Boundary::Open,
        }
    }

    // Bus current is positive when drawn. During event localization a fixed
    // path is extrapolated smoothly; only the physical segment is committed.
    fn powers(self, bridge: BridgeModel, current: f64) -> (f64, f64, f64) {
        match self {
            Self::Forward => (
                current,
                bridge.drive_resistance_ohm * current * current,
                0.0,
            ),
            Self::Reverse => (
                -current,
                bridge.drive_resistance_ohm * current * current,
                0.0,
            ),
            Self::Brake => (0.0, bridge.brake_resistance_ohm * current * current, 0.0),
            Self::Positive => (-current, 0.0, 2.0 * bridge.diodes.forward_drop_v * current),
            Self::Negative => (current, 0.0, -2.0 * bridge.diodes.forward_drop_v * current),
            Self::Open => (0.0, 0.0, 0.0),
        }
    }
}

#[derive(Clone, Copy)]
struct Model {
    motor: Parameters,
    bridge: BridgeModel,
    bus: BusModel,
    case: Option<crate::autonomous::CaseThermal>,
}

impl Model {
    fn boundaries(self, paths: [Path; 2], voltage: f64) -> Result<[Boundary; 2], Error> {
        if !voltage.is_finite() || voltage <= 0.0 {
            return Err(Error::NumericalFailure);
        }
        let clamp = self
            .bridge
            .diodes
            .clamp(voltage)
            .map_err(|_| Error::NumericalFailure)?;
        Ok(paths.map(|path| path.powered_boundary(self.bridge, voltage, clamp)))
    }

    fn clamp(self, voltage: f64) -> f64 {
        voltage + 2.0 * self.bridge.diodes.forward_drop_v
    }

    fn derivative(self, x: Vector, load: Load, paths: [Path; 2], h: f64) -> Result<Vector, Error> {
        if !x.iter().all(|v| v.is_finite()) {
            return Err(Error::NumericalFailure);
        }
        let [ia, ib, angle, omega, temperature, voltage, ..] = x;
        let boundaries = self.boundaries(paths, voltage)?;
        let [da, db, dangle, domega, dtemp] = integration::plant_derivative(
            &self.motor,
            load,
            h,
            boundaries,
            [ia, ib, angle, omega, temperature],
        )?;
        let (ja, sa, la) = paths[0].powers(self.bridge, ia);
        let (jb, sb, lb) = paths[1].powers(self.bridge, ib);
        let source_current = self.bus.source.current(voltage);
        let (source_work, source_loss) = self.bus.source.powers(source_current);
        let drawn = voltage * (ja.max(0.0) + jb.max(0.0));
        let returned = voltage * ((-ja).max(0.0) + (-jb).max(0.0));
        let dx = [
            da,
            db,
            dangle,
            domega,
            dtemp,
            (source_current - ja - jb) / self.bus.capacitance_f,
            source_work,
            source_loss,
            sa + sb,
            la + lb,
            drawn,
            returned,
        ];
        if !dx.iter().all(|v| v.is_finite()) {
            return Err(Error::NumericalFailure);
        }
        Ok(dx)
    }

    fn advance(
        self,
        s: PoweredPlantState,
        load: Load,
        paths: [Path; 2],
        h: f64,
    ) -> Result<PoweredPlantState, Error> {
        let (x, case_temperature_c) = if let Some(case) = self.case {
            let initial = s.case_temperature_c.ok_or(Error::NumericalFailure)?;
            let original = pack(s);
            let mut extended = [0.0; 13];
            extended[..12].copy_from_slice(&original);
            extended[12] = initial;
            let result = integration::rk4(extended, h, |x| {
                let mut electrical = [0.0; 12];
                electrical.copy_from_slice(&x[..12]);
                let mut dx = self.derivative(electrical, load, paths, h)?;
                let (correction, case_rate) = case.derivatives(self.motor, x[4], x[12])?;
                dx[4] += correction;
                if !dx[4].is_finite() {
                    return Err(Error::NumericalFailure);
                }
                let mut out = [0.0; 13];
                out[..12].copy_from_slice(&dx);
                out[12] = case_rate;
                Ok(out)
            })?;
            let mut electrical = [0.0; 12];
            electrical.copy_from_slice(&result[..12]);
            (electrical, Some(result[12]))
        } else {
            (
                integration::rk4(pack(s), h, |x| self.derivative(x, load, paths, h))?,
                None,
            )
        };
        let [
            ia,
            ib,
            angle,
            omega,
            temperature,
            voltage,
            work,
            source_loss,
            switch_loss,
            diode_loss,
            drawn,
            returned,
        ] = x;
        let motor = integration::finish_state(
            &self.motor,
            s.motor,
            [ia, ib, angle, omega, temperature],
            self.boundaries(paths, voltage)?,
        )?;
        Ok(PoweredPlantState {
            case_temperature_c,
            motor,
            bus_voltage_v: voltage,
            energy: Energy {
                source_work_j: work,
                source_loss_j: source_loss,
                switch_loss_j: switch_loss,
                diode_loss_j: diode_loss,
                bus_drawn_j: drawn,
                bus_returned_j: returned,
            },
        })
    }

    fn substep(
        self,
        mut s: PoweredPlantState,
        load: Load,
        modes: [Drive; 2],
        h: f64,
        visit: &mut impl FnMut(PoweredPlantState, PoweredPlantState, [Path; 2], f64),
    ) -> Result<PoweredPlantState, Error> {
        let mut paths = std::array::from_fn(|i| {
            let (current, emf) = phase(s, i);
            Path::select(modes[i], current, emf, self.clamp(s.bus_voltage_v))
        });
        if !modes.contains(&Drive::Coast) {
            let end = self.advance(s, load, paths, h)?;
            visit(s, end, paths, h);
            return Ok(end);
        }
        let mut remaining = h;
        for _ in 0..16 {
            let advance = |dt| self.advance(s, load, paths, dt);
            let crossed = |state: PoweredPlantState, i: usize| {
                let (current, emf) = phase(state, i);
                paths[i].crossed(current, emf, self.clamp(state.bus_voltage_v))
            };
            let (end, events) = scan_events(remaining, advance, crossed)?;
            let first = events[0].min(events[1]);
            if !first.is_finite() {
                visit(s, end, paths, remaining);
                return Ok(end);
            }
            let mut at = self.advance(s, load, paths, first)?;
            visit(s, at, paths, first);
            for (i, event) in events.iter().enumerate() {
                if *event - first <= remaining * 1e-12 {
                    if i == 0 {
                        at.motor.local.current_a = 0.0;
                    } else {
                        at.motor.local.current_b = 0.0;
                    }
                    paths[i] = paths[i].after_event(phase(at, i).1, self.clamp(at.bus_voltage_v));
                }
            }
            at.motor = integration::finish_state(
                &self.motor,
                at.motor,
                motor_vector(at.motor.local),
                self.boundaries(paths, at.bus_voltage_v)?,
            )?;
            s = at;
            remaining -= first;
            if remaining <= 0.0 {
                return Ok(s);
            }
        }
        Err(Error::NumericalFailure)
    }

    fn step(
        self,
        s: PoweredPlantState,
        modes: [Drive; 2],
        load: Load,
        dt_s: f64,
    ) -> Result<PoweredPlantState, Error> {
        self.step_segments(s, modes, load, dt_s, &mut |_, _, _, _| {})
    }

    fn step_segments(
        self,
        mut s: PoweredPlantState,
        modes: [Drive; 2],
        load: Load,
        dt_s: f64,
        visit: &mut impl FnMut(PoweredPlantState, PoweredPlantState, [Path; 2], f64),
    ) -> Result<PoweredPlantState, Error> {
        if !dt_s.is_finite()
            || dt_s <= 0.0
            || !load.parent_torque_nm.is_finite()
            || !load.gravity_nm.is_finite()
            || load.gravity_nm < 0.0
        {
            return Err(Error::InvalidStep);
        }
        let count = (dt_s / self.motor.max_substep_s).ceil();
        if !count.is_finite() || count > 100_000.0 {
            return Err(Error::InvalidStep);
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let count = (count as u32).max(1);
        let h = dt_s / f64::from(count);
        let end_time = s.motor.local.time_s + dt_s;
        if !end_time.is_finite() || end_time <= s.motor.local.time_s {
            return Err(Error::NumericalFailure);
        }
        for _ in 0..count {
            s = self.substep(s, load, modes, h, visit)?;
        }
        s.motor.local.time_s = end_time;
        Ok(s)
    }
}

/// Explicit brake common-mode assumption for the terminal observation model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrakeRail {
    /// Both braking paths connect to ground.
    Low,
    /// Both braking paths connect to the DC bus.
    High,
}

/// Motor with a dynamic common bus and explicit bridge conduction losses.
/// The ideal SIM-01/SIM-02a/b APIs remain available independently.
#[derive(Clone)]
pub struct PoweredMotor {
    model: Model,
    state: PoweredPlantState,
}

impl PoweredMotor {
    /// Construct a motor at rest and initialize the common bus.
    ///
    /// # Errors
    /// Invalid plant, bridge or bus parameters, or an unsupported numerical
    /// envelope. Initial bus voltage must be strictly positive.
    pub fn new(
        params: Parameters,
        initial_angle_rad: f64,
        bridge: BridgeModel,
        bus: BusModel,
    ) -> Result<Self, Error> {
        let motor = Motor::new(params, initial_angle_rad)?;
        let h = params.max_substep_s;
        let lc = params.inductance_h * bus.capacitance_f;
        let resistances = [bridge.drive_resistance_ohm, bridge.brake_resistance_ohm];
        if !bus.capacitance_f.is_finite()
            || bus.capacitance_f <= 0.0
            || !bus.initial_voltage_v.is_finite()
            || bus.initial_voltage_v <= 0.0
            || !lc.is_normal()
            || h * 2.0_f64.sqrt() / lc.sqrt() > 0.1
            || !bus.source.valid(bus.capacitance_f, h)
            || !resistances.iter().all(|r| {
                r.is_finite()
                    && *r >= 0.0
                    && h * (params.resistance_ohm + r) / params.inductance_h <= 0.1
            })
        {
            return Err(Error::InvalidParameters);
        }
        bridge.diodes.clamp(bus.initial_voltage_v)?;
        Ok(Self {
            model: Model {
                motor: params,
                bridge,
                bus,
                case: None,
            },
            state: PoweredPlantState {
                case_temperature_c: None,
                motor: motor.state,
                bus_voltage_v: bus.initial_voltage_v,
                energy: Energy::default(),
            },
        })
    }

    /// Enable the two-node thermal network at construction time.
    /// The original winding thermal resistance is interpreted as copper-to-case.
    ///
    /// # Errors
    /// Invalid thermal configuration or a plant that has already advanced.
    pub fn with_case_thermal(
        mut self,
        case: crate::autonomous::CaseThermal,
    ) -> Result<Self, Error> {
        if self.state.motor.local.time_s.to_bits() != 0.0_f64.to_bits()
            || self.model.motor.ambient_c <= -273.15
            || !case.valid(self.model.motor)
        {
            return Err(Error::InvalidParameters);
        }
        self.model.case = Some(case);
        self.state.case_temperature_c = Some(self.model.motor.ambient_c);
        Ok(self)
    }

    /// Privileged motor, bus voltage and integrated work observation.
    #[must_use]
    pub fn observe(&self) -> PoweredState {
        PoweredState {
            case_temperature_c: self.state.case_temperature_c,
            motor: self.state.motor.observe(),
            bus_voltage_v: self.state.bus_voltage_v,
            energy: self.state.energy,
        }
    }

    /// Privileged mechanical angle in radians, in [-π, π).
    #[must_use]
    pub fn rotor_angle_rad(&self) -> f64 {
        self.state.motor.local.angle_rad
    }

    /// Right-limit terminal voltages for the commanded modes, using symmetric
    /// splitting of each total conducting-path resistance. The brake rail is
    /// explicit. Floating common mode is supplied externally, never inferred.
    /// A floating phase without that input returns `None`.
    #[must_use]
    pub fn terminal_voltages(
        &self,
        modes: [Drive; 2],
        brake_rail: BrakeRail,
        floating_common_v: [Option<f64>; 2],
    ) -> [Option<[f64; 2]>; 2] {
        let s = self.state;
        let paths = std::array::from_fn(|i| {
            let (current, emf) = phase(s, i);
            Path::select(modes[i], current, emf, self.model.clamp(s.bus_voltage_v))
        });
        terminal_pairs(self.model, s, paths, brake_rail, floating_common_v)
    }

    /// Integrate the unchanged plant while recording committed fixed-path segments.
    /// Each segment uses the same path on both endpoints, including its left
    /// limit at a diode event. No trial RK or bisection state is exposed.
    /// The returned durations are local seconds, not absolute timestamps.
    ///
    /// # Errors
    /// Same integration errors as [`Self::step_static`]. No state is committed
    /// and no segment list is returned on failure.
    pub(crate) fn step_observed(
        &mut self,
        modes: [Drive; 2],
        load: Load,
        dt_s: f64,
        brake_rail: BrakeRail,
        floating_common_v: [Option<f64>; 2],
    ) -> Result<Vec<TerminalSegment>, Error> {
        let plant = self.model;
        let mut segments = Vec::new();
        let state = plant.step_segments(
            self.state,
            modes,
            load,
            dt_s,
            &mut |a, b, paths, duration| {
                segments.push(TerminalSegment {
                    duration,
                    current: [
                        [a.motor.local.current_a, a.motor.local.current_b],
                        [b.motor.local.current_a, b.motor.local.current_b],
                    ],
                    bus: [a.bus_voltage_v, b.bus_voltage_v],
                    voltage: std::array::from_fn(|i| {
                        [
                            plant.phase_voltage(a, paths[i], i),
                            plant.phase_voltage(b, paths[i], i),
                        ]
                    }),
                    floating_emf: std::array::from_fn(|i| {
                        if matches!(paths[i], Path::Open) && floating_common_v[i].is_none() {
                            Some(f64::midpoint(phase(a, i).1, phase(b, i).1))
                        } else {
                            None
                        }
                    }),
                    start: terminal_pairs(plant, a, paths, brake_rail, floating_common_v),
                    end: terminal_pairs(plant, b, paths, brake_rail, floating_common_v),
                });
            },
        )?;
        self.state = state;
        Ok(segments)
    }

    /// Advance both bridges for a constant command.
    ///
    /// # Errors
    /// Invalid step, departure from the positive-voltage numerical envelope,
    /// or event/integration failure. No motor, bus or ledger state is committed.
    pub fn step_static(&mut self, a: Drive, b: Drive, load: Load, dt_s: f64) -> Result<(), Error> {
        self.state = self.model.step(self.state, [a, b], load, dt_s)?;
        Ok(())
    }

    /// Advance one synchronized edge-aligned PWM period transactionally.
    ///
    /// # Errors
    /// Invalid period, load, or a numerical/event failure.
    pub fn step_period(
        &mut self,
        a: Excitation,
        b: Excitation,
        load: Load,
        period_s: f64,
    ) -> Result<(), Error> {
        let mut pending = self.state;
        for_intervals(a, b, period_s, |ma, mb, dt| {
            pending = self.model.step(pending, [ma, mb], load, dt)?;
            Ok(())
        })?;
        let end = self.state.motor.local.time_s + period_s;
        if !end.is_finite() || end <= self.state.motor.local.time_s {
            return Err(Error::NumericalFailure);
        }
        pending.motor.local.time_s = end;
        self.state = pending;
        Ok(())
    }
}

/// Fixed-path segment of the accepted physical trajectory.
pub(crate) struct TerminalSegment {
    pub(crate) duration: f64,
    pub(crate) current: [[f64; 2]; 2],
    pub(crate) bus: [f64; 2],
    pub(crate) voltage: [[f64; 2]; 2],
    pub(crate) floating_emf: [Option<f64>; 2],
    pub(crate) start: [Option<[f64; 2]>; 2],
    pub(crate) end: [Option<[f64; 2]>; 2],
}

impl Model {
    // The differential winding voltage is defined even on an open path;
    // its common mode is not needed. Use the same electrical boundary
    // equations as the accepted physical path.
    fn phase_voltage(self, s: PoweredPlantState, path: Path, index: usize) -> f64 {
        let (current, emf) = phase(s, index);
        match path {
            Path::Forward => s.bus_voltage_v - self.bridge.drive_resistance_ohm * current,
            Path::Reverse => -s.bus_voltage_v - self.bridge.drive_resistance_ohm * current,
            Path::Brake => -self.bridge.brake_resistance_ohm * current,
            Path::Positive => -(s.bus_voltage_v + 2.0 * self.bridge.diodes.forward_drop_v),
            Path::Negative => s.bus_voltage_v + 2.0 * self.bridge.diodes.forward_drop_v,
            Path::Open => emf,
        }
    }
}

fn terminal_pairs(
    model: Model,
    s: PoweredPlantState,
    paths: [Path; 2],
    brake_rail: BrakeRail,
    floating_common_v: [Option<f64>; 2],
) -> [Option<[f64; 2]>; 2] {
    let bus = s.bus_voltage_v;
    let bridge = model.bridge;
    let diode = bridge.diodes.forward_drop_v;
    std::array::from_fn(|i| {
        let (current, emf) = phase(s, i);
        let half_drive = 0.5 * bridge.drive_resistance_ohm * current;
        let half_brake = 0.5 * bridge.brake_resistance_ohm * current;
        let rail = match brake_rail {
            BrakeRail::Low => 0.0,
            BrakeRail::High => bus,
        };
        match paths[i] {
            Path::Forward => Some([bus - half_drive, half_drive]),
            Path::Reverse => Some([-half_drive, bus + half_drive]),
            Path::Brake => Some([rail - half_brake, rail + half_brake]),
            Path::Positive => Some([-diode, bus + diode]),
            Path::Negative => Some([bus + diode, -diode]),
            Path::Open => floating_common_v[i].map(|cm| [cm + emf * 0.5, cm - emf * 0.5]),
        }
    })
}
