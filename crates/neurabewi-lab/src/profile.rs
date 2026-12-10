use hw_ads1115::{Config, DataRate, Pga};
use hw_ina240::{CurrentSense, Gain};
use hw_ntc::{Arm, NtcTable, Point, SensorDivider};
use hw_rc_divider::RcDivider;
use stepper_sim::autonomous::{CaseThermal, nominal_nema17};
use stepper_sim::bench::{Bench, BenchConfig, Schedule};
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

fn plant() -> PoweredMotor {
    let p = nominal_nema17();
    PoweredMotor::new(
        p,
        0.0,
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

pub(crate) fn build() -> Bench<'static> {
    Bench::new(
        plant(),
        ads()
            .with_floating_dividers()
            .unwrap()
            .with_pin_monitor(PinLimits {
                min_v: -0.3,
                max_v: 3.6,
            })
            .unwrap(),
        config(),
    )
    .unwrap()
}
