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

// Version 2 explicitly includes the acquisition parameters.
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
    pub(crate) period_ns: u32,
    pub(crate) max_hold_ns: u32,
    pub(crate) current_guard_ns: u32,
    pub(crate) adc_bits: u8,
    pub(crate) adc_full_scale_uv: u32,
    pub(crate) ina_gain: u32,
    pub(crate) shunt_uohm: u32,
    pub(crate) ina_vref_uv: i32,
    pub(crate) ina_min_uv: i32,
    pub(crate) ina_max_uv: i32,
    pub(crate) phase_high_ohm: u32,
    pub(crate) phase_low_ohm: u32,
    pub(crate) phase_c_pf: u32,
    pub(crate) phase_min_uv: i32,
    pub(crate) phase_max_uv: i32,
    pub(crate) bus_high_ohm: u32,
    pub(crate) bus_low_ohm: u32,
    pub(crate) ads_pga_uv: u32,
    pub(crate) ads_sps: u32,
    pub(crate) ads_read_ns: u32,
    pub(crate) ads_max_age_ns: u32,
    pub(crate) ntc_r25_ohm: u32,
    pub(crate) ntc_beta_k: u32,
    pub(crate) ntc_fixed_ohm: u32,
    pub(crate) ntc_supply_uv: u32,
    pub(crate) ntc_high_arm: bool,
    pub(crate) parent_max_delta: u16,
    pub(crate) current_a_offset_ns: u32,
    pub(crate) current_a_every_cycles: u32,
    pub(crate) current_a_conversion_ns: u32,
    pub(crate) current_a_publication_ns: u32,
    pub(crate) current_a_max_age_ns: u32,
    pub(crate) current_b_offset_ns: u32,
    pub(crate) current_b_every_cycles: u32,
    pub(crate) current_b_conversion_ns: u32,
    pub(crate) current_b_publication_ns: u32,
    pub(crate) current_b_max_age_ns: u32,
    pub(crate) bus_offset_ns: u32,
    pub(crate) bus_every_cycles: u32,
    pub(crate) bus_conversion_ns: u32,
    pub(crate) bus_publication_ns: u32,
    pub(crate) bus_max_age_ns: u32,
    pub(crate) temperature_offset_ns: u32,
    pub(crate) temperature_every_cycles: u32,
    pub(crate) temperature_conversion_ns: u32,
    pub(crate) temperature_publication_ns: u32,
    pub(crate) temperature_max_age_ns: u32,
    pub(crate) parent_offset_ns: u32,
    pub(crate) parent_every_cycles: u32,
    pub(crate) parent_conversion_ns: u32,
    pub(crate) parent_publication_ns: u32,
    pub(crate) parent_max_age_ns: u32,
}
impl Default for BenchProfile {
    fn default() -> Self {
        let p = nominal_nema17();
        Self {
            schema_version: 2,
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
            period_ns: 50_000,
            max_hold_ns: 5_000,
            current_guard_ns: 1_000,
            adc_bits: 12,
            adc_full_scale_uv: 3_300_000,
            ina_gain: 20,
            shunt_uohm: 25_000,
            ina_vref_uv: 1_650_000,
            ina_min_uv: 50_000,
            ina_max_uv: 3_250_000,
            phase_high_ohm: 47_000,
            phase_low_ohm: 10_000,
            phase_c_pf: 100_000,
            phase_min_uv: -200_000,
            phase_max_uv: 3_300_000,
            bus_high_ohm: 47_000,
            bus_low_ohm: 10_000,
            ads_pga_uv: 1_024_000,
            ads_sps: 860,
            ads_read_ns: 37_000,
            ads_max_age_ns: 3_000_000,
            ntc_r25_ohm: 10_000,
            ntc_beta_k: 3_950,
            ntc_fixed_ohm: 10_000,
            ntc_supply_uv: 3_300_000,
            ntc_high_arm: false,
            parent_max_delta: 32,
            current_a_offset_ns: 5_000,
            current_a_every_cycles: 1,
            current_a_conversion_ns: 1_000,
            current_a_publication_ns: 2_000,
            current_a_max_age_ns: 50_000,
            current_b_offset_ns: 15_000,
            current_b_every_cycles: 1,
            current_b_conversion_ns: 1_000,
            current_b_publication_ns: 2_000,
            current_b_max_age_ns: 50_000,
            bus_offset_ns: 25_000,
            bus_every_cycles: 2,
            bus_conversion_ns: 1_000,
            bus_publication_ns: 2_000,
            bus_max_age_ns: 50_000,
            temperature_offset_ns: 35_000,
            temperature_every_cycles: 4,
            temperature_conversion_ns: 1_000,
            temperature_publication_ns: 2_000,
            temperature_max_age_ns: 50_000,
            parent_offset_ns: 45_000,
            parent_every_cycles: 1,
            parent_conversion_ns: 1_000,
            parent_publication_ns: 2_000,
            parent_max_age_ns: 50_000,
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

fn schedule(offset: u32, every: u32, conversion: u32, publication: u32, age: u32) -> Schedule {
    Schedule {
        offset_ns: u64::from(offset),
        every_cycles: every,
        timing: PointTiming {
            conversion_ns: u64::from(conversion),
            publication_ns: u64::from(publication),
        },
        max_age_ns: u64::from(age),
    }
}

fn validate_acquisition(c: &BenchProfile, rate: DataRate) -> Result<(), String> {
    let period = u64::from(c.period_ns);
    let hold = u64::from(c.max_hold_ns);
    // Keep at most one publication per channel per cycle, and bound
    // integration work to the existing numerical envelope.
    if period == 0
        || hold == 0
        || period >= u64::from(rate.nominal_conversion_us()) * 1_000
        || period.div_ceil(hold) > 1000
        || u64::from(c.current_guard_ns) > period
        || !(1..=16).contains(&c.adc_bits)
        || c.adc_full_scale_uv == 0
        || c.adc_full_scale_uv > i32::MAX.unsigned_abs()
        || c.shunt_uohm == 0
        || c.ina_gain.checked_mul(c.shunt_uohm).is_none()
        || c.ina_min_uv < 0
        || c.ina_max_uv <= c.ina_min_uv
        || c.ina_vref_uv < c.ina_min_uv
        || c.ina_vref_uv > c.ina_max_uv
        || c.phase_high_ohm == 0
        || c.phase_low_ohm == 0
        || c.phase_c_pf == 0
        || c.phase_min_uv >= c.phase_max_uv
        || c.bus_high_ohm == 0
        || c.bus_low_ohm == 0
        || c.ntc_r25_ohm == 0
        || c.ntc_beta_k == 0
        || c.ntc_fixed_ohm == 0
        || c.ntc_supply_uv == 0
        || c.parent_max_delta > 2047
    {
        return Err("Invalid acquisition configuration".into());
    }
    let high = f64::from(c.phase_high_ohm);
    let low = f64::from(c.phase_low_ohm);
    let cap = f64::from(c.phase_c_pf) * 1e-12;
    // Matched floating-divider RK4 rate bound (advance_floating).
    let rate_bound = (1.0 / high + 1.0 / low) / cap;
    if f64::from(c.max_hold_ns.min(c.period_ns)) * 1e-9 * rate_bound > 0.1 {
        return Err("Floating divider requires smaller max_hold_ns".into());
    }
    Ok(())
}

fn bench_config(c: &BenchProfile, gain: Gain, adc: SarAdc, ads: Config) -> BenchConfig<'static> {
    BenchConfig {
        period_ns: u64::from(c.period_ns),
        max_hold_ns: u64::from(c.max_hold_ns),
        current_guard_ns: u64::from(c.current_guard_ns),
        current: [CurrentChannel {
            sense: CurrentSense::new(gain, c.shunt_uohm, c.ina_vref_uv),
            min_uv: c.ina_min_uv,
            max_uv: c.ina_max_uv,
            adc,
        }; 2],
        current_schedule: [
            schedule(
                c.current_a_offset_ns,
                c.current_a_every_cycles,
                c.current_a_conversion_ns,
                c.current_a_publication_ns,
                c.current_a_max_age_ns,
            ),
            schedule(
                c.current_b_offset_ns,
                c.current_b_every_cycles,
                c.current_b_conversion_ns,
                c.current_b_publication_ns,
                c.current_b_max_age_ns,
            ),
        ],
        bus: BusChannel {
            divider: RcDivider {
                r_high_ohm: c.bus_high_ohm,
                r_low_ohm: c.bus_low_ohm,
                c_pf: 0,
            },
            adc,
        },
        bus_schedule: schedule(
            c.bus_offset_ns,
            c.bus_every_cycles,
            c.bus_conversion_ns,
            c.bus_publication_ns,
            c.bus_max_age_ns,
        ),
        temperature: TemperatureChannel {
            model: NtcModel {
                r25_ohm: c.ntc_r25_ohm,
                beta_k: c.ntc_beta_k,
            },
            divider: SensorDivider {
                sensor_arm: if c.ntc_high_arm { Arm::High } else { Arm::Low },
                fixed_ohm: c.ntc_fixed_ohm,
                supply_uv: c.ntc_supply_uv,
                c_pf: 0,
            },
            adc,
            table: NtcTable::new(&POINTS).expect("valid fixed calibration"),
        },
        temperature_schedule: schedule(
            c.temperature_offset_ns,
            c.temperature_every_cycles,
            c.temperature_conversion_ns,
            c.temperature_publication_ns,
            c.temperature_max_age_ns,
        ),
        parent_schedule: schedule(
            c.parent_offset_ns,
            c.parent_every_cycles,
            c.parent_conversion_ns,
            c.parent_publication_ns,
            c.parent_max_age_ns,
        ),
        parent_max_delta: c.parent_max_delta,
        ads,
        ads_read_ns: u64::from(c.ads_read_ns),
        ads_max_age_ns: u64::from(c.ads_max_age_ns),
        brake_rail: BrakeRail::Low,
    }
}

fn acquisition(c: &BenchProfile) -> Result<(AdsTiming, BenchConfig<'static>), String> {
    let gain = match c.ina_gain {
        20 => Gain::A1,
        50 => Gain::A2,
        100 => Gain::A3,
        200 => Gain::A4,
        _ => return Err("Invalid INA240 gain".into()),
    };
    let pga = match c.ads_pga_uv {
        6_144_000 => Pga::Fsr6_144,
        4_096_000 => Pga::Fsr4_096,
        2_048_000 => Pga::Fsr2_048,
        1_024_000 => Pga::Fsr1_024,
        512_000 => Pga::Fsr0_512,
        256_000 => Pga::Fsr0_256,
        _ => return Err("Invalid ADS1115 PGA".into()),
    };
    let rate = match c.ads_sps {
        8 => DataRate::Sps8,
        16 => DataRate::Sps16,
        32 => DataRate::Sps32,
        64 => DataRate::Sps64,
        128 => DataRate::Sps128,
        250 => DataRate::Sps250,
        475 => DataRate::Sps475,
        860 => DataRate::Sps860,
        _ => return Err("Invalid ADS1115 rate".into()),
    };
    validate_acquisition(c, rate)?;
    let divider = RcDivider {
        r_high_ohm: c.phase_high_ohm,
        r_low_ohm: c.phase_low_ohm,
        c_pf: c.phase_c_pf,
    };
    let phase = PhaseVoltage {
        divider,
        pin_min_uv: c.phase_min_uv,
        pin_max_uv: c.phase_max_uv,
    };
    let adc = SarAdc {
        bits: c.adc_bits,
        full_scale_uv: c.adc_full_scale_uv,
    };
    let node = RcNode::new(divider, 0.0).map_err(|e| format!("RC: {e:?}"))?;
    let ads = AdsTiming::new(0, [node; 4], [phase; 2])
        .with_floating_dividers()
        .map_err(|e| format!("ADS: {e:?}"))?
        .with_pin_monitor(PinLimits {
            min_v: -0.3,
            max_v: 3.6,
        })
        .map_err(|e| format!("ADS monitor: {e:?}"))?;
    let config = bench_config(c, gain, adc, Config { pga, rate });
    Ok((ads, config))
}

#[cfg(test)]
pub(crate) fn build() -> Bench<'static> {
    build_profile(&BenchProfile::default()).expect("valid nominal profile")
}

pub(crate) fn build_profile(c: &BenchProfile) -> Result<Bench<'static>, String> {
    if c.schema_version != 2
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
    let (ads, config) = acquisition(c)?;
    Bench::new(plant(c)?, ads, config).map_err(|e| format!("Bench: {e:?}"))
}
