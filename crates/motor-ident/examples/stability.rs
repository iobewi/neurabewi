//! R-03: evaluate raw-domain stabilization without feeding truth to the detector.

use hw_hr8833::{Decay, Direction, Duty, Excitation};
use motor_ident::acquisition::NOMINAL_SWEEP;
use motor_ident::replay::{Limits, SimSource};
use motor_ident::stability::{Accumulator, Criteria, Window, settled};
use neurabewi_lab::profile::BenchProfile;
use std::io::{self, Write};
use stepper_sim::bench::ChildCommand;

const PERIOD: u64 = 50_000;
const CYCLES: usize = 2_000;
const WINDOW_NS: u64 = 100_000_000;
const WINDOWS: u32 = 20;
const CRITERIA: Criteria = Criteria {
    min_current_per_bin: 200,
    min_ads: 40,
    max_inactive_code: 32,
    max_inactive_current: 2.0,
    min_active_current: 10.0,
    min_active_voltage: 10.0,
    max_relative_change: 0.01,
};

#[derive(Default)]
struct Audit {
    voltage_abs_vs: f64,
    emf_abs_vs: f64,
    peak_speed: f64,
    first_current: f64,
    last_current: f64,
}

impl Audit {
    fn ratio(&self, inductance: f64) -> f64 {
        (self.emf_abs_vs + inductance * (self.last_current - self.first_current).abs())
            / self.voltage_abs_vs
    }
}

fn run(
    phase: usize,
    direction: Direction,
    initial_angle: f64,
    out: &mut impl Write,
) -> Result<(), Box<dyn std::error::Error>> {
    let profile = BenchProfile {
        initial_angle_rad: initial_angle,
        ..BenchProfile::default()
    };
    if u64::from(profile.period_ns) != PERIOD {
        return Err("unexpected nominal period".into());
    }
    let zero = f64::from(profile.ina_vref_uv)
        * f64::from(u16::MAX >> (16 - profile.adc_bits))
        / f64::from(profile.adc_full_scale_uv);
    let limits = Limits {
        duration_ns: u64::from(WINDOWS) * WINDOW_NS,
        ..Limits::default()
    };
    let mut source = SimSource::new(&profile, limits)?;
    let active = Excitation::Pwm {
        direction,
        decay: Decay::Slow,
        duty: Duty(13_107),
    };
    let command = if phase == 0 {
        ChildCommand { a: active, b: Excitation::Coast }
    } else {
        ChildCommand { a: Excitation::Coast, b: active }
    };
    let fixed = [
        u64::from(profile.current_a_offset_ns),
        u64::from(profile.current_b_offset_ns),
    ];
    let mut previous: Option<Window> = None;
    let mut previous_safe = false;
    let mut first_accept = true;
    for index in 0..WINDOWS {
        let begin = u64::from(index) * WINDOW_NS;
        let end = begin + WINDOW_NS;
        let mut accumulator = Accumulator::default();
        let mut audit = Audit::default();
        let initial = source.audit_state();
        audit.first_current = [initial.current_a, initial.current_b][phase];
        for cycle in 0..CYCLES {
            let (bin, offset) = NOMINAL_SWEEP.at(cycle).ok_or("empty sweep")?;
            let mut offsets = fixed;
            offsets[phase] = offset;
            source.set_current_offsets(offsets)?;
            let before = source.audit_state();
            let (record, segments) = source.advance_audited(command)?;
            let after = source.audit_state();
            accumulator.push(&record, phase, bin, offset, begin..end, zero)?;
            let e0 = [before.back_emf_a_v, before.back_emf_b_v][phase];
            let e1 = [after.back_emf_a_v, after.back_emf_b_v][phase];
            audit.emf_abs_vs += 50e-6 * e0.abs().midpoint(e1.abs());
            audit.peak_speed = audit.peak_speed.max(before.velocity_rad_s.abs()).max(after.velocity_rad_s.abs());
            audit.last_current = [after.current_a, after.current_b][phase];
            for s in segments {
                audit.voltage_abs_vs += s.duration_s * s.voltage_v[phase][0].midpoint(s.voltage_v[phase][1]);
            }
        }
        // Normalize to absolute signed mean winding voltage, not mean absolute PWM voltage.
        audit.voltage_abs_vs = audit.voltage_abs_vs.abs();
        let ratio = audit.ratio(profile.inductance_h);
        let safe = ratio.is_finite() && ratio <= 0.02;
        let current = accumulator.finish(zero);
        let accepted = settled(previous, current, CRITERIA);
        let first = accepted && first_accept;
        first_accept &= !accepted;
        let correct = !accepted || (safe && previous_safe);
        let (i, u, peak, inactive_i, min_count, ads) = current.map_or(
            (f64::NAN, f64::NAN, -1, f64::NAN, 0, [0; 2]),
            |w| (w.current, w.voltage, w.inactive_peak, w.inactive_current_peak, w.current_min_count, w.ads_counts),
        );
        writeln!(
            out,
            "{phase},{direction:?},{initial_angle},{index},{end},{i},{u},{peak},{inactive_i},{min_count},{},{},{accepted},{first},{ratio},{},{safe},{correct}",
            ads[0], ads[1], audit.peak_speed
        )?;
        previous = current;
        previous_safe = safe;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(
        out,
        "phase,direction,initial_angle,window,end_ns,current_centered,voltage,inactive_peak,inactive_current_peak,min_current_count,ads_active,ads_inactive,accepted,first_accept,reference_contamination,peak_speed,safe,correct"
    )?;
    for angle in [0.0, 0.017] {
        for phase in 0..2 {
            for direction in [Direction::Forward, Direction::Reverse] {
                run(phase, direction, angle, &mut out)?;
            }
        }
    }
    out.flush()?;
    Ok(())
}
