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

#![no_std]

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
    /// Position multi-tours accumulée, en codes (4096 par tour), ou `None`
    /// si la référence multi-tours est perdue (voir [`AngleTracker`]).
    pub position: Option<i64>,
    /// Variation depuis l'échantillon précédent, en codes, dans [−2047, 2048].
    pub delta: i16,
    /// `false` si `|delta|` dépasse le maximum plausible configuré pour cet
    /// échantillon : le sens du franchissement est alors ambigu.
    pub plausible: bool,
}

/// Suivi multi-tours par chemin le plus court entre deux lectures.
///
/// Valide tant que le rotor parcourt moins d'un demi-tour entre deux
/// échantillons. Une variation d'exactement un demi-tour (±2048 codes) est
/// ambiguë et toujours non plausible, quel que soit le seuil ; un dépassement
/// de capacité de l'accumulateur invalide aussi la position. Dès qu'une
/// variation dépasse `max_plausible_delta`, le nombre
/// de tours peut être faux : la position devient **invalide** (`None`) et le
/// reste, même si les variations suivantes redeviennent plausibles, jusqu'à
/// une nouvelle référence ([`Self::set_reference`] ou [`Self::reset`]).
/// Seul l'angle dans le tour reste exploitable entre-temps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AngleTracker {
    last: Option<u16>,
    position: i64,
    valid: bool,
    max_plausible_delta: u16,
}

impl AngleTracker {
    /// Nouveau suivi ; la première lecture définit la position initiale
    /// (dans [0, 4095]), sauf référence fixée avant par [`Self::set_reference`].
    #[must_use]
    pub const fn new(max_plausible_delta: u16) -> Self {
        Self {
            last: None,
            position: 0,
            valid: true,
            max_plausible_delta,
        }
    }

    /// Intègre une lecture `RAW_ANGLE` (12 bits).
    pub fn update(&mut self, raw: u16) -> Sample {
        let raw = raw & 0x0FFF;
        let Some(last) = self.last else {
            self.last = Some(raw);
            self.position = i64::from(raw);
            self.valid = true;
            return Sample {
                position: Some(self.position),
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
        // Un demi-tour exact est ambigu : sens indéterminable.
        let plausible =
            delta.unsigned_abs() < 2048 && delta.unsigned_abs() <= self.max_plausible_delta;
        self.valid &= plausible;
        self.last = Some(raw);
        match self.position.checked_add(i64::from(delta)) {
            Some(p) => self.position = p,
            None => self.valid = false,
        }
        Sample {
            position: self.position(),
            delta,
            plausible,
        }
    }

    /// Position accumulée, en codes, ou `None` si la référence est perdue.
    #[must_use]
    pub const fn position(&self) -> Option<i64> {
        if self.valid && self.last.is_some() {
            Some(self.position)
        } else {
            None
        }
    }

    /// Établit une nouvelle référence : la lecture `raw` correspond à la
    /// position absolue `position` (codes). Rend la position valide.
    pub fn set_reference(&mut self, raw: u16, position: i64) {
        self.last = Some(raw & 0x0FFF);
        self.position = position;
        self.valid = true;
    }

    /// Oublie l'historique : la prochaine lecture redéfinit la position dans
    /// [0, 4095] (perte de référence, aimant absent…).
    pub const fn reset(&mut self) {
        self.last = None;
        self.position = 0;
        self.valid = true;
    }
}

/// Codes → millidegrés (arrondi vers zéro), saturé à `i64`.
#[must_use]
pub const fn codes_to_mdeg(codes: i64) -> i64 {
    saturate_i64(codes as i128 * 360_000 / CODES_PER_REV as i128)
}

/// Codes → centièmes de pas moteur, pour `steps_per_rev` pas par tour
/// (avec 200 pas par tour, 1 pas = 20,48 codes), saturé à `i64`.
#[must_use]
pub const fn codes_to_centisteps(codes: i64, steps_per_rev: u32) -> i64 {
    saturate_i64(codes as i128 * steps_per_rev as i128 * 100 / CODES_PER_REV as i128)
}

#[allow(clippy::cast_possible_truncation)] // borné juste avant
const fn saturate_i64(v: i128) -> i64 {
    if v > i64::MAX as i128 {
        i64::MAX
    } else if v < i64::MIN as i128 {
        i64::MIN
    } else {
        v as i64
    }
}
