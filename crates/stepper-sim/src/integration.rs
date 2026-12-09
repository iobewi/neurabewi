//! Classical RK4 on the complete coupled plant; all stages share one state.
//! Local scale guard is deliberately conservative, not a global stability proof.
use crate::{Error, Load, Parameters, State, electrical, mechanical, thermal};

/// Supported unwrapped angle range for the finite-duration actuator lab.
/// Beyond this range, use a separate turn counter rather than a larger float.
pub(crate) const MAX_ANGLE_RAD: f64 = 1e3;
const MAX_SCALE: f64 = 0.1;

pub(crate) fn static_envelope(p: &Parameters) -> bool {
    let h = p.max_substep_s;
    // Reject unrepresentable intermediate products rather than treating an
    // infinite denominator as a zero rate (or accepting a rounded subnormal).
    let coupling_product = p.inertia_kg_m2 * p.inductance_h;
    let thermal_product = p.thermal_capacity_j_k * p.thermal_resistance_k_w;
    if !coupling_product.is_normal() || !thermal_product.is_normal() {
        return false;
    }
    let coupling = p.torque_constant / coupling_product.sqrt();
    let detent = (4.0 * f64::from(p.electrical_cycles_per_rev) * p.detent_torque_nm
        / p.inertia_kg_m2)
        .sqrt();
    let rates = [
        p.viscous_nm_s / p.inertia_kg_m2,
        coupling,
        detent,
        1.0 / thermal_product,
    ];
    rates
        .iter()
        .all(|rate| (*rate * h).is_finite() && *rate * h <= MAX_SCALE)
}

type Vector = [f64; 5];

/// Fixed terminal voltage or an electrically isolated winding.
#[derive(Clone, Copy)]
pub(crate) enum Boundary {
    Fixed(f64),
    Open,
}

impl Boundary {
    fn voltage(self, emf: f64) -> f64 {
        match self {
            Self::Fixed(v) => v,
            Self::Open => emf,
        }
    }

    fn derivative(self, current: f64, emf: f64, r: f64, l: f64) -> f64 {
        match self {
            Self::Fixed(v) => electrical::derivative(current, v, emf, r, l),
            Self::Open => 0.0,
        }
    }
}

struct Plant<'a> {
    p: &'a Parameters,
    load: Load,
    va: Boundary,
    vb: Boundary,
    h: f64,
}

impl Plant<'_> {
    fn derivative(&self, x: Vector) -> Result<Vector, Error> {
        let [ia, ib, angle, omega, temperature] = x;
        let p = self.p;
        if !x.iter().all(|v| v.is_finite()) || angle.abs() > MAX_ANGLE_RAD {
            return Err(Error::NumericalFailure);
        }
        let r = thermal::resistance(p, temperature);
        if !r.is_finite() || r <= 0.0 {
            return Err(Error::NumericalFailure);
        }
        let cycles = f64::from(p.electrical_cycles_per_rev);
        let current = ia.hypot(ib);
        // Local characteristic rates, including current-dependent magnetic
        // stiffness and the temperature-dependent electrical time constant.
        let rates = [
            r / p.inductance_h,
            cycles * omega.abs(),
            (self.load.gravity_nm / p.inertia_kg_m2).sqrt(),
            (cycles * p.torque_constant * current / p.inertia_kg_m2).sqrt(),
            p.resistance_ohm * p.copper_temp_coefficient * current * current
                / p.thermal_capacity_j_k,
        ];
        if rates
            .iter()
            .any(|rate| !(*rate * self.h).is_finite() || *rate * self.h > MAX_SCALE)
        {
            return Err(Error::UnstableStep);
        }
        let phi = electrical::angle(angle, p.electrical_cycles_per_rev);
        let torque = electrical::torque(
            p.torque_constant,
            electrical::Currents { a: ia, b: ib },
            phi,
        );
        let (ea, eb) = electrical::back_emf(p.torque_constant, omega, phi);
        let dx = [
            self.va.derivative(ia, ea, r, p.inductance_h),
            self.vb.derivative(ib, eb, r, p.inductance_h),
            omega,
            mechanical::acceleration(p, angle, omega, self.load, torque, phi),
            thermal::derivative(p, temperature, r * (ia * ia + ib * ib)),
        ];
        if !dx.iter().all(|v| v.is_finite()) {
            return Err(Error::NumericalFailure);
        }
        Ok(dx)
    }
}

fn shifted(x: Vector, k: Vector, h: f64) -> Vector {
    std::array::from_fn(|i| x[i] + h * k[i])
}

pub(crate) fn advance(p: &Parameters, s: State, load: Load, h: f64) -> Result<State, Error> {
    advance_boundaries(
        p,
        s,
        load,
        h,
        [Boundary::Fixed(s.voltage_a), Boundary::Fixed(s.voltage_b)],
    )
}

pub(crate) fn advance_boundaries(
    p: &Parameters,
    mut s: State,
    load: Load,
    h: f64,
    boundaries: [Boundary; 2],
) -> Result<State, Error> {
    let plant = Plant {
        p,
        load,
        va: boundaries[0],
        vb: boundaries[1],
        h,
    };
    let x = [
        s.current_a,
        s.current_b,
        s.angle_rad,
        s.velocity_rad_s,
        s.temperature_c,
    ];
    let k1 = plant.derivative(x)?;
    let k2 = plant.derivative(shifted(x, k1, h * 0.5))?;
    let k3 = plant.derivative(shifted(x, k2, h * 0.5))?;
    let k4 = plant.derivative(shifted(x, k3, h))?;
    let next: Vector =
        std::array::from_fn(|i| x[i] + (h / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]));
    // Validate the final state as well as the four stage states.
    plant.derivative(next)?;
    let [ia, ib, angle, omega, temperature] = next;
    let phi = electrical::angle(angle, p.electrical_cycles_per_rev);
    s.current_a = ia;
    s.current_b = ib;
    s.angle_rad = angle;
    s.velocity_rad_s = omega;
    s.temperature_c = temperature;
    s.torque_nm = electrical::torque(
        p.torque_constant,
        electrical::Currents { a: ia, b: ib },
        phi,
    );
    (s.back_emf_a_v, s.back_emf_b_v) = electrical::back_emf(p.torque_constant, omega, phi);
    s.voltage_a = boundaries[0].voltage(s.back_emf_a_v);
    s.voltage_b = boundaries[1].voltage(s.back_emf_b_v);
    if ![
        s.torque_nm,
        s.back_emf_a_v,
        s.back_emf_b_v,
        s.voltage_a,
        s.voltage_b,
    ]
    .iter()
    .all(|v| v.is_finite())
    {
        return Err(Error::NumericalFailure);
    }
    Ok(s)
}
