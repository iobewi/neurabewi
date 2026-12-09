//! Driver ADS1115 single-shot, fin de conversion sur ALERT/RDY, sans polling I²C.
//!
//! La crate de référence [`ads1x1x`](https://crates.io/crates/ads1x1x) (0.3,
//! embedded-hal 1.0) déduit la fin d'une conversion single-shot en relisant le
//! registre de configuration sur le bus. Ce driver vise l'usage inverse : un
//! déclenchement par I²C, une fin de conversion signalée par **ALERT/RDY**
//! (capturée par une GPIO qui peut dater `t_ready`), puis une seule lecture. Ce driver minimal suit
//! exactement cette séquence (TI SBAS444E §7.3.8) :
//!
//! 1. [`Ads1115::init`] : `Lo_thresh = 0x0000`, `Hi_thresh = 0x8000`
//!    → ALERT/RDY en signal de fin de conversion ;
//! 2. [`Ads1115::start`] : écriture de la configuration avec `OS = 1`,
//!    single-shot, `COMP_POL = 0`, `COMP_QUE = 0b00` ;
//! 3. front descendant ALERT/RDY : l'interruption GPIO capture `t_ready`
//!    (hors de cette crate, qui ne connaît pas le temps) ;
//! 4. [`Ads1115::read`] : lecture du registre de conversion, rendue avec le
//!    canal et le numéro de séquence de son déclenchement.
//!
//! Une seule conversion peut être en vol : [`Ads1115::start`] refuse d'en
//! lancer une autre tant que la précédente n'a pas été lue ou explicitement
//! abandonnée ([`Ads1115::abandon`], après le délai maximal).
//!
//! Canaux, pleine échelle et cadence sont choisis par l'intégration ;
//! [`Config::default`] reprend les valeurs de mise sous tension de la puce.

#![cfg_attr(not(test), no_std)]

use embedded_hal::i2c::I2c;

/// Adresse I²C selon le raccordement de la broche ADDR.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Address {
    /// ADDR → GND.
    Gnd = 0x48,
    /// ADDR → VDD.
    Vdd = 0x49,
    /// ADDR → SDA.
    Sda = 0x4A,
    /// ADDR → SCL.
    Scl = 0x4B,
}

/// Sélection du multiplexeur d'entrée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// AIN0 − AIN1.
    Diff01,
    /// AIN0 − AIN3.
    Diff03,
    /// AIN1 − AIN3.
    Diff13,
    /// AIN2 − AIN3.
    Diff23,
    /// AIN0 − GND.
    Single0,
    /// AIN1 − GND.
    Single1,
    /// AIN2 − GND.
    Single2,
    /// AIN3 − GND.
    Single3,
}

impl Channel {
    const fn mux_bits(self) -> u16 {
        match self {
            Self::Diff01 => 0b000,
            Self::Diff03 => 0b001,
            Self::Diff13 => 0b010,
            Self::Diff23 => 0b011,
            Self::Single0 => 0b100,
            Self::Single1 => 0b101,
            Self::Single2 => 0b110,
            Self::Single3 => 0b111,
        }
    }
}

/// Pleine échelle du PGA. Elle ne change pas la plage absolue des entrées
/// (GND − 0,3 V à VDD + 0,3 V).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pga {
    /// ±6,144 V.
    Fsr6_144,
    /// ±4,096 V.
    Fsr4_096,
    /// ±2,048 V.
    Fsr2_048,
    /// ±1,024 V.
    Fsr1_024,
    /// ±0,512 V.
    Fsr0_512,
    /// ±0,256 V.
    Fsr0_256,
}

impl Pga {
    const fn bits(self) -> u16 {
        match self {
            Self::Fsr6_144 => 0b000,
            Self::Fsr4_096 => 0b001,
            Self::Fsr2_048 => 0b010,
            Self::Fsr1_024 => 0b011,
            Self::Fsr0_512 => 0b100,
            Self::Fsr0_256 => 0b101,
        }
    }

    /// Pleine échelle, en µV.
    #[must_use]
    pub const fn full_scale_uv(self) -> i32 {
        match self {
            Self::Fsr6_144 => 6_144_000,
            Self::Fsr4_096 => 4_096_000,
            Self::Fsr2_048 => 2_048_000,
            Self::Fsr1_024 => 1_024_000,
            Self::Fsr0_512 => 512_000,
            Self::Fsr0_256 => 256_000,
        }
    }
}

/// Cadence de conversion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataRate {
    /// 8 SPS.
    Sps8,
    /// 16 SPS.
    Sps16,
    /// 32 SPS.
    Sps32,
    /// 64 SPS.
    Sps64,
    /// 128 SPS (défaut du circuit).
    Sps128,
    /// 250 SPS.
    Sps250,
    /// 475 SPS.
    Sps475,
    /// 860 SPS (maximum).
    Sps860,
}

impl DataRate {
    const fn bits(self) -> u16 {
        match self {
            Self::Sps8 => 0b000,
            Self::Sps16 => 0b001,
            Self::Sps32 => 0b010,
            Self::Sps64 => 0b011,
            Self::Sps128 => 0b100,
            Self::Sps250 => 0b101,
            Self::Sps475 => 0b110,
            Self::Sps860 => 0b111,
        }
    }

    /// Conversions par seconde nominales.
    #[must_use]
    pub const fn sps(self) -> u32 {
        match self {
            Self::Sps8 => 8,
            Self::Sps16 => 16,
            Self::Sps32 => 32,
            Self::Sps64 => 64,
            Self::Sps128 => 128,
            Self::Sps250 => 250,
            Self::Sps475 => 475,
            Self::Sps860 => 860,
        }
    }

    /// Durée nominale d'une conversion, en µs, arrondie au-dessus. L'oscillateur
    /// interne a une tolérance (±10 % selon la fiche) : dimensionner le délai
    /// maximal avec marge.
    #[must_use]
    pub const fn nominal_conversion_us(self) -> u32 {
        1_000_000_u32.div_ceil(self.sps())
    }
}

/// Configuration d'acquisition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    /// Pleine échelle.
    pub pga: Pga,
    /// Cadence.
    pub rate: DataRate,
}

impl Default for Config {
    /// Valeurs de mise sous tension de l'ADS1115 : ±2,048 V, 128 SPS.
    fn default() -> Self {
        Self {
            pga: Pga::Fsr2_048,
            rate: DataRate::Sps128,
        }
    }
}

/// Conversion déclenchée, en attente de lecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    /// Canal converti.
    pub channel: Channel,
    /// Numéro de séquence de la conversion (incrémenté à chaque déclenchement).
    pub seq: u32,
    /// Pleine échelle utilisée.
    pub pga: Pga,
}

/// Résultat d'une conversion, associé à son déclenchement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Conversion {
    /// Déclenchement dont provient le résultat.
    pub ticket: Ticket,
    /// Code brut signé (−32768 à +32767).
    pub raw: i16,
}

impl Conversion {
    /// Tension d'entrée différentielle, en µV (arrondi au plus proche).
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // |résultat| <= 6 144 000
    pub const fn microvolts(&self) -> i32 {
        let num = self.raw as i64 * self.ticket.pga.full_scale_uv() as i64;
        let half = if num < 0 { -16_384 } else { 16_384 };
        ((num + half) / 32_768) as i32
    }

    /// Le code est en butée de pleine échelle : la valeur est une borne.
    #[must_use]
    pub const fn saturated(&self) -> bool {
        self.raw == i16::MAX || self.raw == i16::MIN
    }
}

/// Erreurs du driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error<E> {
    /// Erreur du bus I²C.
    I2c(E),
    /// [`Ads1115::init`] n'a pas été appelé : ALERT/RDY n'est pas configuré.
    NotInitialized,
    /// Une conversion est déjà en vol.
    Busy(Ticket),
    /// Aucune conversion en vol à lire.
    NothingPending,
}

mod reg {
    pub const CONVERSION: u8 = 0x00;
    pub const CONFIG: u8 = 0x01;
    pub const LO_THRESH: u8 = 0x02;
    pub const HI_THRESH: u8 = 0x03;
}

/// Driver ADS1115.
#[derive(Debug)]
pub struct Ads1115<I2C> {
    i2c: I2C,
    address: u8,
    config: Config,
    initialized: bool,
    pending: Option<Ticket>,
    next_seq: u32,
}

impl<I2C: I2c> Ads1115<I2C> {
    /// Crée le driver, sans accès au bus.
    pub const fn new(i2c: I2C, address: Address, config: Config) -> Self {
        Self {
            i2c,
            address: address as u8,
            config,
            initialized: false,
            pending: None,
            next_seq: 0,
        }
    }

    /// Configure ALERT/RDY en signal de fin de conversion
    /// (`Lo_thresh = 0x0000`, `Hi_thresh = 0x8000`).
    ///
    /// # Errors
    ///
    /// Erreur I²C.
    pub fn init(&mut self) -> Result<(), Error<I2C::Error>> {
        self.write_reg(reg::LO_THRESH, 0x0000)?;
        self.write_reg(reg::HI_THRESH, 0x8000)?;
        self.initialized = true;
        Ok(())
    }

    /// Configuration courante.
    pub const fn config(&self) -> Config {
        self.config
    }

    /// Change la configuration ; prise en compte au prochain [`Self::start`].
    pub const fn set_config(&mut self, config: Config) {
        self.config = config;
    }

    /// Conversion en vol, s'il y en a une.
    pub const fn pending(&self) -> Option<Ticket> {
        self.pending
    }

    /// Mot de configuration écrit pour un déclenchement sur `channel`.
    #[must_use]
    pub const fn config_word(&self, channel: Channel) -> u16 {
        (1 << 15) // OS : démarrer une conversion
            | (channel.mux_bits() << 12)
            | (self.config.pga.bits() << 9)
            | (1 << 8) // MODE : single-shot
            | (self.config.rate.bits() << 5)
        // COMP_MODE = 0, COMP_POL = 0 (actif bas), COMP_LAT = 0, COMP_QUE = 0b00
    }

    /// Déclenche une conversion single-shot.
    ///
    /// # Errors
    ///
    /// [`Error::NotInitialized`], [`Error::Busy`] si une conversion est en vol,
    /// ou erreur I²C (aucune conversion n'est alors considérée en vol).
    pub fn start(&mut self, channel: Channel) -> Result<Ticket, Error<I2C::Error>> {
        if !self.initialized {
            return Err(Error::NotInitialized);
        }
        if let Some(t) = self.pending {
            return Err(Error::Busy(t));
        }
        self.write_reg(reg::CONFIG, self.config_word(channel))?;
        let ticket = Ticket {
            channel,
            seq: self.next_seq,
            pga: self.config.pga,
        };
        self.next_seq = self.next_seq.wrapping_add(1);
        self.pending = Some(ticket);
        Ok(ticket)
    }

    /// Lit le résultat de la conversion en vol. À appeler **après** le front
    /// descendant d'ALERT/RDY : le driver ne vérifie pas que la conversion est
    /// terminée (ce serait un polling I²C).
    ///
    /// # Errors
    ///
    /// [`Error::NothingPending`], ou erreur I²C (la conversion reste alors en
    /// vol : relire, ou l'abandonner).
    pub fn read(&mut self) -> Result<Conversion, Error<I2C::Error>> {
        let ticket = self.pending.ok_or(Error::NothingPending)?;
        let mut buf = [0u8; 2];
        self.i2c
            .write_read(self.address, &[reg::CONVERSION], &mut buf)
            .map_err(Error::I2c)?;
        self.pending = None;
        Ok(Conversion {
            ticket,
            raw: i16::from_be_bytes(buf),
        })
    }

    /// Abandonne la conversion en vol (délai maximal dépassé, événement
    /// ALERT/RDY manqué) et rend son ticket pour invalidation.
    ///
    /// Si la conversion n'était pas réellement terminée, un nouveau
    /// déclenchement écrit pendant celle-ci ne la redémarre pas : attendre au
    /// moins une [`DataRate::nominal_conversion_us`] (avec marge) avant
    /// [`Self::start`].
    pub const fn abandon(&mut self) -> Option<Ticket> {
        self.pending.take()
    }

    /// Rend le bus.
    pub fn release(self) -> I2C {
        self.i2c
    }

    fn write_reg(&mut self, reg: u8, value: u16) -> Result<(), Error<I2C::Error>> {
        let [hi, lo] = value.to_be_bytes();
        self.i2c
            .write(self.address, &[reg, hi, lo])
            .map_err(Error::I2c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_hal_mock::eh1::i2c::{Mock, Transaction as T};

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
}
