//! Tests de `hw-as5600` (API publique uniquement).

use embedded_hal_mock::eh1::i2c::{Mock, Transaction as T};
use hw_as5600::*;

#[test]
fn wraps_forward_and_backward() {
    let mut t = AngleTracker::new(512);
    assert_eq!(t.update(4090).position, 4090);
    let s = t.update(5);
    assert_eq!((s.delta, s.position, s.plausible), (11, 4101, true));
    let s = t.update(4094);
    assert_eq!((s.delta, s.position), (-7, 4094));
}

#[test]
fn flags_implausible_jump() {
    let mut t = AngleTracker::new(100);
    t.update(0);
    let s = t.update(1500);
    assert!(!s.plausible);
    t.reset();
    assert_eq!(t.update(7).position, 7);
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
    assert_eq!(t.position(), 3 * 4096 / 100 * 100);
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
