//! SIM-02a: independent truth table, exact rails and switched RL response.
use hw_hr8833::{Decay, Direction, Drive, Duty, Excitation};
use stepper_sim::{Error, Load, Motor, Parameters, bridge};

fn plant() -> Motor {
    let mut p = Parameters::experimental();
    p.copper_temp_coefficient = 0.0;
    Motor::new(p, 0.0).unwrap()
}

fn pwm(direction: Direction, decay: Decay, duty: u16) -> Excitation {
    Excitation::Pwm {
        direction,
        decay,
        duty: Duty(duty),
    }
}

#[test]
fn truth_table_matches_hardware() {
    for mode in [Drive::Forward, Drive::Reverse, Drive::Brake, Drive::Coast] {
        let (a, b) = mode.levels();
        assert_eq!(bridge::decode(a, b), mode);
    }
}

#[test]
fn driven_rails_are_symmetric() {
    let mut a = plant();
    let mut b = plant();
    bridge::step_static(&mut a, Drive::Forward, Drive::Brake, Load::default(), 0.001).unwrap();
    bridge::step_static(&mut b, Drive::Reverse, Drive::Brake, Load::default(), 0.001).unwrap();
    let p = a.parameters();
    let expected =
        p.supply_v / p.resistance_ohm * (1.0 - (-0.001 * p.resistance_ohm / p.inductance_h).exp());
    assert!((a.observe().current_a - expected).abs() < 1e-8);
    assert!((b.observe().current_a + expected).abs() < 1e-8);
    assert_eq!(a.observe().voltage_a.to_bits(), p.supply_v.to_bits());
    assert_eq!(b.observe().voltage_a.to_bits(), (-p.supply_v).to_bits());
}

#[test]
fn slow_pwm_matches_piecewise_rl() {
    let mut m = plant();
    let p = m.parameters();
    let period = 50e-6;
    let duty = 32768;
    let active = period * f64::from(duty) / f64::from(u16::MAX);
    let inactive = period - active;
    let rate = p.resistance_ohm / p.inductance_h;
    let mut expected = 0.0;
    for _ in 0..100 {
        bridge::step_period(
            &mut m,
            pwm(Direction::Forward, Decay::Slow, duty),
            Excitation::Brake,
            Load::default(),
            period,
        )
        .unwrap();
        expected *= (-rate * inactive).exp();
        expected = p.supply_v / p.resistance_ohm
            + (expected - p.supply_v / p.resistance_ohm) * (-rate * active).exp();
        assert!((m.observe().current_a - expected).abs() < 1e-8);
    }
    assert!((m.observe().time_s - 100.0 * period).abs() < 1e-12);
}

#[test]
fn full_and_zero_duty_match_static_modes() {
    for (direction, mode) in [
        (Direction::Forward, Drive::Forward),
        (Direction::Reverse, Drive::Reverse),
    ] {
        for (duty, expected) in [(0, Drive::Brake), (u16::MAX, mode)] {
            let mut a = plant();
            let mut b = plant();
            bridge::step_period(
                &mut a,
                pwm(direction, Decay::Slow, duty),
                Excitation::Brake,
                Load::default(),
                50e-6,
            )
            .unwrap();
            bridge::step_static(&mut b, expected, Drive::Brake, Load::default(), 50e-6).unwrap();
            assert_eq!(
                a.observe().current_a.to_bits(),
                b.observe().current_a.to_bits()
            );
            assert_eq!(
                a.observe().voltage_a.to_bits(),
                b.observe().voltage_a.to_bits()
            );
        }
    }
}

#[test]
fn fast_pwm_failure_rolls_back_active_interval() {
    let mut m = plant();
    let before = m.observe();
    assert_eq!(
        bridge::step_period(
            &mut m,
            pwm(Direction::Forward, Decay::Fast, 32768),
            Excitation::Brake,
            Load::default(),
            50e-6,
        ),
        Err(Error::UnsupportedBridgeMode)
    );
    assert_eq!(m.observe().time_s.to_bits(), before.time_s.to_bits());
    assert_eq!(m.observe().current_a.to_bits(), before.current_a.to_bits());
    assert_eq!(
        m.observe().temperature_c.to_bits(),
        before.temperature_c.to_bits()
    );
}

#[test]
fn independent_duties_match_manual_edges() {
    let mut a = plant();
    let mut b = plant();
    let period = 50e-6;
    bridge::step_period(
        &mut a,
        pwm(Direction::Forward, Decay::Slow, 43690),
        pwm(Direction::Reverse, Decay::Slow, 21845),
        Load::default(),
        period,
    )
    .unwrap();
    for (ma, mb) in [
        (Drive::Brake, Drive::Brake),
        (Drive::Forward, Drive::Brake),
        (Drive::Forward, Drive::Reverse),
    ] {
        bridge::step_static(&mut b, ma, mb, Load::default(), period / 3.0).unwrap();
    }
    let sa = a.observe();
    let sb = b.observe();
    assert!((sa.current_a - sb.current_a).abs() < 1e-12);
    assert!((sa.current_b - sb.current_b).abs() < 1e-12);
    assert!((sa.angle_rad - sb.angle_rad).abs() < 1e-12);
}
