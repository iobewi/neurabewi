//! Frozen E1–E5 campaign runner. Secret profiles never enter the estimator.

use motor_ident::electrical::{fit, replay};
use motor_ident::experiment::Protocol;
use motor_ident::measurement::Record;
use motor_ident::noise::Noisy;
use motor_ident::population::{Random, population};
use motor_ident::replay::{Limits, SimSource};
use motor_ident::statistics::{correlation, summarize};
use neurabewi_lab::profile::BenchProfile;
use std::io::{self, Write};
use std::path::Path;
use std::time::Instant;

const SEED: u64 = 0x4E45_5552_4142_4557;
const SIZE: usize = 32;
const THRESHOLD: f64 = 0.05;
const STAGES: [&str; 5] = ["E1", "E2", "E3", "E4", "E5"];

#[derive(Clone, Copy)]
struct Factors {
    r: f64,
    l: f64,
    drive: f64,
    brake: f64,
    source: f64,
    capacitance: f64,
    k: f64,
    inertia: f64,
    detent: f64,
    viscous: f64,
    gravity: f64,
}

impl Factors {
    fn draw(rng: &mut Random) -> Self {
        Self {
            r: rng.factor(0.7, 1.3),
            l: rng.factor(0.5, 1.5),
            drive: rng.factor(0.5, 1.5),
            brake: rng.factor(0.5, 1.5),
            source: rng.factor(0.5, 2.0),
            capacitance: rng.factor(0.5, 2.0),
            k: rng.factor(0.6, 1.4),
            inertia: rng.factor(0.5, 2.0),
            detent: rng.factor(0.25, 2.0),
            viscous: rng.factor(0.25, 2.0),
            gravity: rng.factor(0.0, 2.0),
        }
    }

    fn profile(self, nominal: &BenchProfile, stage: usize) -> BenchProfile {
        let mut p = nominal.clone();
        p.resistance_ohm *= self.r;
        p.inductance_h *= self.l;
        if stage >= 1 {
            p.drive_resistance_ohm *= self.drive;
            p.brake_resistance_ohm *= self.brake;
        }
        if stage >= 2 {
            p.source_resistance_ohm *= self.source;
            p.bus_capacitance_f *= self.capacitance;
        }
        if stage >= 3 {
            p.torque_constant *= self.k;
            p.inertia_kg_m2 *= self.inertia;
            p.detent_torque_nm *= self.detent;
            p.viscous_nm_s *= self.viscous;
            p.gravity_nm *= self.gravity;
        }
        p
    }
}

struct Captures {
    calibration: Vec<Record>,
    validation: Vec<Record>,
}

fn capture(
    hidden: &BenchProfile,
    limits: Limits,
    seed: u64,
    amplitude: u16,
) -> Result<Captures, String> {
    let mut calibration = Noisy::new(SimSource::new(hidden, limits)?, seed, amplitude);
    let mut validation = Noisy::new(SimSource::new(hidden, limits)?, seed + 1, amplitude);
    Ok(Captures {
        calibration: Protocol::Calibration.capture(&mut calibration)?,
        validation: Protocol::Validation.capture(&mut validation)?,
    })
}

struct Prediction {
    r: f64,
    l: f64,
    calibration_mse: f64,
    nominal_mse: f64,
    validation_mse: f64,
    samples: [u64; 6],
}

fn estimate(
    captures: &Captures,
    public: &BenchProfile,
    limits: Limits,
) -> Result<Prediction, String> {
    let r = [0.7, 1.3].map(|v| v * public.resistance_ohm);
    let l = [0.5, 1.5].map(|v| v * public.inductance_h);
    let best = fit(&captures.calibration, public, r, l, limits)
        .map_err(|e| format!("fit: {e}"))?;
    let profile = BenchProfile {
        resistance_ohm: best.resistance_ohm,
        inductance_h: best.inductance_h,
        ..public.clone()
    };
    let nominal = replay(&captures.validation, public, limits)
        .map_err(|e| format!("nominal replay: {e}"))?;
    let fitted = replay(&captures.validation, &profile, limits)
        .map_err(|e| format!("validation replay: {e}"))?;
    if nominal.count != fitted.count
        || fitted.count.contains(&0)
        || best.score.count.contains(&0)
    {
        return Err("incomplete or unequal channel coverage".into());
    }
    Ok(Prediction {
        r: best.resistance_ohm,
        l: best.inductance_h,
        calibration_mse: best.score.mean_lsb_squared()?,
        nominal_mse: nominal.mean_lsb_squared()?,
        validation_mse: fitted.mean_lsb_squared()?,
        samples: fitted.count,
    })
}

fn csv_string(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

#[derive(Default)]
struct Outcomes {
    errors: Vec<(f64, f64)>,
    ratios: Vec<f64>,
    passed: usize,
}

impl Outcomes {
    fn report(&self, out: &mut impl Write, stage: &str) -> io::Result<()> {
        writeln!(
            out,
            "\n## {stage}\n\n- Cas : {SIZE}; estimations exploitables : {}; succès : {}; échecs : {}.",
            self.errors.len(),
            self.passed,
            SIZE - self.passed
        )?;
        let r: Vec<_> = self.errors.iter().map(|(r, _)| r.abs() * 100.0).collect();
        let l: Vec<_> = self.errors.iter().map(|(_, l)| l.abs() * 100.0).collect();
        writeln!(
            out,
            "\n| Métrique | n | Médiane | P95 | Maximum |\n|---|---:|---:|---:|---:|"
        )?;
        for (name, data) in [
            ("Erreur R (%)", &r),
            ("Erreur L (%)", &l),
            ("MSE ajustée / nominale", &self.ratios),
        ] {
            if let Some(s) = summarize(data) {
                writeln!(
                    out,
                    "| {name} | {} | {:.6} | {:.6} | {:.6} |",
                    s.count,
                    s.median,
                    s.p95,
                    s.maximum
                )?;
            } else {
                writeln!(out, "| {name} | 0 | — | — | — |")?;
            }
        }
        writeln!(
            out,
            "\nCorrélation des erreurs signées R/L : {:?}.",
            correlation(&self.errors)
        )
    }
}

fn run(directory: &Path) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(directory)?;
    let mut csv = io::BufWriter::new(std::fs::File::create(directory.join("results.csv"))?);
    let mut report = io::BufWriter::new(std::fs::File::create(directory.join("report.md"))?);
    let mut population_csv =
        io::BufWriter::new(std::fs::File::create(directory.join("population.csv"))?);
    writeln!(
        population_csv,
        "motor,r,l,drive,brake,source,capacitance,k,inertia,detent,viscous,gravity"
    )?;
    let motors = population::<_, SIZE>(SEED, Factors::draw);
    for (index, f) in motors.iter().enumerate() {
        writeln!(
            population_csv,
            "{index},{},{},{},{},{},{},{},{},{},{},{}",
            f.r,
            f.l,
            f.drive,
            f.brake,
            f.source,
            f.capacitance,
            f.k,
            f.inertia,
            f.detent,
            f.viscous,
            f.gravity
        )?;
    }
    population_csv.flush()?;
    writeln!(
        csv,
        "stage,motor,noise_lsb,true_r_ohm,true_l_h,status,estimated_r_ohm,estimated_l_h,signed_r_error,signed_l_error,calibration_mse,nominal_validation_mse,fitted_validation_mse,ina_a_n,ina_b_n,vm_n,ntc_n,ads_a_n,ads_b_n,elapsed_ms,reason"
    )?;
    writeln!(
        report,
        "# Qualification électrique E1–E5\n\nGraine : {SEED:#x}. Seuil par paramètre : 5 %. Les échecs sont inclus dans le dénominateur. Les statistiques d'erreur sont conditionnelles aux estimations exploitables."
    )?;
    let public = BenchProfile::default();
    let limits = Limits::default();
    for (stage, name) in STAGES.into_iter().enumerate() {
        let mut outcomes = Outcomes::default();
        for (index, factors) in motors.iter().enumerate() {
            let hidden = factors.profile(&public, stage);
            let amplitude = if stage == 4 { 2 } else { 0 };
            let seed = 2 * u64::try_from(index)?;
            let start = Instant::now();
            let result = capture(&hidden, limits, seed, amplitude)
                .map_err(|e| format!("capture: {e}"))
                .and_then(|captures| estimate(&captures, &public, limits));
            let elapsed = start.elapsed().as_millis();
            write!(
                csv,
                "{name},{index},{amplitude},{},{},",
                hidden.resistance_ohm,
                hidden.inductance_h
            )?;
            match result {
                Ok(p) => {
                    let er = p.r / hidden.resistance_ohm - 1.0;
                    let el = p.l / hidden.inductance_h - 1.0;
                    let passed = er.abs() <= THRESHOLD
                        && el.abs() <= THRESHOLD
                        && p.validation_mse < p.nominal_mse;
                    outcomes.errors.push((er, el));
                    if p.nominal_mse > 0.0 {
                        outcomes.ratios.push(p.validation_mse / p.nominal_mse);
                    }
                    outcomes.passed += usize::from(passed);
                    let status = if passed { "PASS" } else { "FAIL_CRITERIA" };
                    write!(
                        csv,
                        "{status},{},{},{er},{el},{},{},{}",
                        p.r,
                        p.l,
                        p.calibration_mse,
                        p.nominal_mse,
                        p.validation_mse
                    )?;
                    for n in p.samples {
                        write!(csv, ",{n}")?;
                    }
                    writeln!(csv, ",{elapsed},")?;
                }
                Err(reason) => {
                    write!(csv, "ERROR")?;
                    for _ in 0..13 {
                        write!(csv, ",")?;
                    }
                    writeln!(csv, ",{elapsed},{}", csv_string(&reason))?;
                }
            }
            csv.flush()?;
        }
        outcomes.report(&mut report, name)?;
        report.flush()?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::args_os().nth(1).ok_or("usage: campaign <output-directory>")?;
    run(Path::new(&directory))
}
