//! Capteur angulaire magnétique AS5600.
//!
//! S'appuie sur la crate existante [`as5600`](https://crates.io/crates/as5600)
//! (0.8, embedded-hal 1.0) pour l'accès aux registres, et ajoute :
//!
//! - [`Encoder`] : façade **en lecture et configuration volatile
//!   uniquement**. Les fonctions `persist_*` de la crate amont (commande BURN,
//!   OTP gravable 3 fois au plus, irréversible) ne sont volontairement pas
//!   exposées ;
//! - [`AngleTracker`] : suivi multi-tours entier à partir de `RAW_ANGLE`,
//!   avec franchissement 0/4095 et seuil de plausibilité paramétrable ;
//! - conversions entières codes → millidegrés et → centièmes de pas, pour un
//!   nombre de pas par tour fourni par l'appelant.
//!
//! Le rôle du capteur (référence réservée au superviseur, par exemple) et son
//! cloisonnement relèvent de l'intégration.

#![cfg_attr(not(test), no_std)]

use as5600::As5600;
use embedded_hal::i2c::I2c;

pub use as5600::configuration::Configuration;
pub use as5600::error::Error;
pub use as5600::status::Status as MagnetStatus;

/// Codes par tour (12 bits).
pub const CODES_PER_REV: i64 = 4096;

/// Façade AS5600 sans accès OTP.
#[derive(Debug)]
pub struct Encoder<I2C> {
    dev: As5600<I2C>,
}

impl<I2C: I2c> Encoder<I2C> {
    /// Capteur à l'adresse fixe 0x36.
    pub fn new(i2c: I2C) -> Self {
        Self {
            dev: As5600::new(i2c),
        }
    }

    /// Angle brut 12 bits (`RAW_ANGLE`, indépendant de ZPOS/MPOS).
    ///
    /// # Errors
    ///
    /// Erreur I²C.
    pub fn raw_angle(&mut self) -> Result<u16, Error<I2C::Error>> {
        self.dev.raw_angle()
    }

    /// État de détection de l'aimant.
    ///
    /// # Errors
    ///
    /// Erreur I²C ou motif de bits invalide.
    pub fn magnet_status(&mut self) -> Result<MagnetStatus, Error<I2C::Error>> {
        self.dev.magnet_status()
    }

    /// Gain automatique (AGC), utile pour qualifier l'entrefer.
    ///
    /// # Errors
    ///
    /// Erreur I²C.
    pub fn automatic_gain_control(&mut self) -> Result<u8, Error<I2C::Error>> {
        self.dev.automatic_gain_control()
    }

    /// Amplitude du champ (`MAGNITUDE`).
    ///
    /// # Errors
    ///
    /// Erreur I²C.
    pub fn magnitude(&mut self) -> Result<u16, Error<I2C::Error>> {
        self.dev.magnitude()
    }

    /// Lit la configuration (filtres, hystérésis, alimentation…).
    ///
    /// # Errors
    ///
    /// Erreur I²C ou configuration invalide.
    pub fn config(&mut self) -> Result<Configuration, Error<I2C::Error>> {
        self.dev.config()
    }

    /// Écrit la configuration **volatile** (perdue à la mise hors tension).
    /// Le filtrage interne ajoute une latence à mesurer (compromis bruit/retard).
    ///
    /// # Errors
    ///
    /// Erreur I²C.
    pub fn set_config(&mut self, config: Configuration) -> Result<(), Error<I2C::Error>> {
        self.dev.set_config(config)
    }

    /// Rend le bus.
    pub fn release(self) -> I2C {
        self.dev.release()
    }
}

/// Échantillon suivi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sample {
    /// Position multi-tours accumulée, en codes (4096 par tour).
    pub position: i64,
    /// Variation depuis l'échantillon précédent, en codes, dans [−2047, 2048].
    pub delta: i16,
    /// `false` si `|delta|` dépasse le maximum plausible configuré : le sens
    /// du franchissement est alors ambigu (sous-échantillonnage).
    pub plausible: bool,
}

/// Suivi multi-tours par chemin le plus court entre deux lectures.
///
/// Valide tant que le rotor parcourt moins d'un demi-tour entre deux
/// échantillons ; `max_plausible_delta` permet de signaler les échantillons
/// suspects bien avant cette limite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AngleTracker {
    last: Option<u16>,
    position: i64,
    max_plausible_delta: u16,
}

impl AngleTracker {
    /// Nouveau suivi ; la première lecture définit la position initiale
    /// (dans [0, 4095]).
    #[must_use]
    pub const fn new(max_plausible_delta: u16) -> Self {
        Self {
            last: None,
            position: 0,
            max_plausible_delta,
        }
    }

    /// Intègre une lecture `RAW_ANGLE` (12 bits).
    pub fn update(&mut self, raw: u16) -> Sample {
        let raw = raw & 0x0FFF;
        let Some(last) = self.last else {
            self.last = Some(raw);
            self.position = i64::from(raw);
            return Sample {
                position: self.position,
                delta: 0,
                plausible: true,
            };
        };
        // Différence modulo 4096 ramenée dans [−2047, 2048].
        #[allow(clippy::cast_possible_wrap)]
        let mut delta = (raw.wrapping_sub(last) & 0x0FFF) as i16;
        if delta > 2048 {
            delta -= 4096;
        }
        self.last = Some(raw);
        self.position += i64::from(delta);
        Sample {
            position: self.position,
            delta,
            plausible: delta.unsigned_abs() <= self.max_plausible_delta,
        }
    }

    /// Position accumulée, en codes.
    #[must_use]
    pub const fn position(&self) -> i64 {
        self.position
    }

    /// Oublie l'historique (perte de référence, aimant absent…).
    pub const fn reset(&mut self) {
        self.last = None;
        self.position = 0;
    }
}

/// Codes → millidegrés (arrondi vers zéro).
#[must_use]
pub const fn codes_to_mdeg(codes: i64) -> i64 {
    codes * 360_000 / CODES_PER_REV
}

/// Codes → centièmes de pas moteur, pour `steps_per_rev` pas par tour
/// (avec 200 pas par tour, 1 pas = 20,48 codes).
#[must_use]
pub const fn codes_to_centisteps(codes: i64, steps_per_rev: u32) -> i64 {
    codes * steps_per_rev as i64 * 100 / CODES_PER_REV
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_hal_mock::eh1::i2c::{Mock, Transaction as T};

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
}
