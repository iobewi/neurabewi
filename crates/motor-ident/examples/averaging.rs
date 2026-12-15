//! R-01/R-02: nominal plateau acquisition audit, not a resistance estimator.

use hw_hr8833::{Decay, Direction, Duty, Excitation};
use motor_ident::acquisition::NOMINAL_SWEEP;
use motor_ident::averaging::Binned;
use motor_ident::replay::{Limits, SimSource};
use neurabewi_lab::profile::BenchProfile;
use std::io::{self, Write};
use stepper_sim::bench::{ChildCommand, ElectricalSegment};

const SETTLE: usize = 4_000;
const MEASURE: usize = 2_000;
const PERIOD_NS: u64 = 50_000;

#[derive(Default)]
struct Reference {
    time_s: f64,
    current_as: f64,
    voltage_vs: f64,
}

impl Reference {
    fn add(&mut self, segments: &[ElectricalSegment], phase: usize) {
        for s in segments {
            self.time_s += s.duration_s;
            self.current_as += s.duration_s * s.current_a[0][phase].midpoint(s.current_a[1][phase]);
            self.voltage_vs += s.duration_s * s.voltage_v[phase][0].midpoint(s.voltage_v[phase][1]);
        }
    }
}

fn run_plateau(
    phase: usize,
    direction: Direction,
    sweep: bool,
    out: &mut impl Write,
) -> Result<(), Box<dyn std::error::Error>> {
    let profile = BenchProfile::default();
    if u64::from(profile.period_ns) != PERIOD_NS {
        return Err("unexpected nominal period".into());
    }
    let limits = Limits {
        duration_ns: 300_000_000,
        ..Limits::default()
    };
    let mut source = SimSource::new(&profile, limits)?;
    let active = Excitation::Pwm {
        direction,
        decay: Decay::Slow,
        duty: Duty(13_107),
    };
    let command = if phase == 0 {
        ChildCommand {
            a: active,
            b: Excitation::Coast,
        }
    } else {
        ChildCommand {
            a: Excitation::Coast,
            b: active,
        }
    };
    let fixed = [
        u64::from(profile.current_a_offset_ns),
        u64::from(profile.current_b_offset_ns),
    ];
    let begin = u64::try_from(SETTLE)? * PERIOD_NS;
    let end = u64::try_from(SETTLE + MEASURE)? * PERIOD_NS;
    let mut currents = Binned::<10>::default();
    let mut fixed_current = Binned::<1>::default();
    let mut voltage = Binned::<1>::default();
    let mut reference = Reference::default();
    for cycle in 0..SETTLE + MEASURE {
        let mut offsets = fixed;
        let (bin, offset) = NOMINAL_SWEEP.at(cycle).ok_or("empty sweep")?;
        if sweep {
            offsets[phase] = offset;
        }
        source.set_current_offsets(offsets)?;
        let (record, segments) = source.advance_audited(command)?;
        if cycle < SETTLE {
            continue;
        }
        reference.add(&segments, phase);
        let reading = record.frame.sar.current[phase];
        let aperture = record.start_ns + offsets[phase];
        let point = |s: stepper_sim::sensors::physical::RawSarSample| {
            (!s.saturated).then_some(i32::from(s.raw))
        };
        if sweep {
            currents.push(
                bin,
                reading,
                aperture..aperture + 1_001,
                record.frame.sar.now,
                point,
            )?;
        } else {
            fixed_current.push(
                0,
                reading,
                aperture..aperture + 1_001,
                record.frame.sar.now,
                point,
            )?;
        }
        voltage.push(
            0,
            record.frame.phase[phase],
            begin..end,
            record.frame.sar.now,
            |s| (!s.saturated()).then_some(i32::from(s.raw)),
        )?;
    }
    let i_code = if sweep {
        currents.mean()
    } else {
        fixed_current.mean()
    };
    let u_code = voltage.mean();
    let max = f64::from(u16::MAX >> (16 - profile.adc_bits));
    let zero = f64::from(profile.ina_vref_uv) * max / f64::from(profile.adc_full_scale_uv);
    let i_scale = f64::from(profile.ina_gain) * f64::from(profile.shunt_uohm) * max
        / f64::from(profile.adc_full_scale_uv);
    let divider = f64::from(profile.phase_low_ohm)
        / (f64::from(profile.phase_low_ohm) + f64::from(profile.phase_high_ohm));
    let u_scale = 1e6 * divider * 32_768.0 / f64::from(profile.ads_pga_uv);
    let true_i = reference.current_as / reference.time_s;
    let true_u = reference.voltage_vs / reference.time_s;
    let i_ref = true_i * i_scale;
    let u_ref = true_u * u_scale;
    let i_error = i_code.map(|v| ((v - zero) / i_ref - 1.0).abs());
    let u_error = u_code.map(|v| (v / u_ref - 1.0).abs());
    let passed_i = i_ref.abs() >= 10.0 && i_error.is_some_and(|v| v <= 0.01);
    let passed_u = u_ref.abs() >= 10.0 && u_error.is_some_and(|v| v <= 0.01);
    let counts = if sweep {
        format!("{:?}", currents.counts())
    } else {
        format!("{:?}", fixed_current.counts())
    };
    writeln!(
        out,
        "{phase},{direction:?},{sweep},{i_code:?},{u_code:?},{i_ref},{u_ref},{i_error:?},{u_error:?},{passed_i},{passed_u},\"{counts}\",{},{}",
        voltage.counts()[0],
        reference.time_s
    )?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(
        out,
        "phase,direction,sweep,current_code,voltage_code,reference_centered_i_code,reference_u_code,relative_i_error,relative_u_error,pass_i,pass_u,current_counts,voltage_count,reference_seconds"
    )?;
    for phase in 0..2 {
        for direction in [Direction::Forward, Direction::Reverse] {
            for sweep in [false, true] {
                run_plateau(phase, direction, sweep, &mut out)?;
            }
        }
    }
    out.flush()?;
    Ok(())
}
