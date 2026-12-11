//! SIM-02c: closed-form RLC/RC references and coupled energy accounting.
use hw_hr8833::{Decay, Direction, Drive, Duty, Excitation};
use stepper_sim::bridge::{BridgeModel, BusModel, Diodes, PoweredMotor, PoweredState, Source};
use stepper_sim::{Error, Load, Parameters};

const BRIDGE: BridgeModel = BridgeModel {
    drive_resistance_ohm: 0.2,
    brake_resistance_ohm: 0.15,
    diodes: Diodes {
        forward_drop_v: 0.5,
    },
};

const BUS: BusModel = BusModel {
    capacitance_f: 0.001,
    initial_voltage_v: 4.1,
    source: Source::Isolated,
};

fn parameters() -> Parameters {
    let mut p = Parameters::experimental();
    p.copper_temp_coefficient = 0.0;
    p.detent_torque_nm = 0.0;
    p.viscous_nm_s = 0.0;
    p.thermal_resistance_k_w = 1e9;
    p.max_substep_s = 5e-6;
    p
}

fn assert_near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:e} vs {expected:e}"
    );
}

fn capacitor_energy(s: PoweredState, bus: BusModel) -> f64 {
    0.5 * bus.capacitance_f * s.bus_voltage_v.powi(2)
}

fn stored_energy(s: PoweredState, p: Parameters, bus: BusModel) -> f64 {
    capacitor_energy(s, bus)
        + 0.5 * p.inductance_h * (s.motor.current_a.powi(2) + s.motor.current_b.powi(2))
        + 0.5 * p.inertia_kg_m2 * s.motor.velocity_rad_s.powi(2)
        + p.thermal_capacity_j_k * (s.motor.temperature_c - p.ambient_c)
}

fn check_bus_balance(before: PoweredState, after: PoweredState, bus: BusModel) {
    let a = before.energy;
    let b = after.energy;
    let expected = (b.source_work_j - a.source_work_j)
        - (b.source_loss_j - a.source_loss_j)
        - (b.bus_drawn_j - a.bus_drawn_j)
        + (b.bus_returned_j - a.bus_returned_j);
    assert_near(
        capacitor_energy(after, bus) - capacitor_energy(before, bus),
        expected,
        1e-9,
    );
}

#[test]
fn isolated_bus_drive_matches_underdamped_rlc() {
    let p = parameters();
    let mut m = PoweredMotor::new(p, 0.0, BRIDGE, BUS).unwrap();
    let before = m.observe();
    let total_r = p.resistance_ohm + BRIDGE.drive_resistance_ohm;
    let alpha = total_r / (2.0 * p.inductance_h);
    let wd = (1.0 / (p.inductance_h * BUS.capacitance_f) - alpha * alpha).sqrt();
    let dt = 0.0001;
    for sample in 1..=10 {
        m.step_static(Drive::Forward, Drive::Brake, Load::default(), dt)
            .unwrap();
        let t = f64::from(sample) * dt;
        let s = m.observe();
        let (sin, cos) = (wd * t).sin_cos();
        let decay = (-alpha * t).exp();
        let expected_i = BUS.initial_voltage_v / (p.inductance_h * wd) * decay * sin;
        let expected_v = BUS.initial_voltage_v * decay * (cos + alpha / wd * sin);
        assert_near(s.motor.current_a, expected_i, 1e-8);
        assert_near(s.bus_voltage_v, expected_v, 1e-8);
        assert_near(
            s.motor.voltage_a,
            expected_v - BRIDGE.drive_resistance_ohm * expected_i,
            2e-8,
        );
    }
    let s = m.observe();
    let magnetic = 0.5 * p.inductance_h * s.motor.current_a.powi(2);
    let loss = capacitor_energy(before, BUS) - capacitor_energy(s, BUS) - magnetic;
    assert_near(
        s.energy.switch_loss_j,
        loss * BRIDGE.drive_resistance_ohm / total_r,
        1e-10,
    );
    assert!(s.energy.switch_loss_j > 0.0);
    check_bus_balance(before, s, BUS);
}

#[test]
fn brake_dissipates_without_bus_current() {
    let p = parameters();
    let mut m = PoweredMotor::new(p, 0.0, BRIDGE, BUS).unwrap();
    m.step_static(Drive::Forward, Drive::Brake, Load::default(), 0.001)
        .unwrap();
    let before = m.observe();
    m.step_static(Drive::Brake, Drive::Brake, Load::default(), 0.001)
        .unwrap();
    let after = m.observe();
    let total_r = p.resistance_ohm + BRIDGE.brake_resistance_ohm;
    let expected = before.motor.current_a * (-total_r * 0.001 / p.inductance_h).exp();
    assert_near(after.motor.current_a, expected, 1e-8);
    assert_near(
        after.motor.voltage_a,
        -BRIDGE.brake_resistance_ohm * expected,
        1e-8,
    );
    assert_eq!(
        after.bus_voltage_v.to_bits(),
        before.bus_voltage_v.to_bits()
    );
    assert_eq!(
        after.energy.bus_drawn_j.to_bits(),
        before.energy.bus_drawn_j.to_bits()
    );
    assert_eq!(
        after.energy.bus_returned_j.to_bits(),
        before.energy.bus_returned_j.to_bits()
    );
    let released = 0.5 * p.inductance_h * (before.motor.current_a.powi(2) - expected.powi(2));
    assert_near(
        after.energy.switch_loss_j - before.energy.switch_loss_j,
        released * BRIDGE.brake_resistance_ohm / total_r,
        1e-10,
    );
}

#[test]
fn diode_regeneration_charges_isolated_capacitor_until_extinction() {
    let p = parameters();
    let mut m = PoweredMotor::new(p, 0.0, BRIDGE, BUS).unwrap();
    m.step_static(Drive::Forward, Drive::Brake, Load::default(), 0.001)
        .unwrap();
    let before = m.observe();
    let initial = before.motor.current_a;
    let diode_drop = 2.0 * BRIDGE.diodes.forward_drop_v;
    let offset_v = before.bus_voltage_v + diode_drop;
    let alpha = p.resistance_ohm / (2.0 * p.inductance_h);
    let wd = (1.0 / (p.inductance_h * BUS.capacitance_f) - alpha * alpha).sqrt();
    let sine_coeff = (-alpha * initial - offset_v / p.inductance_h) / wd;
    let extinction = (initial / -sine_coeff).atan() / wd;
    let t = extinction * 0.5;
    m.step_static(Drive::Coast, Drive::Brake, Load::default(), t)
        .unwrap();
    let (sin, cos) = (wd * t).sin_cos();
    let expected = (-alpha * t).exp() * (initial * cos + sine_coeff * sin);
    assert_near(m.observe().motor.current_a, expected, 1e-8);
    m.step_static(Drive::Coast, Drive::Brake, Load::default(), t + 100e-6)
        .unwrap();
    let after = m.observe();
    let (sin, cos) = (wd * extinction).sin_cos();
    let expected_v =
        -p.inductance_h * (-alpha * extinction).exp() * wd * (-initial * sin + sine_coeff * cos)
            - diode_drop;
    assert_eq!(after.motor.current_a.to_bits(), 0.0_f64.to_bits());
    assert_near(after.bus_voltage_v, expected_v, 1e-8);
    assert!(after.bus_voltage_v > before.bus_voltage_v);
    assert_near(
        after.energy.diode_loss_j - before.energy.diode_loss_j,
        diode_drop * BUS.capacitance_f * (expected_v - before.bus_voltage_v),
        1e-10,
    );
    assert_near(
        after.energy.bus_returned_j - before.energy.bus_returned_j,
        capacitor_energy(after, BUS) - capacitor_energy(before, BUS),
        1e-10,
    );
    check_bus_balance(before, after, BUS);
}

#[test]
fn source_rc_charges_or_absorbs_only_when_allowed() {
    let p = parameters();
    for (initial, allow_reverse) in [(3.0, false), (3.0, true), (5.0, false), (5.0, true)] {
        let bus = BusModel {
            initial_voltage_v: initial,
            source: Source::Thevenin {
                voltage_v: 4.0,
                resistance_ohm: 1.0,
                allow_reverse,
            },
            ..BUS
        };
        let mut m = PoweredMotor::new(p, 0.0, BRIDGE, bus).unwrap();
        let before = m.observe();
        m.step_static(Drive::Coast, Drive::Coast, Load::default(), 0.001)
            .unwrap();
        let after = m.observe();
        let expected = if initial > 4.0 && !allow_reverse {
            initial
        } else {
            4.0 + (initial - 4.0) * (-1.0_f64).exp()
        };
        assert_near(after.bus_voltage_v, expected, 1e-8);
        let work = 4.0 * bus.capacitance_f * (expected - initial);
        assert_near(after.energy.source_work_j, work, 1e-10);
        assert!(after.energy.source_loss_j >= 0.0);
        check_bus_balance(before, after, bus);
    }
}

#[test]
fn generator_conduction_uses_actual_bus_voltage() {
    let mut p = parameters();
    p.electrical_cycles_per_rev = 1;
    p.inertia_kg_m2 = 0.01;
    let mut m = PoweredMotor::new(p, 0.0, BRIDGE, BUS).unwrap();
    let load = Load {
        parent_torque_nm: 600.0,
        gravity_nm: 0.0,
    };
    m.step_static(Drive::Coast, Drive::Coast, load, 0.0002)
        .unwrap();
    let open = m.observe();
    assert_eq!(open.motor.current_b.to_bits(), 0.0_f64.to_bits());
    assert_eq!(
        open.bus_voltage_v.to_bits(),
        BUS.initial_voltage_v.to_bits()
    );
    m.step_static(Drive::Coast, Drive::Coast, load, 0.0008)
        .unwrap();
    let after = m.observe();
    assert!(after.motor.current_b < 0.0);
    assert!(after.bus_voltage_v > BUS.initial_voltage_v);
    assert_near(
        after.motor.voltage_b,
        after.bus_voltage_v + 2.0 * BRIDGE.diodes.forward_drop_v,
        1e-12,
    );
    check_bus_balance(open, after, BUS);
}

#[test]
fn two_phase_pwm_preserves_total_energy_balance() {
    let p = parameters();
    let bus = BusModel {
        capacitance_f: 0.002,
        source: Source::Thevenin {
            voltage_v: 4.1,
            resistance_ohm: 0.5,
            allow_reverse: true,
        },
        ..BUS
    };
    let mut m = PoweredMotor::new(p, 0.0, BRIDGE, bus).unwrap();
    let before = m.observe();
    m.step_static(Drive::Forward, Drive::Reverse, Load::default(), 0.0002)
        .unwrap();
    m.step_static(Drive::Reverse, Drive::Coast, Load::default(), 0.0001)
        .unwrap();
    for _ in 0..100 {
        m.step_period(
            Excitation::Pwm {
                direction: Direction::Forward,
                decay: Decay::Fast,
                duty: Duty(49151),
            },
            Excitation::Pwm {
                direction: Direction::Reverse,
                decay: Decay::Slow,
                duty: Duty(21845),
            },
            Load::default(),
            50e-6,
        )
        .unwrap();
    }
    let after = m.observe();
    let e = after.energy;
    assert!(e.bus_drawn_j > 0.0 && e.bus_returned_j > 0.0);
    assert!(e.switch_loss_j > 0.0 && e.diode_loss_j > 0.0 && e.source_loss_j > 0.0);
    check_bus_balance(before, after, bus);
    // No parent work, gravity, detent or viscous loss. Ambient cooling is
    // negligible with this explicit fixture; copper heat is stored in T.
    let expected = e.source_work_j - e.source_loss_j - e.switch_loss_j - e.diode_loss_j;
    assert_near(
        stored_energy(after, p, bus) - stored_energy(before, p, bus),
        expected,
        1e-8,
    );
}

#[test]
fn depleted_bus_rolls_back_whole_pwm_period() {
    let mut p = parameters();
    p.resistance_ohm = 0.1;
    let mut m = PoweredMotor::new(p, 0.0, BRIDGE, BUS).unwrap();
    let before = m.observe();
    // Brake interval succeeds; the subsequent driven interval exhausts
    // the isolated capacitor. The positive-voltage envelope is then left.
    assert_eq!(
        m.step_period(
            Excitation::Pwm {
                direction: Direction::Forward,
                decay: Decay::Slow,
                duty: Duty(32768)
            },
            Excitation::Brake,
            Load::default(),
            0.01,
        ),
        Err(Error::NumericalFailure)
    );
    let after = m.observe();
    assert_eq!(format!("{before:?}"), format!("{after:?}"));
}

#[test]
fn rejects_invalid_bus_and_bridge_parameters() {
    let p = parameters();
    for capacitance_f in [0.0, -1.0, f64::NAN, 1e-12] {
        assert!(matches!(
            PoweredMotor::new(
                p,
                0.0,
                BRIDGE,
                BusModel {
                    capacitance_f,
                    ..BUS
                }
            ),
            Err(Error::InvalidParameters)
        ));
    }
    assert!(matches!(
        PoweredMotor::new(
            p,
            0.0,
            BridgeModel {
                drive_resistance_ohm: -0.1,
                ..BRIDGE
            },
            BUS
        ),
        Err(Error::InvalidParameters)
    ));
    assert!(matches!(
        PoweredMotor::new(
            p,
            0.0,
            BRIDGE,
            BusModel {
                source: Source::Thevenin {
                    voltage_v: 4.0,
                    resistance_ohm: 0.0,
                    allow_reverse: true
                },
                ..BUS
            }
        ),
        Err(Error::InvalidParameters)
    ));
}
