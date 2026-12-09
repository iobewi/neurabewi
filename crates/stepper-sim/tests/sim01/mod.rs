//! Outillage commun de la campagne SIM-01 (qualification analytique sur hôte).
//!
//! Les valeurs attendues sont calculées ici à partir des équations physiques
//! (circuit RL, loi de couple, force contre-électromotrice), jamais en appelant
//! le code testé : seuls `Motor::new`, `Motor::step` et `Motor::observe` sont
//! utilisés, comme une boîte noire.

#![allow(dead_code)]

use hw_stepper::{PhaseWinding, StepperMotor, Winding};
use std::fmt::Write as _;
use std::path::PathBuf;
use stepper_sim::hardware::{self, Environment};
use stepper_sim::{Drive, Load, Motor};

/// Pas d'intégration rejoués (étape 3 du mandat) : 10 µs, 5 µs, 2,5 µs.
pub const STEPS_S: [f64; 3] = [10e-6, 5e-6, 2.5e-6];

/// Période d'appel de `Motor::step`, multiple exact des trois pas.
pub const SAMPLE_S: f64 = 100e-6;

/// Tolérance relative initiale imposée par le mandat.
pub const REL_TOL: f64 = 1e-3;

/// Tolérance absolue sur un courant, près de zéro : 1 µA, soit environ
/// 1/1600 du pas de quantification de la chaîne INA240A1 + ADC 12 bits
/// (1,61 mA) et plus de six ordres de grandeur sous les courants testés.
pub const ABS_TOL_A: f64 = 1e-6;

/// Tolérance absolue sur un couple, près de zéro : 1 µN·m, soit environ
/// 3·10⁻⁶ du couple crête le plus faible testé.
pub const ABS_TOL_NM: f64 = 1e-6;

/// Moteur décrit par `hw_stepper`, avec sa constante de couple (non portée par
/// `StepperMotor`, fournie par l'environnement d'expérience).
#[derive(Clone, Copy, Debug)]
pub struct Case {
    pub name: &'static str,
    pub spec: StepperMotor,
    pub torque_constant: f64,
}

const fn spec(r_mohm: u32, l_uh: u32, i_ma: u32, inertia_g_cm2: u32) -> StepperMotor {
    StepperMotor {
        winding: Winding::Bipolar,
        phases: 2,
        steps_per_rev: 200,
        phase: PhaseWinding {
            resistance_mohm: r_mohm,
            inductance_uh: l_uh,
            rated_current_ma: i_ma,
        },
        rated_voltage_mv: None,
        holding_torque_mnm: None,
        // Couple de détente nul : SIM-01 isole le couple électromagnétique.
        detent_torque_mnm: Some(0),
        rotor_inertia_g_cm2: Some(inertia_g_cm2),
        frame: None,
    }
}

/// Quatre descriptions couvrant R, L, τ = L/R et Kt sur plus d'une décade.
pub const CASES: [Case; 4] = [
    // NEMA17 du banc, valeurs annoncées (2,7 Ω, 4,7 mH, 1,5 A).
    Case {
        name: "nema17-annonce",
        spec: spec(2_700, 4_700, 1_500, 54),
        torque_constant: 0.18,
    },
    Case {
        name: "basse-impedance",
        spec: spec(1_100, 2_200, 2_500, 80),
        torque_constant: 0.12,
    },
    Case {
        name: "haute-impedance",
        spec: spec(8_000, 15_000, 600, 35),
        torque_constant: 0.35,
    },
    Case {
        name: "tau-court",
        spec: spec(900, 450, 3_000, 20),
        torque_constant: 0.08,
    },
];

impl Case {
    /// Résistance de phase en Ω, depuis la description matérielle.
    pub fn r(&self) -> f64 {
        f64::from(self.spec.phase.resistance_mohm) / 1e3
    }
    /// Inductance de phase en H.
    pub fn l(&self) -> f64 {
        f64::from(self.spec.phase.inductance_uh) / 1e6
    }
    /// Constante de temps électrique L/R en s.
    pub fn tau(&self) -> f64 {
        self.l() / self.r()
    }
    /// Tension d'alimentation choisie pour que la pleine commande donne le
    /// courant nominal en régime établi : `Vs = R × I_nominal`.
    pub fn supply_v(&self) -> f64 {
        self.r() * f64::from(self.spec.phase.rated_current_ma) / 1e3
    }
    /// Paires de pôles (cycles électriques par tour), depuis `hw_stepper`.
    pub fn pole_pairs(&self) -> f64 {
        f64::from(self.spec.electrical_cycles_per_rev())
    }
    /// Inertie du rotor seul en kg·m².
    pub fn rotor_inertia(&self) -> f64 {
        f64::from(self.spec.rotor_inertia_g_cm2.unwrap()) * 1e-7
    }
}

/// Environnement d'expérience : coefficient thermique du cuivre nul (R constante),
/// frottement visqueux nul, pas d'intégration `h`, inertie additionnelle.
pub fn env(case: &Case, h: f64, extra_inertia: f64) -> Environment {
    Environment {
        supply_v: case.supply_v(),
        extra_inertia_kg_m2: extra_inertia,
        torque_constant: case.torque_constant,
        viscous_nm_s: 0.0,
        ambient_c: 25.0,
        thermal_capacity_j_k: 25.0,
        thermal_resistance_k_w: 8.0,
        copper_temp_coefficient: 0.0,
        max_substep_s: h,
    }
}

/// Moteur simulé construit depuis la description `hw_stepper`.
pub fn motor(case: &Case, h: f64, extra_inertia: f64, angle_rad: f64) -> Motor {
    let p =
        hardware::parameters(&case.spec, &env(case, h, extra_inertia)).expect("paramètres valides");
    Motor::new(p, angle_rad).expect("moteur valide")
}

/// Tension moyenne d'une commande Q15 (définition du contrat `Drive`).
pub fn q15_volts(command: i16, supply: f64) -> f64 {
    f64::from(command) / 32768.0 * supply
}

/// Avance de `n` périodes d'échantillonnage à commande et charge constantes.
pub fn run(m: &mut Motor, drive: Drive, load: Load, n: usize) {
    for _ in 0..n {
        m.step(drive, load, SAMPLE_S).expect("pas valide");
    }
}

/// Une comparaison attendu / obtenu.
#[derive(Clone, Debug)]
pub struct Row {
    pub experiment: &'static str,
    pub case: String,
    pub h_us: f64,
    pub quantity: String,
    pub expected: f64,
    pub obtained: f64,
    pub abs_tol: f64,
}

impl Row {
    pub fn abs_err(&self) -> f64 {
        (self.obtained - self.expected).abs()
    }
    /// Erreur relative ; non définie (0) quand l'attendu est nul.
    pub fn rel_err(&self) -> f64 {
        if self.expected == 0.0 {
            0.0
        } else {
            self.abs_err() / self.expected.abs()
        }
    }
    /// Critère : |e| ≤ 0,1 % × |attendu| + tolérance absolue.
    pub fn pass(&self) -> bool {
        self.abs_err() <= REL_TOL * self.expected.abs() + self.abs_tol
    }
}

/// Collecteur de résultats, exporté en CSV.
#[derive(Default)]
pub struct Report {
    pub rows: Vec<Row>,
}

impl Report {
    #[allow(clippy::too_many_arguments)]
    pub fn check(
        &mut self,
        experiment: &'static str,
        case: &str,
        h: f64,
        quantity: impl Into<String>,
        expected: f64,
        obtained: f64,
        abs_tol: f64,
    ) {
        self.rows.push(Row {
            experiment,
            case: case.to_owned(),
            h_us: h * 1e6,
            quantity: quantity.into(),
            expected,
            obtained,
            abs_tol,
        });
    }

    /// Ligne de plus grande erreur relative à la tolérance, par (cas, h).
    pub fn worst(&self) -> Vec<&Row> {
        let mut out: Vec<&Row> = Vec::new();
        for r in &self.rows {
            let key = |x: &Row| {
                (
                    x.case.clone(),
                    x.h_us.to_bits(),
                    x.quantity.split('@').next().unwrap_or("").to_owned(),
                )
            };
            let score = |x: &Row| x.abs_err() / (REL_TOL * x.expected.abs() + x.abs_tol);
            match out.iter_mut().find(|o| key(o) == key(r)) {
                Some(o) if score(r) > score(o) => *o = r,
                Some(_) => {}
                None => out.push(r),
            }
        }
        out
    }

    /// Écrit toutes les lignes et la synthèse des pires cas, puis vérifie.
    pub fn finish(self, file: &str) {
        let dir = out_dir();
        let mut all = String::from(
            "experiment,case,h_us,quantity,expected,obtained,abs_err,rel_err,abs_tol,pass\n",
        );
        for r in &self.rows {
            line(&mut all, r);
        }
        std::fs::write(dir.join(format!("{file}.csv")), all).unwrap();
        let mut worst = String::from(
            "experiment,case,h_us,quantity,expected,obtained,abs_err,rel_err,abs_tol,pass\n",
        );
        for r in self.worst() {
            line(&mut worst, r);
        }
        std::fs::write(dir.join(format!("{file}-worst.csv")), worst).unwrap();
        let failed: Vec<&Row> = self.rows.iter().filter(|r| !r.pass()).collect();
        assert!(
            failed.is_empty(),
            "{} écart(s) hors tolérance sur {} ; premier : {:?}",
            failed.len(),
            self.rows.len(),
            failed.first()
        );
    }
}

fn line(s: &mut String, r: &Row) {
    let _ = writeln!(
        s,
        "{},{},{},{},{:.12e},{:.12e},{:.3e},{:.3e},{:.1e},{}",
        r.experiment,
        r.case,
        r.h_us,
        r.quantity,
        r.expected,
        r.obtained,
        r.abs_err(),
        r.rel_err(),
        r.abs_tol,
        if r.pass() { "PASS" } else { "FAIL" }
    );
}

/// Répertoire des traces : `<target>/tmp/sim01`.
pub fn out_dir() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("sim01");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Écrit une trace temporelle CSV.
pub fn write_trace(file: &str, header: &str, rows: &[Vec<f64>]) {
    let mut s = String::from(header);
    s.push('\n');
    for r in rows {
        let cells: Vec<String> = r.iter().map(|v| format!("{v:.12e}")).collect();
        s.push_str(&cells.join(","));
        s.push('\n');
    }
    std::fs::write(out_dir().join(format!("{file}.csv")), s).unwrap();
}

/// Mesure du couple par la dynamique : T = J × Δω / Δt sur une fenêtre où le
/// couple est constant. Rend (couple, angle au début de fenêtre).
pub fn measure_torque(m: &mut Motor, drive: Drive, inertia: f64, window: usize) -> (f64, f64) {
    let s0 = m.observe();
    run(m, drive, Load::default(), window);
    let s1 = m.observe();
    // Durée nominale de la fenêtre, indépendante de l'horloge simulée.
    #[allow(clippy::cast_precision_loss)]
    let dt = window as f64 * SAMPLE_S;
    (
        inertia * (s1.velocity_rad_s - s0.velocity_rad_s) / dt,
        s0.angle_rad,
    )
}

/// Inertie additionnelle d'un rotor « quasi bloqué » (kg·m²) : la dérive
/// angulaire pendant l'établissement du courant reste sous 10⁻⁶ rad, donc la
/// FCEM sous 10⁻⁶ de la tension appliquée.
pub const QUASI_LOCKED_INERTIA: f64 = 1e3;

/// Résultat d'une mesure de couple statique.
#[derive(Clone, Copy, Debug)]
pub struct TorqueSample {
    /// Couple mesuré par la dynamique, N·m.
    pub torque: f64,
    /// Angle électrique observé au début de la fenêtre, rad.
    pub phi: f64,
    /// Courants observés au début de la fenêtre, A.
    pub i_a: f64,
    pub i_b: f64,
}

/// Établit les courants (30 τ) sous les commandes données, rotor quasi bloqué
/// à l'angle électrique `phi`, puis mesure le couple sur 1 ms.
pub fn torque_at(case: &Case, h: f64, drive: Drive, phi: f64) -> TorqueSample {
    let p = case.pole_pairs();
    let mut m = motor(case, h, QUASI_LOCKED_INERTIA, phi / p);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let settle = (30.0 * case.tau() / SAMPLE_S).ceil() as usize;
    run(&mut m, drive, Load::default(), settle);
    let s = m.observe();
    let inertia = case.rotor_inertia() + QUASI_LOCKED_INERTIA;
    let (torque, angle) = measure_torque(&mut m, drive, inertia, 10);
    TorqueSample {
        torque,
        phi: p * angle,
        i_a: s.current_a,
        i_b: s.current_b,
    }
}

/// Couple électromagnétique attendu d'une machine diphasée à aimant :
/// T = Kt (−iA sin φ + iB cos φ).
pub fn expected_torque(kt: f64, i_a: f64, i_b: f64, phi: f64) -> f64 {
    kt * (-i_a * phi.sin() + i_b * phi.cos())
}

/// Grille d'angles électriques : 24 points sur un tour électrique, plus des
/// valeurs non remarquables.
pub fn phi_grid() -> Vec<f64> {
    let mut g: Vec<f64> = (0..24)
        .map(|k| f64::from(k) * std::f64::consts::TAU / 24.0)
        .collect();
    g.extend([0.1234, 1.0, 2.5, 4.0, 5.9]);
    g
}
