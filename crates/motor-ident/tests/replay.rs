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
