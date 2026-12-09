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

#![cfg_attr(not(test), no_std)]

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
        let dv = vout_uv as i64 - self.vref_uv as i64;
        // µV × 1e6 / (V/V × µΩ) = µA
        let den = self.gain.volts_per_volt() as i64 * self.shunt_uohm as i64;
        clamp_i32(div_round(dv * 1_000_000, den))
    }

    /// Tension de sortie idéale pour un courant `current_ua`, en µV.
    #[must_use]
    pub const fn output_uv(&self, current_ua: i32) -> i32 {
        let num = current_ua as i64 * self.gain.volts_per_volt() as i64 * self.shunt_uohm as i64;
        clamp_i32(self.vref_uv as i64 + div_round(num, 1_000_000))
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
const fn div_round(num: i64, den: i64) -> i64 {
    if (num < 0) == (den < 0) {
        (num + den / 2) / den
    } else {
        (num - den / 2) / den
    }
}

#[allow(clippy::cast_possible_truncation)] // borné : valeur saturée juste avant
const fn clamp_i32(v: i64) -> i32 {
    if v > i32::MAX as i64 {
        i32::MAX
    } else if v < i32::MIN as i64 {
        i32::MIN
    } else {
        v as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
