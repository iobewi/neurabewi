//! Host tests for the raw replay foundation.

use hw_hr8833::{Decay, Direction, Duty, Excitation};
use motor_ident::electrical::replay;
use motor_ident::measurement::Source;
use motor_ident::replay::{Limits, SimSource};
use neurabewi_lab::profile::BenchProfile;
use stepper_sim::bench::ChildCommand;

fn command() -> ChildCommand {
    ChildCommand {
        a: Excitation::Pwm {
            direction: Direction::Forward,
            decay: Decay::Slow,
            duty: Duty(8192),
        },
        b: Excitation::Coast,
    }
}

#[test]
fn same_profile_replays_native_codes_exactly() {
    let profile = BenchProfile::default();
    let limits = Limits::default();
    let mut source = SimSource::new(&profile, limits).unwrap();
    let records: Vec<_> = (0..100)
        .map(|_| source.advance(command()).unwrap())
        .collect();
    let score = replay(&records, &profile, limits).unwrap();
    assert_eq!(score.squared, [0.0; 6]);
    assert!(score.count[0] > 0);
    assert!(score.count[4] > 0);
    assert!(score.count[4] < 100);
}

#[test]
fn unsafe_duty_latches_source_failure() {
    let mut source = SimSource::new(&BenchProfile::default(), Limits::default()).unwrap();
    let unsafe_command = ChildCommand {
        a: Excitation::Pwm {
            direction: Direction::Forward,
            decay: Decay::Slow,
            duty: Duty::FULL,
        },
        b: Excitation::Coast,
    };
    assert!(source.advance(unsafe_command).is_err());
    assert!(source.advance(command()).is_err());
}

#[test]
fn raw_capture_fits_off_grid_rl_and_predicts_an_independent_excitation() {
    use motor_ident::electrical::fit;
    use motor_ident::experiment::Protocol;

    let nominal = BenchProfile::default();
    let limits = Limits::default();
    let (calibration, validation, expected) = {
        let hidden = BenchProfile {
            resistance_ohm: nominal.resistance_ohm * 1.073,
            inductance_h: nominal.inductance_h * 0.944,
            ..nominal.clone()
        };
        let capture = |protocol: Protocol| {
            let mut source = SimSource::new(&hidden, limits).unwrap();
            protocol.capture(&mut source).unwrap()
        };
        (
            capture(Protocol::Calibration),
            capture(Protocol::Validation),
            (hidden.resistance_ohm, hidden.inductance_h),
        )
    };

    let resistance = [0.85, 1.15].map(|r| r * nominal.resistance_ohm);
    let inductance = [0.82, 1.12].map(|l| l * nominal.inductance_h);
    let best = fit(&calibration, &nominal, resistance, inductance, limits).unwrap();
    let error = |score: motor_ident::score::Score| score.mean_lsb_squared().unwrap();

    let fitted = BenchProfile {
        resistance_ohm: best.resistance_ohm,
        inductance_h: best.inductance_h,
        ..nominal.clone()
    };
    let independent = replay(&validation, &fitted, limits).unwrap();
    let prior = replay(&validation, &nominal, limits).unwrap();
    let r_error = (best.resistance_ohm / expected.0 - 1.0).abs();
    let l_error = (best.inductance_h / expected.1 - 1.0).abs();
    eprintln!(
        "R expected={:.6} fitted={:.6} rel_error={r_error:.5}; L expected={:.8} fitted={:.8} rel_error={l_error:.5}; validation MSE fitted={:.4} prior={:.4}; samples={:?}",
        expected.0,
        best.resistance_ohm,
        expected.1,
        best.inductance_h,
        error(independent),
        error(prior),
        independent.count
    );
    assert!(r_error <= 0.05 && l_error <= 0.05);
    assert_eq!(independent.count, prior.count);
    assert!(independent.count.into_iter().all(|count| count > 0));
    assert!(error(independent) < error(prior));
}

#[test]
fn ads_ticket_mismatch_preserves_comparator_and_held_sample_counts_once() {
    use hw_ads1115::Pga;
    use motor_ident::score::Comparator;
    use stepper_sim::bench::Quality;

    let mut source = SimSource::new(&BenchProfile::default(), Limits::default()).unwrap();
    let first = (0..100)
        .map(|_| source.advance(command()).unwrap())
        .find(|record| record.frame.phase[0].quality == Quality::Fresh)
        .unwrap();
    let held = source.advance(command()).unwrap();
    assert_eq!(
        held.frame.phase[0].observation,
        first.frame.phase[0].observation
    );

    let mut forged = first;
    forged.frame.phase[0]
        .observation
        .as_mut()
        .unwrap()
        .value
        .as_mut()
        .unwrap()
        .ticket
        .pga = Pga::Fsr2_048;
    let mut comparator = Comparator::default();
    assert_eq!(
        comparator.push(&first, &forged),
        Err("candidate converter configuration mismatch")
    );
    assert_eq!(comparator.finish().count, [0; 6]);
    comparator.push(&first, &first).unwrap();
    comparator.push(&held, &held).unwrap();
    assert_eq!(comparator.finish().count[4], 1);
}

#[test]
fn parent_acquisition_is_optional() {
    use neurabewi_lab::profile::build_profile;
    use stepper_sim::Load;
    use stepper_sim::bench::{Environment, Quality};

    let profile = BenchProfile::default();
    let mut enabled = build_profile(&profile).unwrap();
    let mut disabled = build_profile(&profile).unwrap().without_parent();
    let load = Load {
        parent_torque_nm: 0.0,
        gravity_nm: profile.gravity_nm,
    };
    for _ in 0..100 {
        enabled
            .run_cycle(command(), load, Environment::default())
            .unwrap();
        disabled
            .run_cycle(command(), load, Environment::default())
            .unwrap();
        assert_eq!(disabled.parent_frame().angle.quality, Quality::Missing);
        assert!(disabled.parent_frame().angle.observation.is_none());
    }
    assert!(enabled.parent_frame().angle.observation.is_some());
    assert_eq!(enabled.now(), disabled.now());
    assert!(disabled.child_frame().current[0].observation.is_some());
    assert!(disabled.phase_voltage_frame()[0].observation.is_some());
}
