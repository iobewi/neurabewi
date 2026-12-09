//! Tests de `hw-ads1115` (API publique uniquement).

use embedded_hal_mock::eh1::i2c::{Mock, Transaction as T};
use hw_ads1115::*;

const A: u8 = 0x48;
/// Données de test : ±1,024 V, 860 SPS.
const CFG: Config = Config {
    pga: Pga::Fsr1_024,
    rate: DataRate::Sps860,
};

#[test]
fn default_is_power_on_value() {
    let d = Ads1115::new(Mock::new(&[]), Address::Gnd, Config::default());
    // Registre de configuration au reset : 0x8583 (sans OS ni comparateur).
    assert_eq!(d.config_word(Channel::Diff01) & 0x7FE0, 0x8583 & 0x7FE0);
    d.release().done();
}

fn init_tx() -> [T; 2] {
    [
        T::write(A, vec![0x02, 0x00, 0x00]),
        T::write(A, vec![0x03, 0x80, 0x00]),
    ]
}

#[test]
fn poc_config_word() {
    let d = Ads1115::new(Mock::new(&[]), Address::Gnd, CFG);
    // OS=1, MUX=000, PGA=011, MODE=1, DR=111, COMP=00000
    assert_eq!(d.config_word(Channel::Diff01), 0b1000_0111_1110_0000);
    // MUX=011
    assert_eq!(d.config_word(Channel::Diff23), 0b1011_0111_1110_0000);
    d.release().done();
}

#[test]
fn start_read_sequence_alternating_channels() {
    let mut tx = init_tx().to_vec();
    tx.extend([
        T::write(A, vec![0x01, 0x87, 0xE0]),
        T::write_read(A, vec![0x00], vec![0x40, 0x00]),
        T::write(A, vec![0x01, 0xB7, 0xE0]),
        T::write_read(A, vec![0x00], vec![0xC0, 0x00]),
    ]);
    let mut d = Ads1115::new(Mock::new(&tx), Address::Gnd, CFG);
    d.init().unwrap();

    let ta = d.start(Channel::Diff01).unwrap();
    assert_eq!(ta.seq, 0);
    let a = d.read().unwrap();
    assert_eq!(a.ticket, ta);
    assert_eq!(a.microvolts(), 512_000);

    let tb = d.start(Channel::Diff23).unwrap();
    assert_eq!(tb.seq, 1);
    let b = d.read().unwrap();
    assert_eq!(b.ticket.channel, Channel::Diff23);
    assert_eq!(b.microvolts(), -512_000);
    d.release().done();
}

#[test]
fn refuses_without_init_and_when_busy() {
    let mut tx = init_tx().to_vec();
    tx.push(T::write(A, vec![0x01, 0x87, 0xE0]));
    let mut d = Ads1115::new(Mock::new(&tx), Address::Gnd, CFG);
    assert_eq!(d.start(Channel::Diff01), Err(Error::NotInitialized));
    assert_eq!(d.read(), Err(Error::NothingPending));
    d.init().unwrap();
    let t = d.start(Channel::Diff01).unwrap();
    assert_eq!(d.start(Channel::Diff23), Err(Error::Busy(t)));
    assert_eq!(d.abandon(), Some(t));
    assert_eq!(d.pending(), None);
    d.release().done();
}

#[test]
fn lsb_and_saturation() {
    let t = Ticket {
        channel: Channel::Diff01,
        seq: 0,
        pga: Pga::Fsr1_024,
    };
    // 1 LSB = 31,25 µV
    assert_eq!(Conversion { ticket: t, raw: 32 }.microvolts(), 1_000);
    assert!(
        Conversion {
            ticket: t,
            raw: i16::MAX
        }
        .saturated()
    );
    assert!(!Conversion { ticket: t, raw: 0 }.saturated());
}

#[test]
fn conversion_time() {
    assert_eq!(DataRate::Sps860.nominal_conversion_us(), 1_163);
}
