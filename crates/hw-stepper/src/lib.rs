//! Description générique d'un moteur pas à pas, en unités entières.
//!
//! Un moteur pas à pas n'a pas de « driver » : cette crate décrit ses
//! caractéristiques (bobinages, nombre de phases et de pas, couple, gabarit) et
//! en dérive les grandeurs utiles à la simulation, aux enveloppes de sécurité
//! et aux conversions de mesure. **Aucune valeur de moteur particulier n'y est
//! codée** : la description est fournie par l'intégration, à partir de la fiche
//! constructeur ou, mieux, des valeurs relevées en qualification.
//!
//! Unités : mV, mA, mΩ, µH, mN·m, g·cm², µm, millidegrés. Pas de flottant.
//!
//! ```
//! use hw_stepper::{PhaseWinding, StepperMotor, Winding};
//!
//! let m = StepperMotor {
//!     winding: Winding::Bipolar,
//!     phases: 2,
//!     steps_per_rev: 200,
//!     phase: PhaseWinding { resistance_mohm: 2_000, inductance_uh: 3_000, rated_current_ma: 1_000 },
//!     rated_voltage_mv: None,
//!     holding_torque_mnm: None,
//!     detent_torque_mnm: None,
//!     rotor_inertia_g_cm2: None,
//!     frame: None,
//! };
//! assert!(m.validate().is_ok());
//! assert_eq!(m.step_angle_mdeg(), 1_800);
//! assert_eq!(m.rated_voltage_mv(), 2_000);
//! ```

#![cfg_attr(not(test), no_std)]

/// Organisation des bobinages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Winding {
    /// Une bobine par phase, alimentée dans les deux sens (pont en H).
    Bipolar,
    /// Bobine à point milieu, chaque moitié alimentée dans un seul sens. Les
    /// valeurs de [`PhaseWinding`] désignent alors **une demi-bobine**.
    Unipolar,
}

/// Caractéristiques électriques d'une phase (identiques pour toutes les phases).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseWinding {
    /// Résistance, en mΩ.
    pub resistance_mohm: u32,
    /// Inductance, en µH.
    pub inductance_uh: u32,
    /// Courant nominal, en mA.
    pub rated_current_ma: u32,
}

/// Gabarit mécanique.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    /// Côté de la bride, en µm (NEMA17 : environ 42 300 µm).
    pub flange_um: u32,
    /// Longueur du corps, en µm.
    pub body_length_um: u32,
    /// Diamètre d'arbre, en µm.
    pub shaft_diameter_um: u32,
    /// Longueur d'arbre utile, en µm.
    pub shaft_length_um: u32,
    /// Arbre sortant des deux côtés.
    pub double_shaft: bool,
}

/// Description d'un moteur pas à pas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StepperMotor {
    /// Organisation des bobinages.
    pub winding: Winding,
    /// Nombre de phases (2 pour la plupart des moteurs hybrides, 3 ou 5 sinon).
    pub phases: u8,
    /// Pas entiers par tour mécanique.
    pub steps_per_rev: u32,
    /// Caractéristiques électriques d'une phase.
    pub phase: PhaseWinding,
    /// Tension nominale par phase annoncée, en mV ; sinon dérivée de R × I.
    pub rated_voltage_mv: Option<u32>,
    /// Couple de maintien, en mN·m.
    pub holding_torque_mnm: Option<u32>,
    /// Couple de détente (sans courant), en mN·m.
    pub detent_torque_mnm: Option<u32>,
    /// Inertie du rotor, en g·cm².
    pub rotor_inertia_g_cm2: Option<u32>,
    /// Gabarit mécanique.
    pub frame: Option<Frame>,
}

/// Incohérence d'une description.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecError {
    /// Aucune phase.
    NoPhase,
    /// Nombre de pas nul ou non multiple de `2 × phases` (un cycle électrique
    /// complet compte `2 × phases` pas entiers).
    InvalidSteps,
    /// Résistance de phase nulle.
    ZeroResistance,
    /// Courant nominal nul.
    ZeroCurrent,
}

impl StepperMotor {
    /// Vérifie la cohérence de la description.
    ///
    /// # Errors
    ///
    /// Première incohérence trouvée.
    pub const fn validate(&self) -> Result<(), SpecError> {
        if self.phases == 0 {
            return Err(SpecError::NoPhase);
        }
        let per_cycle = 2 * self.phases as u32;
        if self.steps_per_rev == 0 || self.steps_per_rev % per_cycle != 0 {
            return Err(SpecError::InvalidSteps);
        }
        if self.phase.resistance_mohm == 0 {
            return Err(SpecError::ZeroResistance);
        }
        if self.phase.rated_current_ma == 0 {
            return Err(SpecError::ZeroCurrent);
        }
        Ok(())
    }

    /// Angle d'un pas entier, en millidegrés (arrondi vers zéro).
    #[must_use]
    pub const fn step_angle_mdeg(&self) -> u32 {
        360_000 / self.steps_per_rev
    }

    /// Angle d'un micro-pas pour `microsteps` micro-pas par pas, en µdeg.
    #[must_use]
    pub const fn microstep_angle_udeg(&self, microsteps: u32) -> u32 {
        360_000_000 / (self.steps_per_rev * microsteps)
    }

    /// Pas entiers par cycle électrique (`2 × phases`).
    #[must_use]
    pub const fn steps_per_electrical_cycle(&self) -> u32 {
        2 * self.phases as u32
    }

    /// Cycles électriques par tour (paires de pôles du rotor pour un hybride
    /// deux phases : 200 pas → 50).
    #[must_use]
    pub const fn electrical_cycles_per_rev(&self) -> u32 {
        self.steps_per_rev / self.steps_per_electrical_cycle()
    }

    /// Tension nominale par phase : valeur annoncée, sinon R × I.
    #[must_use]
    pub const fn rated_voltage_mv(&self) -> u32 {
        match self.rated_voltage_mv {
            Some(v) => v,
            None => clamp_u32(
                self.phase.resistance_mohm as u64 * self.phase.rated_current_ma as u64 / 1_000,
            ),
        }
    }

    /// Courant statique d'une phase (rotor immobile, régime établi) sous
    /// `supply_mv`, avec `series_mohm` de résistance série extérieure (pont,
    /// shunt, câblage). Ignore la force contre-électromotrice.
    #[must_use]
    pub const fn static_current_ma(&self, supply_mv: u32, series_mohm: u32) -> u32 {
        let r = self.phase.resistance_mohm as u64 + series_mohm as u64;
        if r == 0 {
            return u32::MAX;
        }
        // mV × 1000 / mΩ = mA
        clamp_u32(supply_mv as u64 * 1_000 / r)
    }

    /// Tension statique qui fait circuler le courant nominal avec
    /// `series_mohm` en série, en mV.
    #[must_use]
    pub const fn supply_for_rated_current_mv(&self, series_mohm: u32) -> u32 {
        let r = self.phase.resistance_mohm as u64 + series_mohm as u64;
        clamp_u32(self.phase.rated_current_ma as u64 * r / 1_000)
    }

    /// Constante de temps électrique L / R d'une phase, en µs, avec
    /// `series_mohm` en série.
    #[must_use]
    pub const fn time_constant_us(&self, series_mohm: u32) -> u32 {
        let r = self.phase.resistance_mohm as u64 + series_mohm as u64;
        if r == 0 {
            return u32::MAX;
        }
        // µH / mΩ = ms → × 1000 pour des µs
        clamp_u32(self.phase.inductance_uh as u64 * 1_000 / r)
    }

    /// Pertes cuivre d'une phase parcourue par `current_ma`, en mW (I² × R).
    #[must_use]
    pub const fn copper_loss_mw(&self, current_ma: u32) -> u32 {
        let i = current_ma as u64;
        // mA² × mΩ = nW → / 1e6 pour des mW
        clamp_u32(i * i * self.phase.resistance_mohm as u64 / 1_000_000)
    }
}

#[allow(clippy::cast_possible_truncation)] // borné : valeur saturée juste avant
const fn clamp_u32(v: u64) -> u32 {
    if v > u32::MAX as u64 {
        u32::MAX
    } else {
        v as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Données de test : NEMA17 annoncé 4,1 V / 1,5 A / 2,7 Ω / 4,7 mH, et
    /// résistance série du montage décrit dans la documentation (225 + 25 mΩ).
    /// Elles servent uniquement à vérifier les calculs contre les tableaux.
    const M: StepperMotor = StepperMotor {
        winding: Winding::Bipolar,
        phases: 2,
        steps_per_rev: 200,
        phase: PhaseWinding {
            resistance_mohm: 2_700,
            inductance_uh: 4_700,
            rated_current_ma: 1_500,
        },
        rated_voltage_mv: Some(4_100),
        holding_torque_mnm: Some(290),
        detent_torque_mnm: Some(20),
        rotor_inertia_g_cm2: None,
        frame: None,
    };
    const SERIES: u32 = 250;

    #[test]
    fn validation() {
        assert_eq!(M.validate(), Ok(()));
        assert_eq!(
            StepperMotor { phases: 0, ..M }.validate(),
            Err(SpecError::NoPhase)
        );
        assert_eq!(
            StepperMotor {
                steps_per_rev: 202,
                ..M
            }
            .validate(),
            Err(SpecError::InvalidSteps)
        );
        let five = StepperMotor {
            phases: 5,
            steps_per_rev: 500,
            ..M
        };
        assert_eq!(five.validate(), Ok(()));
        assert_eq!(five.step_angle_mdeg(), 720);
    }

    #[test]
    fn angles_and_cycles() {
        assert_eq!(M.step_angle_mdeg(), 1_800);
        assert_eq!(M.microstep_angle_udeg(16), 112_500);
        assert_eq!(M.electrical_cycles_per_rev(), 50);
    }

    #[test]
    fn rated_voltage() {
        assert_eq!(M.rated_voltage_mv(), 4_100);
        assert_eq!(
            StepperMotor {
                rated_voltage_mv: None,
                ..M
            }
            .rated_voltage_mv(),
            4_050
        );
    }

    #[test]
    fn static_currents() {
        assert_eq!(M.static_current_ma(3_300, SERIES), 1_118);
        assert_eq!(M.static_current_ma(3_800, SERIES), 1_288);
        assert_eq!(M.static_current_ma(4_100, SERIES), 1_389);
        assert_eq!(M.static_current_ma(5_000, SERIES), 1_694);
        assert_eq!(M.supply_for_rated_current_mv(SERIES), 4_425);
    }

    #[test]
    fn time_constant_and_losses() {
        assert_eq!(M.time_constant_us(SERIES), 1_593);
        assert_eq!(M.copper_loss_mw(1_500), 6_075);
    }
}
