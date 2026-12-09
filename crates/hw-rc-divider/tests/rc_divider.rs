//! Tests de `hw-rc-divider` (API publique uniquement).

use hw_rc_divider::*;

/// Données de test : 47 kΩ / 10 kΩ / 100 nF (montage décrit dans la
/// documentation du banc, utilisé pour vérifier ses chiffres).
const D: RcDivider = RcDivider {
    r_high_ohm: 47_000,
    r_low_ohm: 10_000,
    c_pf: 100_000,
};

#[test]
fn reconstruction_factor() {
    assert_eq!(D.input_uv(1_000_000), 5_700_000);
    assert_eq!(D.input_uv(-1_000_000), -5_700_000);
    assert_eq!(D.divided_uv(5_000_000), 877_193);
}

#[test]
fn absolute_range_at_hr8833_abs_max() {
    // 12,8 V → 2,25 V sur l'entrée.
    assert_eq!(D.divided_uv(12_800_000), 2_245_614);
}

#[test]
fn lsb_at_pga_1024() {
    // ±1,024 V / 32768 = 31,25 µV → 178,1 µV côté moteur.
    assert_eq!(D.input_uv(31), 177);
}

#[test]
fn sensor_divider_both_arms() {
    let low = SensorDivider {
        sensor_arm: Arm::Low,
        fixed_ohm: 10_000,
        supply_uv: 3_300_000,
        c_pf: 0,
    };
    assert_eq!(low.output_uv(10_000), 1_650_000);
    assert_eq!(low.sensor_ohm(1_650_000), Some(10_000));
    assert_eq!(low.sensor_ohm(low.output_uv(4_348)), Some(4_348));
    assert_eq!(low.sensor_ohm(0), None);
    assert_eq!(low.sensor_ohm(3_300_000), None);
    let high = SensorDivider {
        sensor_arm: Arm::High,
        ..low
    };
    assert_eq!(high.sensor_ohm(high.output_uv(4_348)), Some(4_348));
    assert_eq!(high.at(4_348).r_high_ohm, 4_348);
}

#[test]
fn sensor_divider_matches_rc_divider() {
    let s = SensorDivider {
        sensor_arm: Arm::Low,
        fixed_ohm: 47_000,
        supply_uv: 5_000_000,
        c_pf: 100_000,
    };
    assert_eq!(s.at(10_000), D);
    assert_eq!(s.output_uv(10_000), 877_193);
}

#[test]
fn filter() {
    assert_eq!(D.thevenin_ohm(), 8_246);
    assert_eq!(D.time_constant_ns(), 824_561);
    // ≈ 193 Hz
    assert_eq!(D.cutoff_mhz() / 1_000, 193);
}

/// Revue PR #8, P2 : 1 MΩ / 1 MΩ / 22 µF → τ = 11 s sans débordement.
#[test]
fn large_time_constant_does_not_overflow() {
    let d = RcDivider {
        r_high_ohm: 1_000_000,
        r_low_ohm: 1_000_000,
        c_pf: 22_000_000,
    };
    assert_eq!(d.time_constant_ns(), 11_000_000_000);
    // 1 / (2π × 11 s) ≈ 14,47 mHz
    assert_eq!(d.cutoff_mhz(), 14);
}

/// Valeurs extrêmes : aucune panique, résultats saturés.
#[test]
fn extremes_do_not_panic() {
    let max = RcDivider {
        r_high_ohm: u32::MAX,
        r_low_ohm: u32::MAX,
        c_pf: u32::MAX,
    };
    assert_eq!(max.input_uv(i32::MAX), i32::MAX);
    assert_eq!(max.input_uv(i32::MIN), i32::MIN);
    assert_eq!(max.divided_uv(i32::MAX), i32::MAX / 2 + 1);
    // (4,29 GΩ / 2) × 4,29 mF ≈ 9,2e15 ns : calcul exact, sans débordement.
    assert_eq!(max.time_constant_ns(), 9_223_372_032_559_809);
    let zero = RcDivider {
        r_high_ohm: 0,
        r_low_ohm: 0,
        c_pf: 0,
    };
    assert_eq!(zero.input_uv(5), i32::MAX);
    assert_eq!(zero.divided_uv(5), 0);
    assert_eq!(zero.thevenin_ohm(), 0);
    assert_eq!(zero.time_constant_ns(), 0);
    assert_eq!(zero.cutoff_mhz(), u64::MAX);
}
