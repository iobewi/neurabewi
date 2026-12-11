//! SIM-05: temporal contracts, independent analytical windows and fault recovery.
use hw_ads1115::{Channel, Config, DataRate, Pga};
use hw_hr8833::{Decay, Direction, Drive, Duty, Excitation};
use hw_rc_divider::RcDivider;
use stepper_sim::sensors::physical::{PhaseVoltage, RcNode, SensorError};
use stepper_sim::sensors::timing::{AdsTiming, Clock, Latest, PointTiming, PwmCycle, TimingError};

const DIVIDER: RcDivider = RcDivider {
    r_high_ohm: 47_000,
    r_low_ohm: 10_000,
    c_pf: 100_000,
};
const PHASE: PhaseVoltage = PhaseVoltage {
    divider: DIVIDER,
    pin_min_uv: 0,
    pin_max_uv: 3_300_000,
};
const CONFIG: Config = Config {
    pga: Pga::Fsr1_024,
    rate: DataRate::Sps860,
};
const DURATION: u64 = 1_163_000;

fn ads() -> AdsTiming {
    AdsTiming::new(0, [RcNode::new(DIVIDER, 0.0).unwrap(); 4], [PHASE; 2])
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:e} vs {expected:e}"
    );
}

#[test]
fn monotonic_time_and_point_publication_are_distinct() {
    let mut clock = Clock::default();
    let timing = PointTiming {
        conversion_ns: 2_000,
        publication_ns: 3_000,
    };
    clock.advance_to(10_000).unwrap();
    let sample = timing.capture(1, clock.now(), Ok(123_i32)).unwrap();
    let mut latest = Latest::default();
    latest.publish(sample);
    assert!(latest.at(14_999).is_none());
    clock.advance_to(15_000).unwrap();
    let received = latest.at(clock.now()).unwrap();
    assert_eq!(received.value, Ok(123));
    assert_eq!(received.t_start, 10_000);
    assert_eq!(received.t_ready, 12_000);
    assert_eq!(received.publication_latency(), 3_000);
    assert_eq!(received.age(clock.now()), Some(3_000));
    clock.advance_to(20_000).unwrap();
    assert_eq!(latest.at(clock.now()), Some(received));
    assert_eq!(received.age(clock.now()), Some(8_000));
    assert_eq!(clock.advance_to(19_999), Err(TimingError::Time));
    assert_eq!(clock.now(), 20_000);
    assert_eq!(
        timing.capture(u32::MAX, u64::MAX, Ok(0_i32)),
        Err(TimingError::Time)
    );
}

#[test]
fn pwm_edges_and_guarded_current_apertures() {
    let a = Excitation::Pwm {
        direction: Direction::Forward,
        decay: Decay::Fast,
        duty: Duty(32768),
    };
    let b = Excitation::Pwm {
        direction: Direction::Reverse,
        decay: Decay::Slow,
        duty: Duty(16384),
    };
    let cycle = PwmCycle::new(100_000, 50_000, a, b).unwrap();
    assert_eq!(
        cycle.drives(100_000).unwrap(),
        [Drive::Forward, Drive::Brake]
    );
    assert_eq!(cycle.next_edge(100_000), Some(125_000));
    assert_eq!(cycle.drives(125_000).unwrap(), [Drive::Coast, Drive::Brake]);
    assert_eq!(cycle.next_edge(125_000), Some(137_500));
    assert_eq!(
        cycle.drives(137_500).unwrap(),
        [Drive::Coast, Drive::Reverse]
    );
    assert_eq!(cycle.next_edge(137_500), Some(150_000));
    assert_eq!(cycle.drives(150_000), Err(TimingError::Time));
    assert_eq!(cycle.aperture(10_000, 2_000), Ok(110_000));
    assert_eq!(cycle.aperture(12_000, 2_000), Ok(112_000));
    assert_eq!(
        cycle.aperture(24_999, 2_000),
        Err(TimingError::Configuration)
    );
    assert_eq!(cycle.aperture(0, 1), Err(TimingError::Configuration));
    assert!(PwmCycle::new(u64::MAX, 1, a, b).is_err());
}

#[test]
fn rc_mean_matches_analytical_integral_and_partition() {
    let tau = 47_000.0 * 10_000.0 / 57_000.0 * 100e-9;
    let target = 5.0 * 10.0 / 57.0;
    let mut whole = RcNode::new(DIVIDER, 0.0).unwrap();
    let mut split = whole;
    let mean = whole.advance_mean(5.0, tau).unwrap();
    near(mean, target * (-1.0_f64).exp(), 1e-14);
    let first = split.advance_mean(5.0, tau * 0.25).unwrap();
    let second = split.advance_mean(5.0, tau * 0.75).unwrap();
    near(mean, first * 0.25 + second * 0.75, 1e-14);
    near(whole.output_v(), split.output_v(), 1e-14);
    let mut short = RcNode::new(DIVIDER, 0.0).unwrap();
    let tiny = short.advance_mean(5.0, tau * 1e-10).unwrap();
    near(tiny, target * 5e-11, 1e-20);
}

#[test]
fn ads_window_is_integrated_not_endpoint_sampled() {
    let mut converter = ads();
    let ticket = converter.start(Channel::Diff01, CONFIG).unwrap();
    assert_eq!(converter.ready_at(), Some(DURATION));
    let edge = 400_000;
    assert_eq!(
        converter.advance_to(edge, [5.0, 0.0, 0.0, 0.0]).unwrap(),
        None
    );
    assert_eq!(converter.read(ticket), Err(TimingError::Early));
    assert_eq!(
        converter.start(Channel::Diff23, CONFIG),
        Err(TimingError::Busy)
    );
    let alert = converter.advance_to(DURATION + 50_000, [0.0; 4]).unwrap();
    assert_eq!(alert, Some((ticket, DURATION)));
    assert_eq!(
        converter.advance_to(DURATION + 100_000, [0.0; 4]).unwrap(),
        None
    );
    let sample = converter.read(ticket).unwrap();
    let tau: f64 = 47_000.0 * 10_000.0 / 57_000.0 * 100e-9;
    let t = 0.0004;
    let total = 0.001_163;
    let target = 5.0 * 10.0 / 57.0;
    let integral = target * (t - tau * (1.0 - (-t / tau).exp()) * (-(total - t) / tau).exp());
    let expected = integral / total * 1e6 / 31.25;
    let value = sample.value.unwrap();
    near(f64::from(value.conversion.raw), expected.round(), 0.0);
    assert_eq!(value.conversion.ticket, ticket);
    assert_eq!(sample.t_start, 0);
    assert_eq!(sample.t_ready, DURATION);
    assert_eq!(sample.t_available, DURATION + 100_000);
    assert_eq!(sample.publication_latency(), 100_000);
}

#[test]
fn multiplexed_channels_and_wrong_ticket_do_not_relabel_results() {
    let mut converter = ads();
    let a = converter.start(Channel::Diff01, CONFIG).unwrap();
    converter
        .advance_to(DURATION, [4.1, 0.0, 0.0, 4.1])
        .unwrap();
    let wrong = hw_ads1115::Ticket {
        channel: Channel::Diff23,
        ..a
    };
    assert_eq!(converter.read(wrong), Err(TimingError::Ticket));
    assert_eq!(
        converter.start(Channel::Diff23, CONFIG),
        Err(TimingError::Busy)
    );
    let first = converter.read(a).unwrap();
    assert!(first.value.unwrap().phase_uv > 0);
    let b = converter.start(Channel::Diff23, CONFIG).unwrap();
    assert_eq!(b.seq, a.seq + 1);
    converter
        .advance_to(2 * DURATION, [4.1, 0.0, 0.0, 4.1])
        .unwrap();
    let second = converter.read(b).unwrap();
    assert!(second.value.unwrap().phase_uv < 0);
    assert_eq!(second.t_start, DURATION);
    assert_eq!(second.t_ready, 2 * DURATION);
    assert_eq!(first.t_ready, DURATION);
}

#[test]
fn abandonment_requires_explicit_resync_and_new_sequence() {
    let mut converter = ads();
    let a = converter.start(Channel::Diff01, CONFIG).unwrap();
    converter.advance_to(100_000, [0.0; 4]).unwrap();
    assert_eq!(converter.abandon(), Ok(a));
    assert_eq!(converter.resync(), Err(TimingError::Early));
    assert_eq!(
        converter.start(Channel::Diff23, CONFIG),
        Err(TimingError::ResyncRequired)
    );
    assert_eq!(converter.advance_to(DURATION, [0.0; 4]).unwrap(), None);
    assert_eq!(
        converter.start(Channel::Diff23, CONFIG),
        Err(TimingError::ResyncRequired)
    );
    converter.resync().unwrap();
    let b = converter.start(Channel::Diff23, CONFIG).unwrap();
    assert_eq!(b.seq, a.seq + 1);
    converter.advance_to(2 * DURATION, [0.0; 4]).unwrap();
    assert_eq!(converter.read(a), Err(TimingError::Ticket));
    assert_eq!(converter.read(b).unwrap().value.unwrap().conversion.raw, 0);
}

#[test]
fn pin_fault_during_window_invalidates_even_if_average_is_in_range() {
    let mut converter = ads();
    let t = converter.start(Channel::Diff01, CONFIG).unwrap();
    converter
        .advance_to(100_000, [-5.0, 0.0, 0.0, 0.0])
        .unwrap();
    converter
        .advance_to(DURATION, [5.0, 0.0, 0.0, 0.0])
        .unwrap();
    let invalid = converter.read(t).unwrap();
    assert_eq!(
        invalid.value,
        Err(TimingError::Sensor(SensorError::InputRange))
    );
    let mut latest = Latest::default();
    latest.publish(invalid);
    assert_eq!(latest.at(DURATION), Some(invalid));
}

#[test]
fn invalid_interval_is_transactional_and_does_not_consume_alert() {
    let mut converter = ads();
    let t = converter.start(Channel::Diff01, CONFIG).unwrap();
    assert_eq!(
        converter.advance_to(DURATION, [5.0, 0.0, f64::NAN, 0.0]),
        Err(TimingError::Sensor(SensorError::Input))
    );
    assert_eq!(converter.now(), 0);
    assert_eq!(converter.ready_at(), Some(DURATION));
    assert_eq!(
        converter.advance_to(DURATION, [0.0; 4]).unwrap(),
        Some((t, DURATION))
    );
    assert_eq!(converter.read(t).unwrap().value.unwrap().conversion.raw, 0);
}
