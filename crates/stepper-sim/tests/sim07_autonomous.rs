//! SIM-07B autonomous high-impedance sensing and coupled thermal model.
use hw_ads1115::{Config, DataRate, Pga};
use hw_hr8833::{Decay, Direction, Drive, Duty, Excitation};
use hw_ina240::{CurrentSense, Gain};
use hw_ntc::{Arm, NtcTable, Point, SensorDivider};
use hw_rc_divider::RcDivider;
use stepper_sim::autonomous::{CaseThermal, nominal_nema17};
use stepper_sim::bench::{Bench, BenchConfig, ChildCommand, Environment, Quality, Schedule};
use stepper_sim::bridge::{BrakeRail, BridgeModel, BusModel, Diodes, PoweredMotor, Source};
use stepper_sim::sensors::physical::{
    BusChannel, CurrentChannel, NtcModel, PhaseVoltage, RcNode, SarAdc, TemperatureChannel,
};
use stepper_sim::sensors::physical::{advance_floating, floating_terminals};
use stepper_sim::sensors::timing::{AdsTiming, PointTiming};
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

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:e} vs {expected:e}"
    );
}

#[test]
fn nominal_profile_preserves_legacy_fixture() {
    let p = nominal_nema17();
    near(p.resistance_ohm, 2.7, 0.0);
    near(p.inductance_h, 0.0047, 0.0);
    near(p.detent_torque_nm, 0.020, 0.0);
    near(Parameters::experimental().inductance_h, 0.003, 0.0);
}

#[test]
fn floating_terminals_satisfy_kcl_with_unequal_resistors() {
    let d = RcDivider {
        r_high_ohm: 51_000,
        ..DIVIDER
    };
    let nodes = [
        RcNode::new(DIVIDER, 0.3).unwrap(),
        RcNode::new(d, 0.7).unwrap(),
    ];
    for emf in [-2.0, 0.0, 2.0] {
        let v = floating_terminals(nodes, emf).unwrap();
        near(v[0] - v[1], emf, 1e-14);
        near(
            (v[0] - 0.3) / 47_000.0 + (v[1] - 0.7) / 51_000.0,
            0.0,
            1e-19,
        );
    }
}

#[test]
fn matched_floating_rc_matches_independent_common_and_differential_modes() {
    let mut nodes = [
        RcNode::new(DIVIDER, 0.5).unwrap(),
        RcNode::new(DIVIDER, 0.3).unwrap(),
    ];
    let h = 5e-6;
    let tau_cm = 10_000.0 * 100e-9;
    let tau_diff = 47_000.0 * 10_000.0 / 57_000.0 * 100e-9;
    let steady = 2.0 * 10.0 / 57.0;
    let mut integral = [0.0; 2];
    for _ in 0..200 {
        let mean = advance_floating(&mut nodes, 2.0, h).unwrap();
        for i in 0..2 {
            integral[i] += mean[i] / 200.0;
        }
    }
    let duration = h * 200.0;
    let cm = 0.4 * (-duration / tau_cm).exp();
    let diff = steady + (0.2 - steady) * (-duration / tau_diff).exp();
    near(nodes[0].output_v(), cm + diff * 0.5, 1e-10);
    near(nodes[1].output_v(), cm - diff * 0.5, 1e-10);
    let cm_mean = 0.4 * tau_cm / duration * (1.0 - (-duration / tau_cm).exp());
    let diff_mean =
        steady + (0.2 - steady) * tau_diff / duration * (1.0 - (-duration / tau_diff).exp());
    near(integral[0], cm_mean + diff_mean * 0.5, 1e-10);
    near(integral[1], cm_mean - diff_mean * 0.5, 1e-10);
}

#[test]
fn floating_filter_rejects_invalid_step_transactionally() {
    let mut nodes = [RcNode::new(DIVIDER, 0.2).unwrap(); 2];
    let before = nodes.map(|n| n.output_v().to_bits());
    assert!(advance_floating(&mut nodes, 0.0, 1.0).is_err());
    assert!(advance_floating(&mut nodes, f64::NAN, 1e-6).is_err());
    assert_eq!(nodes.map(|n| n.output_v().to_bits()), before);
}

#[test]
fn thermal_case_heats_and_cools_without_external_temperature() {
    let mut motor = plant(0.0)
        .with_case_thermal(CaseThermal {
            capacity_j_k: 0.1,
            resistance_k_w: 2.0,
        })
        .unwrap();
    // Fixed electrical equilibrium of the selected phase at angle zero.
    for _ in 0..100 {
        motor
            .step_static(Drive::Forward, Drive::Brake, Load::default(), 0.01)
            .unwrap();
    }
    let hot = motor.observe();
    let case = hot.case_temperature_c.unwrap();
    assert!(hot.motor.temperature_c > case && case > 25.0);
    for _ in 0..100 {
        motor
            .step_static(Drive::Coast, Drive::Coast, Load::default(), 0.01)
            .unwrap();
    }
    let cool = motor.observe();
    assert!(cool.motor.temperature_c < hot.motor.temperature_c);
    assert!(cool.case_temperature_c.unwrap() > 25.0);
    assert!(cool.motor.temperature_c > cool.case_temperature_c.unwrap());
}

#[test]
fn invalid_thermal_configuration_is_rejected() {
    for capacity in [0.0, -1.0, f64::NAN, 1e-20] {
        assert!(
            plant(0.0)
                .with_case_thermal(CaseThermal {
                    capacity_j_k: capacity,
                    resistance_k_w: 2.0,
                })
                .is_err()
        );
    }
}

#[test]
fn autonomous_bench_produces_all_channels_without_external_measurements() {
    let motor = plant(0.0)
        .with_case_thermal(CaseThermal {
            capacity_j_k: 10.0,
            resistance_k_w: 4.0,
        })
        .unwrap();
    let mut b = Bench::new(motor, ads().with_floating_dividers().unwrap(), config()).unwrap();
    let mut copy = b.clone();
    let coast = ChildCommand {
        a: Excitation::Coast,
        b: Excitation::Coast,
    };
    for i in 0..120 {
        let cmd = if i < 48 { command() } else { coast };
        for bench in [&mut b, &mut copy] {
            bench
                .run_cycle(cmd, Load::default(), Environment::default())
                .unwrap();
        }
        assert_eq!(b.child_frame(), copy.child_frame());
        assert_eq!(b.parent_frame(), copy.parent_frame());
    }
    let child = b.child_frame();
    assert!(
        b.phase_voltage_frame()
            .iter()
            .all(|v| v.quality == Quality::Fresh)
    );
    assert!(child.temperature.observation.unwrap().value.is_ok());
    assert!(child.current.iter().all(|v| v.quality == Quality::Fresh));
    assert!(child.bus.observation.unwrap().value.is_ok());
    assert_eq!(b.parent_frame().angle.quality, Quality::Fresh);
}
