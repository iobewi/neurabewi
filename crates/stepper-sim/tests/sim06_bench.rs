//! SIM-06: end-to-end plant, acquisition timeline and isolated observations.
use hw_ads1115::{Channel, Config, DataRate, Pga};
use hw_hr8833::{Decay, Direction, Drive, Duty, Excitation};
use hw_ina240::{CurrentSense, Gain};
use hw_ntc::{Arm, NtcTable, Point, SensorDivider};
use hw_rc_divider::RcDivider;
use stepper_sim::bench::{
    Bench, BenchConfig, BenchError, ChildCommand, Environment, Quality, Schedule,
};
use stepper_sim::bridge::{BrakeRail, BridgeModel, BusModel, Diodes, PoweredMotor, Source};
use stepper_sim::sensors::physical::{
    BusChannel, CurrentChannel, NtcModel, PhaseVoltage, RcNode, SarAdc, TemperatureChannel,
};
use stepper_sim::sensors::timing::{AdsTiming, PointTiming, TimingError};
use stepper_sim::{Load, Parameters};

const PERIOD: u64 = 50_000;
const DIVIDER: RcDivider = RcDivider {
    r_high_ohm: 47_000,
    r_low_ohm: 10_000,
    c_pf: 100_000,
};
const PHASE: PhaseVoltage = PhaseVoltage {
    divider: DIVIDER,
    pin_min_uv: -200_000,
    pin_max_uv: 3_300_000,
};
const ADC: SarAdc = SarAdc {
    bits: 12,
    full_scale_uv: 3_300_000,
};
const ADS: Config = Config {
    pga: Pga::Fsr1_024,
    rate: DataRate::Sps860,
};
const POINTS: [Point; 3] = [
    Point {
        ohm: 33_621,
        centi_c: 0,
    },
    Point {
        ohm: 10_000,
        centi_c: 2500,
    },
    Point {
        ohm: 3588,
        centi_c: 5000,
    },
];

fn plant(angle: f64) -> PoweredMotor {
    let mut p = Parameters::experimental();
    p.detent_torque_nm = 0.0;
    PoweredMotor::new(
        p,
        angle,
        BridgeModel {
            drive_resistance_ohm: 0.2,
            brake_resistance_ohm: 0.15,
            diodes: Diodes {
                forward_drop_v: 0.5,
            },
        },
        BusModel {
            capacitance_f: 0.002,
            initial_voltage_v: 4.1,
            source: Source::Thevenin {
                voltage_v: 4.1,
                resistance_ohm: 0.5,
                allow_reverse: true,
            },
        },
    )
    .unwrap()
}

fn ads() -> AdsTiming {
    AdsTiming::new(0, [RcNode::new(DIVIDER, 0.0).unwrap(); 4], [PHASE; 2])
}

fn schedule(offset_ns: u64, every_cycles: u32) -> Schedule {
    Schedule {
        offset_ns,
        every_cycles,
        timing: PointTiming {
            conversion_ns: 1_000,
            publication_ns: 2_000,
        },
        max_age_ns: PERIOD,
    }
}

fn config() -> BenchConfig<'static> {
    BenchConfig {
        period_ns: PERIOD,
        max_hold_ns: 5_000,
        current_guard_ns: 1_000,
        current: [CurrentChannel {
            sense: CurrentSense::new(Gain::A1, 25_000, 1_650_000),
            min_uv: 50_000,
            max_uv: 3_250_000,
            adc: ADC,
        }; 2],
        current_schedule: [schedule(5_000, 1), schedule(15_000, 1)],
        bus: BusChannel {
            divider: DIVIDER,
            adc: ADC,
        },
        bus_schedule: schedule(25_000, 2),
        temperature: TemperatureChannel {
            model: NtcModel {
                r25_ohm: 10_000,
                beta_k: 3950,
            },
            divider: SensorDivider {
                sensor_arm: Arm::Low,
                fixed_ohm: 10_000,
                supply_uv: 3_300_000,
                c_pf: 0,
            },
            adc: ADC,
            table: NtcTable::new(&POINTS).unwrap(),
        },
        temperature_schedule: schedule(35_000, 4),
        parent_schedule: schedule(45_000, 1),
        parent_max_delta: 32,
        ads: ADS,
        ads_read_ns: 37_000,
        ads_max_age_ns: 3_000_000,
        brake_rail: BrakeRail::Low,
    }
}

fn bench(angle: f64) -> Bench<'static> {
    Bench::new(plant(angle), ads(), config()).unwrap()
}

fn command() -> ChildCommand {
    ChildCommand {
        a: Excitation::Pwm {
            direction: Direction::Forward,
            decay: Decay::Slow,
            duty: Duty::FULL,
        },
        b: Excitation::Brake,
    }
}

fn environment() -> Environment {
    Environment {
        floating_common_v: [None; 2],
        surface_c: Some(25.0),
    }
}

fn run(bench: &mut Bench<'_>, count: u32) {
    for _ in 0..count {
        bench
            .run_cycle(command(), Load::default(), environment())
            .unwrap();
    }
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:e} vs {expected:e}"
    );
}

#[test]
fn terminal_pairs_preserve_conducting_path_voltage_and_open_is_explicit() {
    let mut motor = plant(0.0);
    let initial = motor.terminal_voltages([Drive::Coast, Drive::Brake], BrakeRail::Low, [None; 2]);
    assert!(initial[0].is_none());
    assert_eq!(
        initial[1].unwrap().map(f64::to_bits),
        [0.0_f64.to_bits(); 2]
    );
    let supplied = motor.terminal_voltages(
        [Drive::Coast, Drive::Brake],
        BrakeRail::High,
        [Some(1.0), None],
    );
    assert_eq!(
        supplied[0].unwrap().map(f64::to_bits),
        [1.0_f64.to_bits(); 2]
    );
    motor
        .step_static(Drive::Forward, Drive::Brake, Load::default(), 0.001)
        .unwrap();
    let state = motor.observe();
    let pins = motor.terminal_voltages([Drive::Forward, Drive::Brake], BrakeRail::Low, [None; 2]);
    let [a, b] = pins[0].unwrap();
    near(a - b, state.motor.voltage_a, 1e-12);
    let reversed =
        motor.terminal_voltages([Drive::Reverse, Drive::Brake], BrakeRail::Low, [None; 2]);
    let [a, b] = reversed[0].unwrap();
    near(
        a - b,
        -state.bus_voltage_v - 0.2 * state.motor.current_a,
        1e-12,
    );
    let coast = motor.terminal_voltages([Drive::Coast, Drive::Brake], BrakeRail::Low, [None; 2]);
    let [a, b] = coast[0].unwrap();
    near(a, -0.5, 1e-15);
    near(b, state.bus_voltage_v + 0.5, 1e-15);
}

#[test]
fn bench_matches_static_plant_and_publishes_separate_point_apertures() {
    let mut b = bench(0.0);
    let mut reference = plant(0.0);
    assert_eq!(b.child_frame().current[0].quality, Quality::Missing);
    run(&mut b, 24);
    for _ in 0..24 {
        reference
            .step_static(Drive::Forward, Drive::Brake, Load::default(), 50e-6)
            .unwrap();
    }
    let s = b.observe();
    let expected = reference.observe();
    near(s.motor.current_a, expected.motor.current_a, 1e-8);
    near(s.bus_voltage_v, expected.bus_voltage_v, 1e-8);
    near(s.motor.time_s, 0.0012, 1e-15);
    let child = b.child_frame();
    assert_eq!(child.now, 24 * PERIOD);
    let a = child.current[0].observation.unwrap();
    let c = child.current[1].observation.unwrap();
    assert_eq!(a.sequence, 24);
    assert_eq!(a.t_start, 23 * PERIOD + 5_000);
    assert_eq!(c.t_start - a.t_start, 10_000);
    assert_eq!(a.t_ready - a.t_start, 1_000);
    assert_eq!(a.t_available - a.t_ready, 2_000);
    assert_eq!(child.current[0].quality, Quality::Fresh);
    let diagnostic = b.diagnostic_frame();
    let reconstructed = diagnostic.current[0].observation.unwrap();
    assert_eq!(a.value.unwrap().raw, reconstructed.value.unwrap().adc.raw);
    assert_eq!(a.sequence, reconstructed.sequence);
    assert_eq!(a.t_available, reconstructed.t_available);
    assert!(reconstructed.value.unwrap().current.ua > 0);
    assert_eq!(diagnostic.voltage[0].quality, Quality::Fresh);
    assert_eq!(diagnostic.voltage[1].quality, Quality::Missing);
    assert!(
        diagnostic.voltage[0]
            .observation
            .unwrap()
            .value
            .unwrap()
            .phase_uv
            > 0
    );
    assert_eq!(b.parent_frame().angle.quality, Quality::Fresh);
}

#[test]
fn slow_points_keep_sequence_and_age_until_next_publication() {
    let mut b = bench(0.0);
    run(&mut b, 1);
    let first = b.child_frame().bus.observation.unwrap();
    assert_eq!(first.sequence, 1);
    assert_eq!(b.child_frame().bus.quality, Quality::Fresh);
    run(&mut b, 1);
    assert_eq!(b.child_frame().bus.observation, Some(first));
    assert_eq!(b.child_frame().bus.quality, Quality::Stale);
    run(&mut b, 1);
    assert_eq!(b.child_frame().bus.observation.unwrap().sequence, 2);
    assert_eq!(b.child_frame().bus.quality, Quality::Fresh);
    assert_eq!(b.child_frame().temperature.quality, Quality::Stale);
}

#[test]
fn ads_keeps_previous_sample_during_next_window_and_read_latency() {
    let mut cfg = config();
    cfg.ads_read_ns = 87_000;
    let mut b = Bench::new(plant(0.0), ads(), cfg).unwrap();
    // 1.163 ms conversion + 87 us read, exactly 25 cycles.
    run(&mut b, 24);
    assert_eq!(b.phase_voltage_frame()[0].quality, Quality::Missing);
    run(&mut b, 1);
    let first = b.phase_voltage_frame()[0].observation.unwrap();
    assert_eq!(first.t_ready, 1_163_000);
    assert_eq!(first.t_available, 1_250_000);
    assert_eq!(first.publication_latency(), 87_000);
    run(&mut b, 25);
    let second = b.phase_voltage_frame()[1].observation.unwrap();
    assert_eq!(second.t_start, first.t_available);
    assert_eq!(second.sequence, first.sequence + 1);
    run(&mut b, 24);
    assert_eq!(b.phase_voltage_frame()[0].observation, Some(first));
    run(&mut b, 1);
    assert_eq!(b.phase_voltage_frame()[0].observation.unwrap().sequence, 3);
}

#[test]
fn abandoned_conversion_has_physical_late_alert_without_relabeling() {
    let mut b = bench(0.0);
    run(&mut b, 1);
    let old = b.abandon_ads().unwrap();
    assert_eq!(b.phase_voltage_frame()[0].quality, Quality::Invalid);
    assert!(matches!(
        b.resync_ads(),
        Err(BenchError::Timing(TimingError::Early))
    ));
    run(&mut b, 22);
    assert_eq!(b.diagnostics().discarded_alerts, 0);
    run(&mut b, 1);
    assert_eq!(b.diagnostics().last_discarded, Some((old, 1_163_000)));
    assert_eq!(b.diagnostics().discarded_alerts, 1);
    b.resync_ads().unwrap();
    run(&mut b, 24);
    let next = b.phase_voltage_frame()[1].observation.unwrap();
    assert_eq!(next.sequence, old.seq + 1);
    assert_eq!(next.value.unwrap().ticket.channel, Channel::Diff23);
    assert_eq!(b.phase_voltage_frame()[0].quality, Quality::Invalid);
    assert_eq!(b.diagnostics().discarded_alerts, 1);
}

#[test]
fn unknown_surface_and_floating_pins_are_not_substituted() {
    let mut b = bench(0.0);
    let cmd = ChildCommand {
        a: Excitation::Coast,
        b: Excitation::Brake,
    };
    for _ in 0..48 {
        b.run_cycle(cmd, Load::default(), Environment::default())
            .unwrap();
    }
    let child = b.child_frame();
    assert_eq!(child.temperature.quality, Quality::Invalid);
    assert_eq!(
        child.temperature.observation.unwrap().value,
        Err(TimingError::Unavailable)
    );
    let voltage = b.phase_voltage_frame();
    assert_eq!(voltage[0].quality, Quality::Invalid);
    assert_eq!(
        voltage[0].observation.unwrap().value,
        Err(TimingError::Unavailable)
    );
    assert_eq!(voltage[1].quality, Quality::Fresh);
    assert_eq!(voltage[1].observation.unwrap().value.unwrap().raw, 0);
}

#[test]
fn unknown_rc_history_requires_explicit_reinitialization() {
    let mut a = ads();
    let first = a.start(Channel::Diff01, ADS).unwrap();
    a.advance_optional(1_163_000, [None, Some([0.0; 2])])
        .unwrap();
    assert_eq!(a.read(first).unwrap().value, Err(TimingError::Unavailable));
    let second = a.start(Channel::Diff01, ADS).unwrap();
    a.advance_to(2_326_000, [0.0; 4]).unwrap();
    assert_eq!(a.read(second).unwrap().value, Err(TimingError::Unavailable));
    a.reset_phase(Channel::Diff01, [RcNode::new(DIVIDER, 0.0).unwrap(); 2])
        .unwrap();
    let third = a.start(Channel::Diff01, ADS).unwrap();
    a.advance_to(3_489_000, [0.0; 4]).unwrap();
    assert_eq!(a.read(third).unwrap().value.unwrap().conversion.raw, 0);
}

#[test]
fn electrically_equivalent_rotor_positions_do_not_leak_into_child_frame() {
    let mut a = bench(0.0);
    let mut b = bench(std::f64::consts::TAU / 50.0);
    run(&mut a, 48);
    run(&mut b, 48);
    assert_eq!(a.child_frame(), b.child_frame());
    assert_ne!(
        a.parent_frame().angle.observation.unwrap().value,
        b.parent_frame().angle.observation.unwrap().value
    );
}

#[test]
fn failed_cycle_rolls_back_plant_clock_and_acquisition_state() {
    let mut b = bench(0.0);
    let mut reference = b.clone();
    let before = b.child_frame();
    let state = b.observe();
    let cmd = ChildCommand {
        a: Excitation::Coast,
        b: Excitation::Brake,
    };
    let bad = Environment {
        floating_common_v: [Some(f64::NAN), None],
        ..environment()
    };
    assert!(b.run_cycle(cmd, Load::default(), bad).is_err());
    assert_eq!(b.child_frame(), before);
    assert_eq!(
        b.observe().motor.time_s.to_bits(),
        state.motor.time_s.to_bits()
    );
    assert_eq!(
        b.observe().bus_voltage_v.to_bits(),
        state.bus_voltage_v.to_bits()
    );
    run(&mut b, 48);
    run(&mut reference, 48);
    assert_eq!(b.child_frame(), reference.child_frame());
    assert_eq!(b.parent_frame(), reference.parent_frame());
    assert_eq!(
        b.observe().motor.current_a.to_bits(),
        reference.observe().motor.current_a.to_bits()
    );
}

#[test]
fn shared_sar_rejects_overlapping_apertures_and_guard_fault_is_visible() {
    let mut cfg = config();
    cfg.current_schedule[1].offset_ns = 5_500;
    assert!(matches!(
        Bench::new(plant(0.0), ads(), cfg),
        Err(BenchError::Configuration)
    ));
    let mut cfg = config();
    cfg.current_schedule[0].offset_ns = 0;
    let mut b = Bench::new(plant(0.0), ads(), cfg).unwrap();
    run(&mut b, 1);
    assert_eq!(b.child_frame().current[0].quality, Quality::Invalid);
    assert_eq!(
        b.child_frame().current[0].observation.unwrap().value,
        Err(TimingError::Configuration)
    );
    assert_eq!(b.child_frame().current[1].quality, Quality::Fresh);
}

#[test]
fn discontinuous_fast_decay_ads_converges_without_smearing_extinction() {
    fn trace(hold: u64) -> Vec<i16> {
        let mut cfg = config();
        cfg.max_hold_ns = hold;
        let mut b = Bench::new(plant(0.0), ads(), cfg).unwrap();
        let cmd = ChildCommand {
            a: Excitation::Pwm {
                direction: Direction::Forward,
                decay: Decay::Fast,
                duty: Duty(13_107),
            },
            b: Excitation::Brake,
        };
        let env = Environment {
            floating_common_v: [Some(2.05), None],
            ..environment()
        };
        let mut codes = Vec::new();
        let mut seq = 0;
        for _ in 0..600 {
            b.run_cycle(cmd, Load::default(), env).unwrap();
            let reading = b.phase_voltage_frame()[0];
            if let Some(s) = reading.observation {
                if s.sequence != seq {
                    seq = s.sequence;
                    codes.push(s.value.unwrap().raw);
                }
            }
        }
        assert!(codes.len() >= 12);
        assert!(b.observe().energy.bus_returned_j > 0.0);
        assert_eq!(b.observe().motor.current_a.to_bits(), 0.0_f64.to_bits());
        codes
    }
    let coarse = trace(5_000);
    let fine = trace(312);
    assert_eq!(coarse.len(), fine.len());
    for (a, b) in coarse.into_iter().zip(fine) {
        assert!((i32::from(a) - i32::from(b)).abs() <= 5, "{a} vs {b}");
    }
}

#[test]
fn queued_filter_reset_does_not_require_idle_cycle_boundary() {
    let mut cfg = config();
    cfg.ads_read_ns = 40_000;
    let mut b = Bench::new(plant(0.0), ads(), cfg).unwrap();
    let cmd = ChildCommand {
        a: Excitation::Coast,
        b: Excitation::Brake,
    };
    for _ in 0..25 {
        b.run_cycle(cmd, Load::default(), Environment::default())
            .unwrap();
    }
    assert_eq!(b.phase_voltage_frame()[0].quality, Quality::Invalid);
    b.reset_voltage_filters(Channel::Diff01, [RcNode::new(DIVIDER, 0.0).unwrap(); 2])
        .unwrap();
    assert!(matches!(
        b.reset_voltage_filters(Channel::Diff01, [RcNode::new(DIVIDER, 0.0).unwrap(); 2]),
        Err(BenchError::Timing(TimingError::Busy))
    ));
    run(&mut b, 75);
    assert_eq!(b.phase_voltage_frame()[0].quality, Quality::Fresh);
}

#[test]
fn raw_sar_observations_keep_rail_and_calibration_validity() {
    let cmd = ChildCommand {
        a: Excitation::Brake,
        b: Excitation::Brake,
    };
    for bits in [1, 8, 12, 16] {
        let mut cfg = config();
        let adc = SarAdc { bits, ..ADC };
        cfg.current[0].adc = adc;
        cfg.current[0].min_uv = 2_000_000; // Amplifier clips without reaching an ADC rail.
        cfg.current[1].adc = adc;
        cfg.bus.adc = SarAdc {
            bits,
            full_scale_uv: 500_000,
        }; // VM clips at the SAR.
        cfg.temperature.adc = adc;
        let mut b = Bench::new(plant(0.0), ads(), cfg).unwrap();
        b.run_cycle(
            cmd,
            Load::default(),
            Environment {
                surface_c: Some(60.0), // Beyond the table, but with a measurable code.
                ..Environment::default()
            },
        )
        .unwrap();
        let frame = b.child_frame();
        assert_eq!(frame.adc_bits, bits);
        let max = u16::MAX >> (16 - bits);
        assert_eq!(frame.current[0].quality, Quality::Invalid);
        let ina = frame.current[0].observation.unwrap().value.unwrap();
        assert!(ina.saturated);
        assert_eq!(frame.bus.quality, Quality::Invalid);
        let bus = frame.bus.observation.unwrap().value.unwrap();
        assert!(bus.saturated);
        assert_eq!(bus.raw, max);
        assert_eq!(frame.temperature.quality, Quality::Invalid);
        let ntc = frame.temperature.observation.unwrap().value.unwrap();
        if bits > 1 {
            assert!(ina.raw < max);
            assert!(ntc.raw > 0 && !ntc.saturated);
            assert_eq!(frame.current[1].quality, Quality::Fresh);
            assert_eq!(
                frame.current[1].observation.unwrap().value.unwrap().raw,
                max / 2 + 1
            );
            assert_eq!(
                b.diagnostic_frame()
                    .temperature
                    .observation
                    .unwrap()
                    .value
                    .unwrap()
                    .temperature,
                Ok(hw_ntc::Temperature::AboveRange),
            );
        }
    }

    let mut cfg = config();
    cfg.temperature.adc.bits = 8;
    assert!(matches!(
        Bench::new(plant(0.0), ads(), cfg),
        Err(BenchError::Configuration)
    ));
}

#[test]
fn an_ads_failure_leaves_the_child_publications_identical() {
    let mut reference = bench(0.0);
    run(&mut reference, 1);
    let mut interrupted = reference.clone();
    interrupted.abandon_ads().unwrap();
    assert_eq!(
        interrupted.phase_voltage_frame()[0].quality,
        Quality::Invalid
    );
    assert_eq!(reference.phase_voltage_frame()[0].quality, Quality::Missing);
    for _ in 0..30 {
        run(&mut reference, 1);
        run(&mut interrupted, 1);
        assert_eq!(interrupted.child_frame(), reference.child_frame());
    }
    assert_eq!(reference.phase_voltage_frame()[0].quality, Quality::Fresh);
}
