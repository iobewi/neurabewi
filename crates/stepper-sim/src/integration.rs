//! Classical RK4 on the complete coupled plant; all stages share one state.
//! Local scale guard is deliberately conservative, not a global stability proof.
use crate::{Error, IntegratedState, Load, Parameters, electrical, mechanical, position, thermal};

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
    Series { rail_v: f64, resistance_ohm: f64 },
    Open,
}

impl Boundary {
    pub(crate) fn voltage(self, current: f64, emf: f64) -> f64 {
        match self {
            Self::Fixed(v) => v,
            Self::Series {
                rail_v,
                resistance_ohm,
            } => rail_v - resistance_ohm * current,
            Self::Open => emf,
        }
    }

    fn series_resistance(self) -> f64 {
        match self {
            Self::Series { resistance_ohm, .. } => resistance_ohm,
            _ => 0.0,
        }
    }

    fn derivative(self, current: f64, emf: f64, r: f64, l: f64) -> f64 {
        match self {
            Self::Fixed(v) => electrical::derivative(current, v, emf, r, l),
            Self::Series { .. } => {
                electrical::derivative(current, self.voltage(current, emf), emf, r, l)
            }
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
        if !x.iter().all(|v| v.is_finite()) {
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
            (r + self.va.series_resistance().max(self.vb.series_resistance())) / p.inductance_h,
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

/// Shared plant laws for the extended bus state, with stage-local boundaries.
pub(crate) fn plant_derivative(
    p: &Parameters,
    load: Load,
    h: f64,
    boundaries: [Boundary; 2],
    x: Vector,
) -> Result<Vector, Error> {
    Plant {
        p,
        load,
        va: boundaries[0],
        vb: boundaries[1],
        h,
    }
    .derivative(x)
}

fn shifted<const N: usize>(x: [f64; N], k: [f64; N], h: f64) -> [f64; N] {
    std::array::from_fn(|i| x[i] + h * k[i])
}

/// One RK4 kernel for both the original plant and the extended power state.
pub(crate) fn rk4<const N: usize>(
    x: [f64; N],
    h: f64,
    derivative: impl Fn([f64; N]) -> Result<[f64; N], Error>,
) -> Result<[f64; N], Error> {
    let k1 = derivative(x)?;
    let k2 = derivative(shifted(x, k1, h * 0.5))?;
    let k3 = derivative(shifted(x, k2, h * 0.5))?;
    let k4 = derivative(shifted(x, k3, h))?;
    let next =
        std::array::from_fn(|i| x[i] + (h / 6.0) * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]));
    derivative(next)?;
    Ok(next)
}

pub(crate) fn advance(
    p: &Parameters,
    s: IntegratedState,
    load: Load,
    h: f64,
) -> Result<IntegratedState, Error> {
    advance_boundaries(
        p,
        s,
        load,
        h,
        [
            Boundary::Fixed(s.local.voltage_a),
            Boundary::Fixed(s.local.voltage_b),
        ],
    )
}

pub(crate) fn advance_boundaries(
    p: &Parameters,
    s: IntegratedState,
    load: Load,
    h: f64,
    boundaries: [Boundary; 2],
) -> Result<IntegratedState, Error> {
    let x = [
        s.local.current_a,
        s.local.current_b,
        s.local.angle_rad,
        s.local.velocity_rad_s,
        s.local.temperature_c,
    ];
    let next = rk4(x, h, |x| plant_derivative(p, load, h, boundaries, x))?;
    finish_state(p, s, next, boundaries)
}

/// Refresh all observed electrical and mechanical outputs from one accepted state.
pub(crate) fn finish_state(
    p: &Parameters,
    mut s: IntegratedState,
    next: Vector,
    boundaries: [Boundary; 2],
) -> Result<IntegratedState, Error> {
    let [ia, ib, angle, omega, temperature] = next;
    // Keep the RK stages on the same continuous angle coordinate. Rebase
    // only the candidate endpoint, after the RK and finite-state checks.
    let (turns, angle) = position::normalize(s.turns, angle)?;
    s.turns = turns;
    let local = &mut s.local;
    let phi = electrical::angle(angle, p.electrical_cycles_per_rev);
    local.current_a = ia;
    local.current_b = ib;
    local.angle_rad = angle;
    local.velocity_rad_s = omega;
    local.temperature_c = temperature;
    local.torque_nm = electrical::torque(
        p.torque_constant,
        electrical::Currents { a: ia, b: ib },
        phi,
    );
    (local.back_emf_a_v, local.back_emf_b_v) = electrical::back_emf(p.torque_constant, omega, phi);
    local.voltage_a = boundaries[0].voltage(ia, local.back_emf_a_v);
    local.voltage_b = boundaries[1].voltage(ib, local.back_emf_b_v);
    if ![
        local.torque_nm,
        local.back_emf_a_v,
        local.back_emf_b_v,
        local.voltage_a,
        local.voltage_b,
    ]
    .iter()
    .all(|v| v.is_finite())
    {
        return Err(Error::NumericalFailure);
    }
    Ok(s)
}
