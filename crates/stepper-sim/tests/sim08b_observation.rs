//! SIM-08B1 accepted segment instrumentation.
use hw_ads1115::{Config, DataRate, Pga};
use hw_hr8833::{Decay, Direction, Duty, Excitation};
use hw_ina240::{CurrentSense, Gain};
use hw_ntc::{Arm, NtcTable, Point, SensorDivider};
use hw_rc_divider::RcDivider;
use stepper_sim::Load;
use stepper_sim::autonomous::{CaseThermal, nominal_nema17};
use stepper_sim::bench::{Bench, BenchConfig, ChildCommand, Environment, Schedule};
use stepper_sim::bridge::{BrakeRail, BridgeModel, BusModel, Diodes, PoweredMotor, Source};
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

fn bench() -> Bench<'static> {
    Bench::new(
        plant(0.002, 1.0),
        ads().with_floating_dividers().unwrap(),
        config(),
    )
    .unwrap()
}

fn pwm(direction: Direction, decay: Decay, duty: u16) -> Excitation {
    Excitation::Pwm {
        direction,
        decay,
        duty: Duty(duty),
    }
}

#[test]
fn observed_cycles_preserve_plant_and_sensor_frames() {
    let mut plain = bench();
    let mut observed = plain.clone();
    for i in 0..600 {
        let command = match i / 100 {
            0 | 3 => ChildCommand {
                a: pwm(Direction::Forward, Decay::Fast, 32767),
                b: pwm(Direction::Reverse, Decay::Fast, 32767),
            },
            1 | 4 => ChildCommand {
                a: pwm(Direction::Reverse, Decay::Slow, 45000),
                b: Excitation::Brake,
            },
            _ => ChildCommand {
                a: Excitation::Coast,
                b: Excitation::Coast,
            },
        };
        let load = Load {
            parent_torque_nm: 0.001,
            gravity_nm: 0.001,
        };
        plain
            .run_cycle(command, load, Environment::default())
            .unwrap();
        let trace = observed
            .run_cycle_observed(command, load, Environment::default())
            .unwrap();
        assert_eq!(plain.child_frame(), observed.child_frame());
        assert_eq!(plain.parent_frame(), observed.parent_frame());
        let a = plain.observe();
        let b = observed.observe();
        let fields = |p: stepper_sim::bridge::PoweredState| {
            [
                p.motor.current_a,
                p.motor.current_b,
                p.motor.angle_rad,
                p.motor.velocity_rad_s,
                p.motor.temperature_c,
                p.case_temperature_c.unwrap(),
                p.bus_voltage_v,
                p.energy.source_work_j,
                p.energy.source_loss_j,
                p.energy.switch_loss_j,
                p.energy.diode_loss_j,
                p.energy.bus_drawn_j,
                p.energy.bus_returned_j,
            ]
            .map(f64::to_bits)
        };
        assert_eq!(fields(a), fields(b));
        assert_eq!(trace.first().unwrap().origin_ns, i * PERIOD);
        assert_eq!(trace.last().unwrap().interval_end_ns, (i + 1) * PERIOD);
        let duration: f64 = trace.iter().map(|s| s.duration_s).sum();
        assert!((duration - 50e-6).abs() < 1e-14);
        for s in &trace {
            assert!(s.duration_s > 0.0 && s.offset_s >= 0.0);
            assert!(
                s.current_a
                    .iter()
                    .flatten()
                    .chain(s.voltage_v.iter().flatten())
                    .chain(s.bus_v.iter())
                    .all(|v| v.is_finite())
            );
            assert!(
                s.ads_pins_v
                    .iter()
                    .flatten()
                    .all(|v| v.is_some_and(f64::is_finite))
            );
        }
        for pair in trace.windows(2) {
            if pair[0].origin_ns == pair[1].origin_ns {
                assert!((pair[0].offset_s + pair[0].duration_s - pair[1].offset_s).abs() < 1e-14);
            } else {
                assert_eq!(pair[0].interval_end_ns, pair[1].origin_ns);
                assert_eq!(pair[1].offset_s.to_bits(), 0.0_f64.to_bits());
            }
        }
    }
}

#[test]
fn fast_decay_exposes_current_hidden_by_cycle_end() {
    let mut b = Bench::new(
        plant(0.0, 1.0),
        ads().with_floating_dividers().unwrap(),
        config(),
    )
    .unwrap();
    let command = ChildCommand {
        a: pwm(Direction::Forward, Decay::Fast, 16384),
        b: Excitation::Brake,
    };
    let trace = b
        .run_cycle_observed(command, Load::default(), Environment::default())
        .unwrap();
    let peak = trace
        .iter()
        .flat_map(|s| s.current_a)
        .map(|p| p[0].abs())
        .fold(0.0_f64, f64::max);
    assert!(peak > 0.001);
    assert!(b.observe().motor.current_a.abs() < peak * 0.1);
    assert!(trace.iter().any(|s| s.voltage_v[0][0] > 1.0));
    assert!(trace.iter().any(|s| s.voltage_v[0][0] < -1.0));
}

#[test]
fn rejected_cycle_does_not_commit_trace_or_state() {
    let mut b = bench();
    let before = b.child_frame();
    let command = ChildCommand {
        a: Excitation::Coast,
        b: Excitation::Coast,
    };
    assert!(
        b.run_cycle_observed(
            command,
            Load {
                parent_torque_nm: f64::NAN,
                gravity_nm: 0.0
            },
            Environment::default()
        )
        .is_err()
    );
    assert_eq!(b.child_frame(), before);
    let trace = b
        .run_cycle_observed(command, Load::default(), Environment::default())
        .unwrap();
    assert_eq!(trace.first().unwrap().origin_ns, 0);
}

#[test]
fn unknown_analog_history_is_not_zero_filled() {
    let mut b = Bench::new(plant(0.0, 1.0), ads(), config()).unwrap();
    let command = ChildCommand {
        a: Excitation::Coast,
        b: Excitation::Brake,
    };
    let trace = b
        .run_cycle_observed(command, Load::default(), Environment::default())
        .unwrap();
    assert!(
        trace
            .iter()
            .any(|s| s.ads_pins_v[1][0].is_none() && s.ads_pins_v[1][1].is_none())
    );
    assert!(
        trace
            .iter()
            .all(|s| s.ads_pins_v[1][2].is_some() && s.ads_pins_v[1][3].is_some())
    );
}
