//! SIM-02b: independent RL decay, diode events and regenerative behavior.
use hw_hr8833::{Decay, Direction, Drive, Duty, Excitation};
use stepper_sim::bridge::{self, Diodes};
use stepper_sim::{Error, Load, Motor, Parameters};

const DIODES: Diodes = Diodes {
    forward_drop_v: 0.5,
};

fn plant(h: f64) -> Motor {
    let mut p = Parameters::experimental();
    p.copper_temp_coefficient = 0.0;
    p.max_substep_s = h;
    Motor::new(p, 0.0).unwrap()
}

fn step(m: &mut Motor, mode: Drive, dt: f64) {
    bridge::step_static_with_diodes(m, mode, Drive::Brake, Load::default(), dt, DIODES).unwrap();
}

fn expected_decay(initial: f64, p: Parameters, t: f64) -> f64 {
    let clamp = p.supply_v + 2.0 * DIODES.forward_drop_v;
    let offset = clamp / p.resistance_ohm;
    ((initial + offset) * (-p.resistance_ohm * t / p.inductance_h).exp() - offset).max(0.0)
}

#[test]
fn diode_decay_matches_rl_and_stops_at_zero() {
    for h in [10e-6, 5e-6, 2.5e-6] {
        let mut m = plant(h);
        step(&mut m, Drive::Forward, 0.001);
        let initial = m.observe().current_a;
        let p = m.parameters();
        let clamp = p.supply_v + 2.0 * DIODES.forward_drop_v;
        let extinction =
            p.inductance_h / p.resistance_ohm * (initial * p.resistance_ohm / clamp).ln_1p();
        let dt = extinction / 7.3;
        for sample in 1..=12 {
            step(&mut m, Drive::Coast, dt);
            let s = m.observe();
            let expected = expected_decay(initial, p, f64::from(sample) * dt);
            assert!((s.current_a - expected).abs() < 1e-8);
            assert!(s.current_a >= 0.0);
            if sample <= 7 {
                assert!((s.voltage_a + clamp).abs() < 1e-12);
            } else {
                assert_eq!(s.current_a.to_bits(), 0.0_f64.to_bits());
                assert_eq!(s.voltage_a.to_bits(), s.back_emf_a_v.to_bits());
            }
        }
    }
}

#[test]
fn commutation_preserves_current_and_reverse_symmetry() {
    let mut a = plant(10e-6);
    let mut b = plant(10e-6);
    step(&mut a, Drive::Forward, 0.001);
    step(&mut b, Drive::Reverse, 0.001);
    let initial = a.observe().current_a;
    step(&mut a, Drive::Coast, 1e-9);
    step(&mut b, Drive::Coast, 1e-9);
    assert!((a.observe().current_a - initial).abs() < 1e-5);
    assert!((a.observe().current_a + b.observe().current_a).abs() < 1e-12);
    for _ in 0..100 {
        step(&mut a, Drive::Coast, 10e-6);
        step(&mut b, Drive::Coast, 10e-6);
        assert!((a.observe().current_a + b.observe().current_a).abs() < 1e-12);
        assert!((a.observe().voltage_a + b.observe().voltage_a).abs() < 1e-12);
    }
}

#[test]
fn fast_pwm_matches_piecewise_analytic_response() {
    // Exercise both discontinuous and continuous conduction. In the latter
    // case the end-of-period current must be nonzero, not merely zero vs zero.
    for duty in [16384, 49151, 58982, 62258] {
        let mut m = plant(10e-6);
        let p = m.parameters();
        let period = 50e-6;
        let on = period * f64::from(duty) / f64::from(u16::MAX);
        let off = period - on;
        let mut expected = 0.0;
        for _ in 0..400 {
            bridge::step_period_with_diodes(
                &mut m,
                Excitation::Pwm {
                    direction: Direction::Forward,
                    decay: Decay::Fast,
                    duty: Duty(duty),
                },
                Excitation::Coast,
                Load::default(),
                period,
                DIODES,
            )
            .unwrap();
            expected = p.supply_v / p.resistance_ohm
                + (expected - p.supply_v / p.resistance_ohm)
                    * (-p.resistance_ohm * on / p.inductance_h).exp();
            expected = expected_decay(expected, p, off);
            assert!((m.observe().current_a - expected).abs() < 1e-8);
        }
        if duty == 16384 {
            assert_eq!(m.observe().current_a.to_bits(), 0.0_f64.to_bits());
        } else {
            assert!(expected > 0.5);
            assert!(m.observe().current_a > 0.5);
        }
        assert!((m.observe().time_s - 400.0 * period).abs() < 1e-12);
    }
}

#[test]
fn diode_decay_converges_at_fourth_order_before_extinction() {
    // Compare the same physical time on nested substep grids, before the
    // zero-current event. Start from the observed initial current so the
    // excitation transient does not contaminate the decay error.
    let mut errors = [0.0; 3];
    for (index, h) in [10e-6, 5e-6, 2.5e-6].into_iter().enumerate() {
        let mut m = plant(h);
        step(&mut m, Drive::Forward, 0.001);
        let initial = m.observe().current_a;
        let p = m.parameters();
        for sample in 1..=4 {
            step(&mut m, Drive::Coast, 100e-6);
            let expected = expected_decay(initial, p, f64::from(sample) * 100e-6);
            assert!(expected > 0.0);
            let error = (m.observe().current_a - expected).abs();
            errors[index] = f64::max(errors[index], error);
        }
    }
    // A band around 16 accommodates finite precision and the asymptotic
    // truncation error; both refinements must exhibit fourth-order behavior.
    for pair in errors.windows(2) {
        assert!(pair[1] > 0.0);
        let ratio = pair[0] / pair[1];
        assert!((12.0..=20.0).contains(&ratio), "{errors:?}");
    }
}

#[test]
fn open_winding_regenerates_only_above_clamp() {
    let mut p = Parameters::experimental();
    p.electrical_cycles_per_rev = 1;
    p.detent_torque_nm = 0.0;
    p.viscous_nm_s = 0.0;
    p.inertia_kg_m2 = 0.01;
    let mut m = Motor::new(p, 0.0).unwrap();
    let load = Load {
        parent_torque_nm: 600.0,
        gravity_nm: 0.0,
    };
    let coast = |m: &mut Motor, dt| {
        bridge::step_static_with_diodes(m, Drive::Coast, Drive::Coast, load, dt, DIODES).unwrap();
    };
    coast(&mut m, 0.0002);
    let open = m.observe();
    assert_eq!(open.current_b.to_bits(), 0.0_f64.to_bits());
    assert_eq!(open.voltage_b.to_bits(), open.back_emf_b_v.to_bits());
    coast(&mut m, 0.0008);
    let conducting = m.observe();
    let clamp = p.supply_v + 2.0 * DIODES.forward_drop_v;
    assert!(conducting.back_emf_b_v > clamp);
    assert!(conducting.current_b < 0.0);
    assert!((conducting.voltage_b - clamp).abs() < 1e-12);
    assert!(conducting.voltage_b * conducting.current_b < 0.0);
}

#[test]
fn diode_decay_returns_energy_and_dissipates_copper_and_diode_losses() {
    let mut m = plant(5e-6);
    step(&mut m, Drive::Forward, 0.001);
    let p = m.parameters();
    let initial = m.observe().current_a;
    let energy = 0.5 * p.inductance_h * initial.powi(2);
    let h = 1e-6;
    let mut returned = 0.0;
    let mut diode_loss = 0.0;
    let mut copper_loss = 0.0;
    for _ in 0..2000 {
        let before = m.observe().current_a;
        step(&mut m, Drive::Coast, h);
        let after = m.observe().current_a;
        let charge = h * 0.5 * (before + after);
        returned += p.supply_v * charge;
        diode_loss += 2.0 * DIODES.forward_drop_v * charge;
        copper_loss += p.resistance_ohm * h * 0.5 * (before.powi(2) + after.powi(2));
    }
    let final_energy = 0.5 * p.inductance_h * m.observe().current_a.powi(2);
    assert!(returned > 0.0 && diode_loss > 0.0 && copper_loss > 0.0);
    assert!((energy - final_energy - returned - diode_loss - copper_loss).abs() < energy * 1e-3);
}

#[test]
fn invalid_diode_parameters_are_transactional() {
    let mut m = plant(10e-6);
    let before = m.observe();
    for forward_drop_v in [-0.1, f64::NAN, f64::MAX] {
        assert_eq!(
            bridge::step_static_with_diodes(
                &mut m,
                Drive::Coast,
                Drive::Brake,
                Load::default(),
                50e-6,
                Diodes { forward_drop_v },
            ),
            Err(Error::InvalidParameters)
        );
    }
    assert_eq!(m.observe().time_s.to_bits(), before.time_s.to_bits());
    assert_eq!(m.observe().current_a.to_bits(), before.current_a.to_bits());
}

#[test]
fn coast_at_rest_remains_open() {
    let mut m = plant(10e-6);
    bridge::step_static_with_diodes(
        &mut m,
        Drive::Coast,
        Drive::Coast,
        Load::default(),
        0.001,
        DIODES,
    )
    .unwrap();
    assert_eq!(m.observe().current_a.to_bits(), 0.0_f64.to_bits());
    assert_eq!(m.observe().current_b.to_bits(), 0.0_f64.to_bits());
    assert_eq!(m.observe().velocity_rad_s.to_bits(), 0.0_f64.to_bits());
}
