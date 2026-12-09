//! Tests de `hw-as5600` (API publique uniquement).

use embedded_hal_mock::eh1::i2c::{Mock, Transaction as T};
use hw_as5600::*;

#[test]
fn wraps_forward_and_backward() {
    let mut t = AngleTracker::new(512);
    assert_eq!(t.update(4090).position, Some(4090));
    let s = t.update(5);
    assert_eq!((s.delta, s.position, s.plausible), (11, Some(4101), true));
    let s = t.update(4094);
    assert_eq!((s.delta, s.position), (-7, Some(4094)));
}

#[test]
fn flags_implausible_jump() {
    let mut t = AngleTracker::new(100);
    t.update(0);
    let s = t.update(1500);
    assert!(!s.plausible);
    assert_eq!(s.position, None);
    t.reset();
    assert_eq!(t.update(7).position, Some(7));
}

#[test]
fn many_turns() {
    let mut t = AngleTracker::new(2048);
    let mut raw: u16 = 0;
    t.update(raw);
    for _ in 0..(3 * 4096 / 100) {
        raw = (raw + 100) & 0x0FFF;
        t.update(raw);
    }
    assert_eq!(t.position(), Some(3 * 4096 / 100 * 100));
}

/// Revue PR #8, P1 : `0 → 2048 → 4090 → 0` avec un seuil de 100 codes ne doit
/// pas aboutir à une position plausible décalée d'un tour.
#[test]
fn invalid_position_stays_invalid_until_new_reference() {
    let mut t = AngleTracker::new(100);
    assert_eq!(t.update(0).position, Some(0));
    let s = t.update(2048);
    assert!(!s.plausible);
    assert_eq!(s.position, None);
    let s = t.update(4090);
    assert!(!s.plausible);
    assert_eq!(s.position, None);
    // Variation redevenue plausible : la position reste invalide.
    let s = t.update(0);
    assert!(s.plausible);
    assert_eq!(s.position, None);
    assert_eq!(t.position(), None);
    // Nouvelle référence fournie par l'appelant.
    t.set_reference(0, 0);
    assert_eq!(t.position(), Some(0));
    assert_eq!(t.update(50).position, Some(50));
}

/// Contre-revue PR #8, P1 : un demi-tour exact est ambigu, même avec un seuil
/// de 2048 ; `0 → 2048 → 0` ne doit pas créer un tour fantôme valide.
#[test]
fn exact_half_turn_is_never_plausible() {
    let mut t = AngleTracker::new(2048);
    t.update(0);
    let s = t.update(2048);
    assert_eq!((s.delta, s.plausible, s.position), (2048, false, None));
    let s = t.update(0);
    assert!(!s.plausible);
    assert_eq!(t.position(), None);
    // Juste sous le demi-tour : plausible avec ce seuil.
    let mut t = AngleTracker::new(2048);
    t.update(0);
    assert_eq!(t.update(2047).position, Some(2047));
}

/// Contre-revue PR #8, P2 : un dépassement de l'accumulateur invalide la
/// position au lieu de paniquer ou de boucler.
#[test]
fn accumulator_overflow_invalidates() {
    let mut t = AngleTracker::new(100);
    t.set_reference(4095, i64::MAX);
    let s = t.update(0);
    assert!(s.plausible);
    assert_eq!(s.position, None);
    let mut t = AngleTracker::new(100);
    t.set_reference(0, i64::MIN);
    assert_eq!(t.update(4095).position, None);
    let mut t = AngleTracker::new(100);
    t.set_reference(0, i64::MAX - 1);
    assert_eq!(t.update(1).position, Some(i64::MAX));
}

#[test]
fn conversions() {
    assert_eq!(codes_to_mdeg(4096), 360_000);
    assert_eq!(codes_to_mdeg(1), 87);
    // 1 pas = 20,48 codes
    assert_eq!(codes_to_centisteps(2048, 200), 10_000);
    assert_eq!(codes_to_centisteps(21, 200), 102);
}

#[test]
fn raw_angle_reads_register_0x0c() {
    let i2c = Mock::new(&[T::write_read(0x36, vec![0x0C], vec![0x0F, 0xFF])]);
    let mut e = Encoder::new(i2c);
    assert_eq!(e.raw_angle().unwrap(), 4095);
    e.release().done();
}

#[test]
fn conversions_saturate() {
    assert_eq!(codes_to_mdeg(i64::MAX), i64::MAX);
    assert_eq!(codes_to_mdeg(i64::MIN), i64::MIN);
    assert_eq!(codes_to_centisteps(i64::MAX, u32::MAX), i64::MAX);
    assert_eq!(codes_to_centisteps(i64::MIN, u32::MAX), i64::MIN);
}
