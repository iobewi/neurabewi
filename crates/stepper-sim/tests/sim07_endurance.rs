//! SIM-07C software endurance, repeatability and observer-only monitoring.
use hw_ads1115::{Channel, Config, DataRate, Pga};
use hw_hr8833::{Decay, Direction, Duty, Excitation};
use hw_ina240::{CurrentSense, Gain};
use hw_ntc::{Arm, NtcTable, Point, SensorDivider};
use hw_rc_divider::RcDivider;
use stepper_sim::Load;
use stepper_sim::autonomous::{CaseThermal, nominal_nema17};
use stepper_sim::bench::{Bench, BenchConfig, ChildCommand, Environment, Schedule};
use stepper_sim::bridge::{BrakeRail, BridgeModel, BusModel, Diodes, PoweredMotor, Source};
use stepper_sim::monitoring::PinLimits;
use stepper_sim::sensors::physical::{
    BusChannel, CurrentChannel, NtcModel, PhaseVoltage, RcNode, SarAdc, TemperatureChannel,
};
use stepper_sim::sensors::timing::{AdsTiming, PointTiming};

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

fn plant(angle: f64, scale: f64) -> PoweredMotor {
    let mut p = nominal_nema17();
    p.resistance_ohm *= scale;
    p.inductance_h /= scale;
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
    .with_case_thermal(CaseThermal {
        capacity_j_k: 10.0,
        resistance_k_w: 4.0,
    })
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

const LIMITS: PinLimits = PinLimits {
    min_v: -0.3,
    max_v: 3.6,
};

#[test]
fn unselected_and_idle_pins_are_monitored_without_changing_conversion() {
    let d = RcDivider { c_pf: 0, ..DIVIDER };
    let nodes = [RcNode::new(d, 0.0).unwrap(); 4];
    let mut plain = AdsTiming::new(0, nodes, [PHASE; 2]);
    let mut observed = plain.clone().with_pin_monitor(LIMITS).unwrap();
    let a = plain.start(Channel::Diff01, ADS).unwrap();
    let b = observed.start(Channel::Diff01, ADS).unwrap();
    let ready = plain.ready_at().unwrap();
    let terminals = [0.0, 0.0, -3.0, 0.0];
    assert_eq!(
        plain.advance_to(ready, terminals),
        observed.advance_to(ready, terminals)
    );
    assert_eq!(plain.read(a), observed.read(b));
    let stats = observed.pin_stats().unwrap();
    assert_eq!(stats[2].excursions, 1);
    assert!(stats[2].min_v.unwrap() < -0.3);
    assert!(stats[2].flagged_segment_s > 0.0);
    observed.advance_to(ready + 1000, terminals).unwrap();
    assert_eq!(observed.pin_stats().unwrap()[2].excursions, 1);
    assert!(observed.pin_stats().unwrap()[2].flagged_segment_s > stats[2].flagged_segment_s);
}

#[test]
fn unknown_history_and_failed_advance_are_distinct() {
    let mut converter = ads().with_pin_monitor(LIMITS).unwrap();
    converter
        .advance_optional(5000, [None, Some([0.0; 2])])
        .unwrap();
    let before = converter.pin_stats().unwrap();
    assert!(before[0].min_v.is_none());
    assert!(before[0].unknown_s > 0.0);
    assert_eq!(before[0].excursions, 0);
    assert!(
        converter
            .advance_to(10000, [0.0, 0.0, f64::NAN, 0.0])
            .is_err()
    );
    assert_eq!(converter.pin_stats().unwrap(), before);
    assert_eq!(converter.now(), 5000);
    converter
        .reset_phase(Channel::Diff01, [RcNode::new(DIVIDER, 0.0).unwrap(); 2])
        .unwrap();
    converter.advance_to(10000, [0.0; 4]).unwrap();
    assert!(converter.pin_stats().unwrap()[0].min_v.is_some());
}

#[test]
fn invalid_monitor_configuration_is_rejected() {
    assert!(
        ads()
            .with_pin_monitor(PinLimits {
                min_v: f64::NAN,
                ..LIMITS
            })
            .is_err()
    );
    assert!(
        ads()
            .with_pin_monitor(PinLimits {
                min_v: 4.0,
                ..LIMITS
            })
            .is_err()
    );
}

// Fixed integer generator, independent of platform RNG and wall clock.
fn next(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
    *seed
}

fn excitation(bits: u64) -> Excitation {
    match bits % 6 {
        0 => Excitation::Coast,
        1 => Excitation::Brake,
        _ => Excitation::Pwm {
            direction: if bits & 8 == 0 {
                Direction::Forward
            } else {
                Direction::Reverse
            },
            decay: if bits & 16 == 0 {
                Decay::Slow
            } else {
                Decay::Fast
            },
            duty: Duty(u16::try_from((bits >> 32) & 32767).unwrap()),
        },
    }
}

fn campaign(cycles: u32, scale: f64, seed: u64) {
    let motor = plant(0.002, scale);
    let converter = ads().with_floating_dividers().unwrap();
    let mut plain = Bench::new(motor.clone(), converter.clone(), config()).unwrap();
    let mut observed =
        Bench::new(motor, converter.with_pin_monitor(LIMITS).unwrap(), config()).unwrap();
    let mut rng = seed;
    let mut command = ChildCommand {
        a: Excitation::Coast,
        b: Excitation::Coast,
    };
    let mut load = Load::default();
    for cycle in 0..cycles {
        if cycle % 20 == 0 {
            command = ChildCommand {
                a: excitation(next(&mut rng)),
                b: excitation(next(&mut rng)),
            };
            let torque = i32::try_from((next(&mut rng) >> 32) % 2001).unwrap() - 1000;
            load = Load {
                parent_torque_nm: f64::from(torque) * 1e-6,
                gravity_nm: 0.001,
            };
        }
        plain
            .run_cycle(command, load, Environment::default())
            .unwrap();
        observed
            .run_cycle(command, load, Environment::default())
            .unwrap();
        assert_eq!(plain.child_frame(), observed.child_frame());
        assert_eq!(plain.parent_frame(), observed.parent_frame());
        let a = plain.observe();
        let b = observed.observe();
        assert_eq!(
            [
                a.motor.angle_rad,
                a.motor.velocity_rad_s,
                a.motor.current_a,
                a.motor.current_b,
                a.motor.temperature_c,
                a.case_temperature_c.unwrap(),
                a.bus_voltage_v,
                a.energy.source_work_j,
                a.energy.bus_returned_j
            ]
            .map(f64::to_bits),
            [
                b.motor.angle_rad,
                b.motor.velocity_rad_s,
                b.motor.current_a,
                b.motor.current_b,
                b.motor.temperature_c,
                b.case_temperature_c.unwrap(),
                b.bus_voltage_v,
                b.energy.source_work_j,
                b.energy.bus_returned_j
            ]
            .map(f64::to_bits)
        );
        assert_eq!(observed.child_frame().now, u64::from(cycle + 1) * PERIOD);
    }
    assert!(
        observed
            .pin_stats()
            .unwrap()
            .iter()
            .all(|p| p.min_v.is_some() && p.max_v.is_some())
    );
}

#[test]
fn bounded_variation_and_monitor_noninterference() {
    for (scale, seed) in [(0.8, 1), (1.0, 2), (1.2, 3)] {
        campaign(2000, scale, seed);
    }
}

/// Long software stress run, opt-in and intended for Release.
#[test]
#[ignore = "long virtual endurance qualification"]
fn endurance_60_virtual_seconds() {
    campaign(1_200_000, 1.0, 7);
}

#[test]
fn parent_tracks_both_encoder_wraps_after_large_turn_offsets() {
    use std::f64::consts::TAU;

    for sign in [-1.0, 1.0] {
        let converter = ads().with_floating_dividers().unwrap();
        let mut origin = Bench::new(plant(0.0, 1.0), converter.clone(), config()).unwrap();
        let mut distant = Bench::new(
            plant(sign * TAU * 2.0_f64.powi(45), 1.0),
            converter,
            config(),
        )
        .unwrap();
        let command = ChildCommand {
            a: Excitation::Coast,
            b: Excitation::Coast,
        };
        let mut previous = None;
        let mut initial_position = None;
        let mut forward_wraps = 0;
        let mut backward_wraps = 0;
        let mut displacement = 0;
        for cycle in 0..14_000 {
            let torque = if cycle < 7000 {
                sign * 0.049
            } else {
                -sign * 0.049
            };
            let load = Load {
                parent_torque_nm: torque,
                gravity_nm: 0.0,
            };
            origin
                .run_cycle(command, load, Environment::default())
                .unwrap();
            distant
                .run_cycle(command, load, Environment::default())
                .unwrap();
            assert_eq!(origin.child_frame(), distant.child_frame());
            let frame = distant.parent_frame();
            assert_eq!(origin.parent_frame(), frame);
            let sample = frame.angle.observation.unwrap().value.unwrap();
            let position = sample.position.unwrap();
            let raw = position.rem_euclid(4096);
            if let Some(previous) = previous {
                forward_wraps += u32::from(previous >= 4090 && raw < 6);
                backward_wraps += u32::from(previous < 6 && raw >= 4090);
            }
            previous = Some(raw);
            assert!(sample.plausible && sample.delta.unsigned_abs() <= 32);
            displacement += i64::from(sample.delta);
            assert_eq!(
                position,
                *initial_position.get_or_insert(position) + displacement
            );
            if cycle == 6999 {
                assert!(displacement.abs() > 4096);
            }
        }
        assert!(forward_wraps >= 2 && backward_wraps >= 2);
    }
}
