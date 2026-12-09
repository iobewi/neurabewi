//! Diviseur résistif avec condensateur de filtrage optionnel.
//!
//! Composant passif : pas de driver, mais une conversion entière entre la
//! tension divisée mesurée par un ADC (µV) et la tension d'origine, plus les
//! grandeurs du filtre. Toutes les valeurs sont des paramètres.
//!
//! ```text
//! Entrée ── Rh ──┬── sortie (ADC)
//!                ├── Rl ── GND
//!                └── C ─── GND   (c_pf = 0 : pas de condensateur)
//! ```
//!
//! Pour une mesure différentielle entre deux diviseurs identiques, la même
//! reconstruction s'applique à la différence. Elle suppose des bras appairés et
//! néglige la charge d'entrée de l'ADC ; le filtre **retarde** le signal.

#![cfg_attr(not(test), no_std)]

/// Un diviseur Rh / Rl avec condensateur en parallèle sur Rl.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RcDivider {
    /// Bras haut, en Ω.
    pub r_high_ohm: u32,
    /// Bras bas, en Ω.
    pub r_low_ohm: u32,
    /// Condensateur en parallèle sur le bras bas, en pF (0 si absent).
    pub c_pf: u32,
}

impl RcDivider {
    /// Tension d'entrée (µV) reconstruite à partir de la tension divisée (µV).
    #[must_use]
    pub const fn input_uv(&self, divided_uv: i32) -> i32 {
        let num = divided_uv as i64 * (self.r_high_ohm as i64 + self.r_low_ohm as i64);
        clamp_i32(div_round(num, self.r_low_ohm as i64))
    }

    /// Tension divisée (µV) attendue pour une tension d'entrée (µV).
    #[must_use]
    pub const fn divided_uv(&self, input_uv: i32) -> i32 {
        let num = input_uv as i64 * self.r_low_ohm as i64;
        clamp_i32(div_round(
            num,
            self.r_high_ohm as i64 + self.r_low_ohm as i64,
        ))
    }

    /// Résistance de Thévenin vue par l'entrée, en Ω (Rh ∥ Rl).
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::manual_midpoint)] // Rh·Rl/(Rh+Rl) < min(Rh, Rl)
    pub const fn thevenin_ohm(&self) -> u32 {
        let (h, l) = (self.r_high_ohm as u64, self.r_low_ohm as u64);
        ((h * l + (h + l) / 2) / (h + l)) as u32
    }

    /// Constante de temps du filtre, en ns (`R_thévenin × C`).
    #[must_use]
    pub const fn time_constant_ns(&self) -> u64 {
        let (h, l) = (self.r_high_ohm as u64, self.r_low_ohm as u64);
        // Ω × pF = ps → / 1000 pour des ns ; calcul exact sur le parallèle.
        (h * l * self.c_pf as u64 + (h + l) * 500) / ((h + l) * 1_000)
    }

    /// Fréquence de coupure à −3 dB, en mHz : 1 / (2π τ).
    #[must_use]
    pub const fn cutoff_mhz(&self) -> u64 {
        // 1e12 mHz·ns / (2π × τ_ns), 2π ≈ 710 / 113 (erreur < 1e-6).
        let tau = self.time_constant_ns();
        if tau == 0 {
            return u64::MAX;
        }
        (1_000_000_000_000u64 * 113 + tau * 710 / 2) / (tau * 710)
    }
}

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
    fn filter() {
        assert_eq!(D.thevenin_ohm(), 8_246);
        assert_eq!(D.time_constant_ns(), 824_561);
        // ≈ 193 Hz
        assert_eq!(D.cutoff_mhz() / 1_000, 193);
    }
}
