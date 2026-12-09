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
//!
//! [`SensorDivider`] traite le problème inverse : un bras est un capteur
//! résistif (thermistance, photorésistance, jauge…) dont on cherche la
//! résistance à partir de la tension de sortie et de l'alimentation.

#![no_std]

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
    ///
    /// Saturé à `i32` ; avec `r_low_ohm == 0`, rend la borne du signe de
    /// `divided_uv` (ou 0).
    pub const fn input_uv(&self, divided_uv: i32) -> i32 {
        if self.r_low_ohm == 0 {
            return if divided_uv > 0 {
                i32::MAX
            } else if divided_uv < 0 {
                i32::MIN
            } else {
                0
            };
        }
        let num = divided_uv as i128 * (self.r_high_ohm as i128 + self.r_low_ohm as i128);
        clamp_i32(div_round(num, self.r_low_ohm as i128))
    }

    /// Tension divisée (µV) attendue pour une tension d'entrée (µV).
    #[must_use]
    ///
    /// Rend 0 si les deux bras sont nuls.
    pub const fn divided_uv(&self, input_uv: i32) -> i32 {
        let den = self.r_high_ohm as i128 + self.r_low_ohm as i128;
        if den == 0 {
            return 0;
        }
        clamp_i32(div_round(input_uv as i128 * self.r_low_ohm as i128, den))
    }

    /// Résistance de Thévenin vue par l'entrée, en Ω (Rh ∥ Rl).
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::manual_midpoint)] // Rh·Rl/(Rh+Rl) < min(Rh, Rl)
    pub const fn thevenin_ohm(&self) -> u32 {
        let (h, l) = (self.r_high_ohm as u128, self.r_low_ohm as u128);
        if h + l == 0 {
            return 0;
        }
        ((h * l + (h + l) / 2) / (h + l)) as u32
    }

    /// Constante de temps du filtre, en ns (`R_thévenin × C`).
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // < 2^96 / 1000, saturé
    pub const fn time_constant_ns(&self) -> u64 {
        let (h, l) = (self.r_high_ohm as u128, self.r_low_ohm as u128);
        if h + l == 0 {
            return 0;
        }
        // Ω × pF = ps → / 1000 pour des ns ; calcul exact sur le parallèle,
        // en 128 bits (le produit Rh·Rl·C dépasse 64 bits).
        let ns = (h * l * self.c_pf as u128 + (h + l) * 500) / ((h + l) * 1_000);
        if ns > u64::MAX as u128 {
            u64::MAX
        } else {
            ns as u64
        }
    }

    /// Fréquence de coupure à −3 dB, en mHz : 1 / (2π τ).
    #[must_use]
    pub const fn cutoff_mhz(&self) -> u64 {
        // 1e12 mHz·ns / (2π × τ_ns), 2π ≈ 710 / 113 (erreur < 1e-6).
        let tau = self.time_constant_ns();
        if tau == 0 {
            return u64::MAX;
        }
        let tau = tau as u128;
        #[allow(clippy::cast_possible_truncation)] // <= 1,6e11
        let mhz = ((1_000_000_000_000u128 * 113 + tau * 710 / 2) / (tau * 710)) as u64;
        mhz
    }
}

/// Bras d'un diviseur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arm {
    /// Entre l'alimentation et la sortie.
    High,
    /// Entre la sortie et la masse (côté condensateur de filtrage).
    Low,
}

/// Diviseur dont un bras est un capteur résistif et l'autre une résistance
/// fixe, alimenté sous une tension connue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SensorDivider {
    /// Bras occupé par le capteur.
    pub sensor_arm: Arm,
    /// Résistance fixe de l'autre bras, en Ω.
    pub fixed_ohm: u32,
    /// Tension d'alimentation du diviseur, en µV (idéalement la référence de
    /// l'ADC, pour une mesure ratiométrique).
    pub supply_uv: u32,
    /// Condensateur en parallèle sur le bras bas, en pF (0 si absent).
    pub c_pf: u32,
}

impl SensorDivider {
    /// Résistance du capteur pour une tension de sortie `output_uv` ; `None`
    /// si la sortie est aux rails (capteur ouvert ou en court-circuit) ou si
    /// le résultat dépasse `u32`.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // vérifié <= u32::MAX
    pub const fn sensor_ohm(&self, output_uv: u32) -> Option<u32> {
        if output_uv == 0 || output_uv >= self.supply_uv {
            return None;
        }
        // Vout / Vs = Rl / (Rh + Rl)  →  Rl = Rh·Vout / (Vs − Vout),
        //                                 Rh = Rl·(Vs − Vout) / Vout.
        let (v, rest) = (output_uv as u64, (self.supply_uv - output_uv) as u64);
        let rf = self.fixed_ohm as u64;
        let r = match self.sensor_arm {
            Arm::Low => (rf * v + rest / 2) / rest,
            Arm::High => (rf * rest + v / 2) / v,
        };
        if r > u32::MAX as u64 {
            None
        } else {
            Some(r as u32)
        }
    }

    /// Diviseur complet pour une résistance de capteur donnée (Thévenin,
    /// constante de temps et coupure au point de fonctionnement).
    #[must_use]
    pub const fn at(&self, sensor_ohm: u32) -> RcDivider {
        let (r_high_ohm, r_low_ohm) = match self.sensor_arm {
            Arm::High => (sensor_ohm, self.fixed_ohm),
            Arm::Low => (self.fixed_ohm, sensor_ohm),
        };
        RcDivider {
            r_high_ohm,
            r_low_ohm,
            c_pf: self.c_pf,
        }
    }

    /// Tension de sortie idéale (µV) pour une résistance de capteur.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // <= supply_uv
    pub const fn output_uv(&self, sensor_ohm: u32) -> u32 {
        let d = self.at(sensor_ohm);
        let total = d.r_high_ohm as u64 + d.r_low_ohm as u64;
        if total == 0 {
            return 0;
        }
        ((self.supply_uv as u64 * d.r_low_ohm as u64 + total / 2) / total) as u32
    }
}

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
