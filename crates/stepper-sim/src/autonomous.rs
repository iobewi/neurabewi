//! Optional two-node motor thermal network, independent of the NTC conversion.

use crate::{Error, Parameters};

/// Additional carcass parameters. The existing winding thermal resistance
/// becomes the copper-to-case resistance when this network is enabled.
#[derive(Clone, Copy, Debug)]
pub struct CaseThermal {
    /// Carcass thermal capacity in J/K.
    pub capacity_j_k: f64,
    /// Carcass-to-ambient thermal resistance in K/W.
    pub resistance_k_w: f64,
}

impl CaseThermal {
    pub(crate) fn valid(self, p: Parameters) -> bool {
        let cw = p.thermal_capacity_j_k;
        let rw = p.thermal_resistance_k_w;
        let cc = self.capacity_j_k;
        let rc = self.resistance_k_w;
        let rates = [1.0 / (cw * rw), 1.0 / (cc * rw), 1.0 / (cc * rc)];
        cc.is_finite()
            && cc > 0.0
            && rc.is_finite()
            && rc > 0.0
            && [cw * rw, cc * rw, cc * rc].iter().all(|v| v.is_normal())
            && (rates.iter().sum::<f64>() * p.max_substep_s).is_finite()
            && rates.iter().sum::<f64>() * p.max_substep_s <= 0.1
    }

    /// Copper heat exchange correction and carcass temperature derivative.
    /// The correction replaces the legacy copper-to-ambient heat loss
    /// with copper-to-case heat exchange; copper Joule heating is unchanged.
    pub(crate) fn derivatives(
        self,
        p: Parameters,
        copper: f64,
        case: f64,
    ) -> Result<(f64, f64), Error> {
        if !case.is_finite() || case <= -273.15 || copper <= -273.15 {
            return Err(Error::NumericalFailure);
        }
        let correction = (case - p.ambient_c) / p.thermal_resistance_k_w / p.thermal_capacity_j_k;
        let case_rate = ((copper - case) / p.thermal_resistance_k_w
            - (case - p.ambient_c) / self.resistance_k_w)
            / self.capacity_j_k;
        if !correction.is_finite() || !case_rate.is_finite() {
            return Err(Error::NumericalFailure);
        }
        Ok((correction, case_rate))
    }
}

/// Nominal electrical values from the documented selected NEMA17 listing.
/// Remaining constants retain the illustrative experimental values.
/// The result is a hypothesis, not a measured motor configuration.
#[must_use]
pub fn nominal_nema17() -> Parameters {
    Parameters {
        resistance_ohm: 2.7,
        inductance_h: 0.0047,
        detent_torque_nm: 0.020,
        ..Parameters::experimental()
    }
}
