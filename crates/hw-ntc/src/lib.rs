//! Pont de mesure à thermistance NTC.
//!
//! Composant passif, sans crate existante adaptée (les exemples embarqués
//! calculent le modèle Beta en flottant avec `libm`). Cette crate fait la
//! chaîne en **entier** :
//!
//! 1. tension de sortie du pont (µV) → résistance NTC, par le
//!    [`SensorDivider`] de `hw-rc-divider` (la NTC est un bras du diviseur) ;
//! 2. [`NtcTable::temperature`] : résistance → température en centièmes de °C,
//!    par interpolation linéaire sur une table.
//!
//! [`temperature_from_output`] enchaîne les deux. [`SensorDivider::at`] donne
//! le diviseur au point de fonctionnement : la constante de temps d'un
//! condensateur de filtrage varie avec la température.
//!
//! Aucune thermistance ni montage n'est codé : la courbe (table relevée ou
//! issue de la fiche) et le pont (bras de la NTC, polarisation, alimentation,
//! condensateur) sont fournis par l'intégration. Avec la fonctionnalité `beta`,
//! [`beta::fill_table`] génère une table à partir de R25 et B.
//!
//! Une lecture hors plage (circuit ouvert, court-circuit, hors table) est
//! signalée : c'est à l'appelant de la traiter comme un défaut.

#![no_std]

pub use hw_rc_divider::{Arm, RcDivider, SensorDivider};

/// Point d'une courbe résistance → température.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Point {
    /// Résistance, en Ω.
    pub ohm: u32,
    /// Température, en centièmes de °C.
    pub centi_c: i32,
}

/// Courbe d'une thermistance : résistances **strictement décroissantes** et
/// températures strictement croissantes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NtcTable<'a> {
    points: &'a [Point],
}

/// Résultat d'une conversion de température.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Temperature {
    /// Dans la table, en centièmes de °C.
    Centi(i32),
    /// Plus froid que le premier point de la table.
    BelowRange,
    /// Plus chaud que le dernier point de la table.
    AboveRange,
}

impl<'a> NtcTable<'a> {
    /// Construit une table après vérification de sa monotonie ; `None` si elle
    /// compte moins de deux points ou n'est pas strictement monotone.
    #[must_use]
    pub const fn new(points: &'a [Point]) -> Option<Self> {
        if points.len() < 2 {
            return None;
        }
        let mut i = 1;
        while i < points.len() {
            if points[i].ohm >= points[i - 1].ohm || points[i].centi_c <= points[i - 1].centi_c {
                return None;
            }
            i += 1;
        }
        Some(Self { points })
    }

    /// Points de la table.
    #[must_use]
    pub const fn points(&self) -> &'a [Point] {
        self.points
    }

    /// Température pour une résistance `ohm`.
    #[must_use]
    pub fn temperature(&self, ohm: u32) -> Temperature {
        let p = self.points;
        if ohm > p[0].ohm {
            return Temperature::BelowRange;
        }
        if ohm < p[p.len() - 1].ohm {
            return Temperature::AboveRange;
        }
        // Premier point dont la résistance est <= ohm (table décroissante).
        let i = p.partition_point(|q| q.ohm > ohm);
        if p[i].ohm == ohm {
            return Temperature::Centi(p[i].centi_c);
        }
        let (hi, lo) = (p[i - 1], p[i]);
        let span_r = i64::from(hi.ohm - lo.ohm);
        let span_t = i64::from(lo.centi_c) - i64::from(hi.centi_c);
        let num = i64::from(hi.ohm - ohm) * span_t;
        #[allow(clippy::cast_possible_truncation)]
        Temperature::Centi(hi.centi_c + ((num + span_r / 2) / span_r) as i32)
    }
}

/// La sortie du pont est aux rails : NTC ouverte ou en court-circuit (ou
/// câblage défaillant). Aucune température n'est déductible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RailFault;

/// Température correspondant à la tension de sortie `output_uv` du pont.
///
/// # Errors
///
/// [`RailFault`] si la sortie est aux rails.
pub fn temperature_from_output(
    bridge: &SensorDivider,
    table: &NtcTable<'_>,
    output_uv: u32,
) -> Result<Temperature, RailFault> {
    bridge
        .sensor_ohm(output_uv)
        .map(|ohm| table.temperature(ohm))
        .ok_or(RailFault)
}

/// Génération de tables à partir du modèle Beta (flottants, `libm`).
#[cfg(feature = "beta")]
pub mod beta {
    use super::Point;

    /// Résistance (Ω) d'une NTC `r25_ohm` / `beta_k` à `centi_c`.
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn resistance_ohm(r25_ohm: u32, beta_k: u32, centi_c: i32) -> u32 {
        let t = f64::from(centi_c) / 100.0 + 273.15;
        let r = f64::from(r25_ohm) * libm::exp(f64::from(beta_k) * (1.0 / t - 1.0 / 298.15));
        libm::round(r) as u32
    }

    /// Remplit `points` à partir de `start_centi_c` par pas de `step_centi_c`.
    pub fn fill_table(
        points: &mut [Point],
        r25_ohm: u32,
        beta_k: u32,
        start_centi_c: i32,
        step_centi_c: i32,
    ) {
        let mut t = start_centi_c;
        for p in points {
            *p = Point {
                ohm: resistance_ohm(r25_ohm, beta_k, t),
                centi_c: t,
            };
            t += step_centi_c;
        }
    }
}
