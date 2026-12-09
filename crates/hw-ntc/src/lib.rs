//! Pont de mesure à thermistance NTC.
//!
//! Composant passif, sans crate existante adaptée (les exemples embarqués
//! calculent le modèle Beta en flottant avec `libm`). Cette crate fait la
//! chaîne en **entier** :
//!
//! 1. [`Bridge::ntc_ohm`] : tension de sortie du pont (µV) → résistance NTC ;
//! 2. [`NtcTable::temperature`] : résistance → température en centièmes de °C,
//!    par interpolation linéaire sur une table.
//!
//! Aucune thermistance ni montage n'est codé : la courbe (table relevée ou
//! issue de la fiche) et le pont (position, polarisation, alimentation) sont
//! fournis par l'intégration. Avec la fonctionnalité `beta`,
//! [`beta::fill_table`] génère une table à partir de R25 et B.
//!
//! Une lecture hors plage (circuit ouvert, court-circuit, hors table) est
//! signalée : c'est à l'appelant de la traiter comme un défaut.

#![cfg_attr(not(test), no_std)]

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

/// Position de la NTC dans le pont.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    /// NTC entre la sortie et la masse, polarisation vers l'alimentation :
    /// la tension baisse quand la température monte.
    NtcToGround,
    /// NTC entre l'alimentation et la sortie, polarisation vers la masse :
    /// la tension monte avec la température.
    NtcToSupply,
}

/// Pont diviseur NTC + résistance de polarisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bridge {
    /// Montage.
    pub placement: Placement,
    /// Résistance de polarisation, en Ω.
    pub bias_ohm: u32,
    /// Tension d'alimentation du pont, en µV (idéalement celle de référence
    /// de l'ADC, pour une mesure ratiométrique).
    pub supply_uv: u32,
}

impl Bridge {
    /// Résistance NTC pour une tension de sortie `vout_uv` ; `None` si la
    /// tension est aux rails (ouvert ou court-circuit).
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // vérifié <= u32::MAX
    pub const fn ntc_ohm(&self, vout_uv: u32) -> Option<u32> {
        if vout_uv == 0 || vout_uv >= self.supply_uv {
            return None;
        }
        let (v, rest) = (vout_uv as u64, (self.supply_uv - vout_uv) as u64);
        let rb = self.bias_ohm as u64;
        let r = match self.placement {
            Placement::NtcToGround => (rb * v + rest / 2) / rest,
            Placement::NtcToSupply => (rb * rest + v / 2) / v,
        };
        if r > u32::MAX as u64 {
            None
        } else {
            Some(r as u32)
        }
    }

    /// Tension de sortie idéale (µV) pour une résistance NTC.
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // <= supply_uv
    pub const fn vout_uv(&self, ntc_ohm: u32) -> u32 {
        let total = self.bias_ohm as u64 + ntc_ohm as u64;
        let num = match self.placement {
            Placement::NtcToGround => ntc_ohm as u64,
            Placement::NtcToSupply => self.bias_ohm as u64,
        };
        ((self.supply_uv as u64 * num + total / 2) / total) as u32
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Données de test : NTC 10 kΩ à 25 °C, B = 3950 K, −20 à 150 °C par pas
    /// de 5 °C (valeurs Beta arrondies à l'ohm).
    #[allow(clippy::unreadable_literal)] // table générée
    const B3950_10K: [Point; 35] = [
        Point {
            ohm: 105385,
            centi_c: -2000,
        },
        Point {
            ohm: 77898,
            centi_c: -1500,
        },
        Point {
            ohm: 58246,
            centi_c: -1000,
        },
        Point {
            ohm: 44026,
            centi_c: -500,
        },
        Point {
            ohm: 33621,
            centi_c: 0,
        },
        Point {
            ohm: 25925,
            centi_c: 500,
        },
        Point {
            ohm: 20175,
            centi_c: 1000,
        },
        Point {
            ohm: 15837,
            centi_c: 1500,
        },
        Point {
            ohm: 12535,
            centi_c: 2000,
        },
        Point {
            ohm: 10000,
            centi_c: 2500,
        },
        Point {
            ohm: 8037,
            centi_c: 3000,
        },
        Point {
            ohm: 6506,
            centi_c: 3500,
        },
        Point {
            ohm: 5301,
            centi_c: 4000,
        },
        Point {
            ohm: 4348,
            centi_c: 4500,
        },
        Point {
            ohm: 3588,
            centi_c: 5000,
        },
        Point {
            ohm: 2978,
            centi_c: 5500,
        },
        Point {
            ohm: 2486,
            centi_c: 6000,
        },
        Point {
            ohm: 2086,
            centi_c: 6500,
        },
        Point {
            ohm: 1760,
            centi_c: 7000,
        },
        Point {
            ohm: 1492,
            centi_c: 7500,
        },
        Point {
            ohm: 1270,
            centi_c: 8000,
        },
        Point {
            ohm: 1087,
            centi_c: 8500,
        },
        Point {
            ohm: 934,
            centi_c: 9000,
        },
        Point {
            ohm: 805,
            centi_c: 9500,
        },
        Point {
            ohm: 698,
            centi_c: 10000,
        },
        Point {
            ohm: 606,
            centi_c: 10500,
        },
        Point {
            ohm: 529,
            centi_c: 11000,
        },
        Point {
            ohm: 463,
            centi_c: 11500,
        },
        Point {
            ohm: 407,
            centi_c: 12000,
        },
        Point {
            ohm: 359,
            centi_c: 12500,
        },
        Point {
            ohm: 317,
            centi_c: 13000,
        },
        Point {
            ohm: 281,
            centi_c: 13500,
        },
        Point {
            ohm: 250,
            centi_c: 14000,
        },
        Point {
            ohm: 223,
            centi_c: 14500,
        },
        Point {
            ohm: 200,
            centi_c: 15000,
        },
    ];
    const T: NtcTable<'static> = match NtcTable::new(&B3950_10K) {
        Some(t) => t,
        None => panic!("table invalide"),
    };
    /// Données de test : NTC côté masse, 10 kΩ de polarisation, 3,3 V.
    const BRIDGE: Bridge = Bridge {
        placement: Placement::NtcToGround,
        bias_ohm: 10_000,
        supply_uv: 3_300_000,
    };

    #[test]
    fn default_table_is_valid() {
        assert!(NtcTable::new(T.points()).is_some());
        assert!(
            NtcTable::new(&[Point { ohm: 1, centi_c: 0 }, Point { ohm: 2, centi_c: 1 }]).is_none()
        );
    }

    #[test]
    fn exact_and_interpolated() {
        assert_eq!(T.temperature(10_000), Temperature::Centi(2_500));
        // ≈ 27,5 °C ; la valeur Beta exacte de 9 000 Ω est 27,69 °C.
        let Temperature::Centi(c) = T.temperature(9_000) else {
            panic!()
        };
        assert!((2_740..=2_780).contains(&c), "{c}");
    }

    #[test]
    fn out_of_range() {
        assert_eq!(T.temperature(200_000), Temperature::BelowRange);
        assert_eq!(T.temperature(100), Temperature::AboveRange);
    }

    #[test]
    fn bridge_roundtrip() {
        let b = BRIDGE;
        assert_eq!(b.vout_uv(10_000), 1_650_000);
        assert_eq!(b.ntc_ohm(1_650_000), Some(10_000));
        assert_eq!(b.ntc_ohm(0), None);
        assert_eq!(b.ntc_ohm(3_300_000), None);
        let s = Bridge {
            placement: Placement::NtcToSupply,
            ..b
        };
        assert_eq!(s.ntc_ohm(s.vout_uv(4_348)), Some(4_348));
    }

    #[test]
    fn end_to_end_at_45c() {
        let b = BRIDGE;
        let v = b.vout_uv(4_348);
        assert_eq!(
            T.temperature(b.ntc_ohm(v).unwrap()),
            Temperature::Centi(4_500)
        );
    }

    #[cfg(feature = "beta")]
    #[test]
    fn beta_matches_default_table() {
        let mut pts = [Point::default(); 35];
        beta::fill_table(&mut pts, 10_000, 3_950, -2_000, 500);
        assert_eq!(&pts[..], T.points());
    }
}
