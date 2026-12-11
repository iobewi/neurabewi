//! Mesure de courant par shunt + amplificateur INA240.
//!
//! L'INA240 est un amplificateur **analogique** : il n'a ni registre ni bus, donc
//! pas de driver au sens embedded-hal (aucune crate existante sur crates.io ; les
//! crates `ina219`, `ina226`… visent des moniteurs I²C différents). Cette crate
//! fournit la conversion entière entre la tension de sortie (lue par un ADC
//! quelconque, déjà convertie en µV) et le courant signé :
//!
//! ```text
//! Vout = Vref + G × Rshunt × I
//! ```
//!
//! Le gain est celui de la variante de la puce ([`Gain`]) ; le shunt, la
//! référence de sortie et l'excursion utile sont des **paramètres du montage**
//! fournis par l'intégration. La référence n'étant pas nécessairement
//! ratiométrique avec l'ADC, [`CurrentSense::with_vref_uv`] permet d'utiliser
//! une Vref mesurée.
//!
//! La pleine échelle est limitée par l'excursion de sortie : une telle chaîne ne
//! constitue pas à elle seule une protection de surintensité.
//!
//! Aucune arithmétique flottante.

#![no_std]

/// Variante de gain de l'INA240.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gain {
    /// INA240A1 : 20 V/V.
    A1,
    /// INA240A2 : 50 V/V.
    A2,
    /// INA240A3 : 100 V/V.
    A3,
    /// INA240A4 : 200 V/V.
    A4,
}

impl Gain {
    /// Gain en V/V.
    #[must_use]
    pub const fn volts_per_volt(self) -> u32 {
        match self {
            Self::A1 => 20,
            Self::A2 => 50,
            Self::A3 => 100,
            Self::A4 => 200,
        }
    }
}

/// Une voie de mesure : un INA240 et son shunt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrentSense {
    gain: Gain,
    shunt_uohm: u32,
    vref_uv: i32,
}

/// Courant reconstruit, avec indication de saturation de la sortie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Current {
    /// Courant signé, en µA (le signe suit le sens de câblage du shunt).
    pub ua: i32,
    /// La sortie était hors de l'excursion utile déclarée : la valeur est une
    /// borne, pas une mesure.
    pub saturated: bool,
}

impl CurrentSense {
    /// Crée une voie avec un gain, un shunt (µΩ) et une référence de sortie (µV).
    ///
    /// # Panics
    ///
    /// Si `shunt_uohm` vaut zéro.
    #[must_use]
    pub const fn new(gain: Gain, shunt_uohm: u32, vref_uv: i32) -> Self {
        assert!(shunt_uohm > 0, "shunt nul");
        Self {
            gain,
            shunt_uohm,
            vref_uv,
        }
    }

    /// Même voie avec une référence de sortie mesurée.
    #[must_use]
    pub const fn with_vref_uv(self, vref_uv: i32) -> Self {
        Self { vref_uv, ..self }
    }

    /// Référence de sortie utilisée, en µV.
    #[must_use]
    pub const fn vref_uv(&self) -> i32 {
        self.vref_uv
    }

    /// Sensibilité G × R, en µV par mA (20 V/V × 25 mΩ → 500 µV/mA = 0,5 V/A).
    #[must_use]
    pub const fn sensitivity_uv_per_ma(&self) -> u32 {
        // V/V × µΩ = µV/A → / 1000 pour des µV/mA
        self.gain.volts_per_volt() * self.shunt_uohm / 1_000
    }

    /// Courant correspondant à une tension de sortie `vout_uv`, en µA.
    #[must_use]
    pub const fn current_ua(&self, vout_uv: i32) -> i32 {
        let dv = vout_uv as i128 - self.vref_uv as i128;
        // µV × 1e6 / (V/V × µΩ) = µA
        let den = self.gain.volts_per_volt() as i128 * self.shunt_uohm as i128;
        clamp_i32(div_round(dv * 1_000_000, den))
    }

    /// Tension de sortie idéale pour un courant `current_ua`, en µV.
    #[must_use]
    pub const fn output_uv(&self, current_ua: i32) -> i32 {
        // 128 bits : µA × V/V × µΩ dépasse 64 bits aux extrêmes.
        let num = current_ua as i128 * self.gain.volts_per_volt() as i128 * self.shunt_uohm as i128;
        clamp_i32(self.vref_uv as i128 + div_round(num, 1_000_000))
    }

    /// Reconstruit le courant en signalant la saturation hors de
    /// `[out_min_uv, out_max_uv]`, excursion utile réelle de la sortie.
    #[must_use]
    pub const fn measure(&self, vout_uv: i32, out_min_uv: i32, out_max_uv: i32) -> Current {
        let saturated = vout_uv <= out_min_uv || vout_uv >= out_max_uv;
        let clamped = if vout_uv < out_min_uv {
            out_min_uv
        } else if vout_uv > out_max_uv {
            out_max_uv
        } else {
            vout_uv
        };
        Current {
            ua: self.current_ua(clamped),
            saturated,
        }
    }

    /// Pleine échelle (min, max) en µA pour une excursion utile donnée.
    #[must_use]
    pub const fn full_scale_ua(&self, out_min_uv: i32, out_max_uv: i32) -> (i32, i32) {
        (self.current_ua(out_min_uv), self.current_ua(out_max_uv))
    }

    /// Puissance dissipée dans le shunt complet à `current_ua`, en µW.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // < 2^55 pour tout i32 × u32
    pub const fn shunt_loss_uw(&self, current_ua: i32) -> u64 {
        let i = current_ua.unsigned_abs() as u128;
        // µA² × µΩ = 1e-18 W → / 1e12 pour des µW
        (i * i * self.shunt_uohm as u128 / 1_000_000_000_000) as u64
    }
}

/// Division entière arrondie au plus proche (demi-valeurs à l'écart de zéro).
const fn div_round(num: i128, den: i128) -> i128 {
    if (num < 0) == (den < 0) {
        (num + den / 2) / den
    } else {
        (num - den / 2) / den
    }
}

#[allow(clippy::cast_possible_truncation)] // borné : valeur saturée juste avant
const fn clamp_i32(v: i128) -> i32 {
    if v > i32::MAX as i128 {
        i32::MAX
    } else if v < i32::MIN as i128 {
        i32::MIN
    } else {
        v as i32
    }
}
