//! Tests de `hw-ina240` (API publique uniquement).

use hw_ina240::*;

/// Données de test : A1, 25 mΩ, Vref 1,65 V (montage décrit dans la
/// documentation du banc, utilisé pour vérifier ses tableaux).
const S: CurrentSense = CurrentSense::new(Gain::A1, 25_000, 1_650_000);

#[test]
fn sensitivity_poc() {
    assert_eq!(S.sensitivity_uv_per_ma(), 500);
}

#[test]
fn ideal_output_table() {
    // Tableau « Sortie idéale » de 01-ina240a1.md.
    assert_eq!(S.output_uv(-1_500_000), 900_000);
    assert_eq!(S.output_uv(0), 1_650_000);
    assert_eq!(S.output_uv(1_500_000), 2_400_000);
    assert_eq!(S.output_uv(150_000), 1_725_000);
}

#[test]
fn reconstruction_roundtrip() {
    for ua in [
        -3_000_000, -1_500_000, -1, 0, 1, 10_000, 1_500_000, 3_000_000,
    ] {
        let back = S.current_ua(S.output_uv(ua));
        assert!((back - ua).abs() <= 2, "{ua} -> {back}");
    }
}

#[test]
fn adc_step_is_1610_ua() {
    // Pas ADC 12 bits idéal sur 3,3 V : 805,66 µV → 1,61 mA.
    let step_uv = 3_300_000 / 4_096;
    assert_eq!(S.current_ua(S.vref_uv() + step_uv), 1_610);
}

#[test]
fn full_scale_with_50mv_margin() {
    assert_eq!(S.full_scale_ua(50_000, 3_250_000), (-3_200_000, 3_200_000));
}

#[test]
fn saturation_flag() {
    let c = S.measure(3_300_000, 50_000, 3_250_000);
    assert!(c.saturated);
    assert_eq!(c.ua, 3_200_000);
    assert!(!S.measure(2_400_000, 50_000, 3_250_000).saturated);
}

#[test]
fn measured_vref() {
    let s = S.with_vref_uv(1_640_000);
    assert_eq!(s.current_ua(1_640_000), 0);
}

#[test]
fn shunt_loss() {
    // 56,25 mW à 1,5 A dans 25 mΩ.
    assert_eq!(S.shunt_loss_uw(1_500_000), 56_250);
    assert_eq!(S.shunt_loss_uw(-1_500_000), 56_250);
}

/// Valeurs extrêmes : sortie saturée sans débordement intermédiaire.
#[test]
fn extremes_saturate() {
    let s = CurrentSense::new(Gain::A4, u32::MAX, 0);
    assert_eq!(s.output_uv(i32::MAX), i32::MAX);
    assert_eq!(s.output_uv(i32::MIN), i32::MIN);
    assert_eq!(s.current_ua(i32::MAX), 2_500);
}
