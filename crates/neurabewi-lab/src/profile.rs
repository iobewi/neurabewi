use hw_ads1115::{Config, DataRate, Pga};
use hw_ina240::{CurrentSense, Gain};
use hw_ntc::{Arm, NtcTable, Point, SensorDivider};
use hw_rc_divider::RcDivider;
use serde::{Deserialize, Serialize};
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

// C1 retains the qualified acquisition and numerical timebase.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BenchProfile {
    pub(crate) schema_version: u32,
    pub(crate) resistance_ohm: f64,
    pub(crate) inductance_h: f64,
    pub(crate) torque_constant: f64,
    pub(crate) electrical_cycles_per_rev: u32,
    pub(crate) detent_torque_nm: f64,
    pub(crate) inertia_kg_m2: f64,
    pub(crate) viscous_nm_s: f64,
    pub(crate) gravity_nm: f64,
    pub(crate) initial_angle_rad: f64,
    pub(crate) ambient_c: f64,
    pub(crate) thermal_capacity_j_k: f64,
    pub(crate) thermal_resistance_k_w: f64,
    pub(crate) copper_temp_coefficient: f64,
    pub(crate) case_capacity_j_k: f64,
    pub(crate) case_resistance_k_w: f64,
    pub(crate) source_voltage_v: f64,
    pub(crate) initial_bus_voltage_v: f64,
    pub(crate) source_resistance_ohm: f64,
    pub(crate) bus_capacitance_f: f64,
    pub(crate) source_isolated: bool,
    pub(crate) allow_reverse: bool,
    pub(crate) drive_resistance_ohm: f64,
    pub(crate) brake_resistance_ohm: f64,
    pub(crate) diode_drop_v: f64,
}
impl Default for BenchProfile {
    fn default() -> Self {
        let p = nominal_nema17();
        Self {
            schema_version: 1,
            resistance_ohm: p.resistance_ohm,
            inductance_h: p.inductance_h,
            torque_constant: p.torque_constant,
            electrical_cycles_per_rev: p.electrical_cycles_per_rev,
            detent_torque_nm: p.detent_torque_nm,
            inertia_kg_m2: p.inertia_kg_m2,
            viscous_nm_s: p.viscous_nm_s,
            gravity_nm: 0.001,
            initial_angle_rad: 0.0,
            ambient_c: p.ambient_c,
            thermal_capacity_j_k: p.thermal_capacity_j_k,
            thermal_resistance_k_w: p.thermal_resistance_k_w,
            copper_temp_coefficient: p.copper_temp_coefficient,
            case_capacity_j_k: 10.0,
            case_resistance_k_w: 4.0,
            source_voltage_v: 4.1,
            initial_bus_voltage_v: 4.1,
            source_resistance_ohm: 0.5,
            bus_capacitance_f: 0.002,
            source_isolated: false,
            allow_reverse: true,
            drive_resistance_ohm: 0.2,
            brake_resistance_ohm: 0.15,
            diode_drop_v: 0.5,
        }
    }
}

fn plant(c: &BenchProfile) -> Result<PoweredMotor, String> {
    let p = stepper_sim::Parameters {
        resistance_ohm: c.resistance_ohm,
        inductance_h: c.inductance_h,
        torque_constant: c.torque_constant,
        electrical_cycles_per_rev: c.electrical_cycles_per_rev,
        detent_torque_nm: c.detent_torque_nm,
        inertia_kg_m2: c.inertia_kg_m2,
        viscous_nm_s: c.viscous_nm_s,
        ambient_c: c.ambient_c,
        thermal_capacity_j_k: c.thermal_capacity_j_k,
        thermal_resistance_k_w: c.thermal_resistance_k_w,
        copper_temp_coefficient: c.copper_temp_coefficient,
        supply_v: c.source_voltage_v,
        ..nominal_nema17()
    };
    PoweredMotor::new(
        p,
        c.initial_angle_rad,
        BridgeModel {
            drive_resistance_ohm: c.drive_resistance_ohm,
            brake_resistance_ohm: c.brake_resistance_ohm,
            diodes: Diodes {
                forward_drop_v: c.diode_drop_v,
            },
        },
        BusModel {
            capacitance_f: c.bus_capacitance_f,
            initial_voltage_v: c.initial_bus_voltage_v,
            source: if c.source_isolated {
                Source::Isolated
            } else {
                Source::Thevenin {
                    voltage_v: c.source_voltage_v,
                    resistance_ohm: c.source_resistance_ohm,
                    allow_reverse: c.allow_reverse,
                }
            },
        },
    )
    .map_err(|e| format!("Plant: {e:?}"))?
    .with_case_thermal(CaseThermal {
        capacity_j_k: c.case_capacity_j_k,
        resistance_k_w: c.case_resistance_k_w,
    })
    .map_err(|e| format!("Thermal: {e:?}"))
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

#[cfg(test)]
pub(crate) fn build() -> Bench<'static> {
    build_profile(&BenchProfile::default()).expect("valid nominal profile")
}

pub(crate) fn build_profile(c: &BenchProfile) -> Result<Bench<'static>, String> {
    if c.schema_version != 1
        || !c.gravity_nm.is_finite()
        || c.gravity_nm < 0.0
        || !c.source_resistance_ohm.is_finite()
        || c.source_resistance_ohm <= 0.0
        || c.ambient_c <= -273.15
    {
        return Err(
            "Invalid profile version, gravity, source resistance or ambient temperature".into(),
        );
    }
    Bench::new(
        plant(c)?,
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
    .map_err(|e| format!("Bench: {e:?}"))
}
