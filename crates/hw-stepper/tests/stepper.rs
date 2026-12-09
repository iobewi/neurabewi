//! Tests de `hw-stepper` (API publique uniquement).

use hw_stepper::*;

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

/// Descriptions invalides ou extrêmes : aucune panique.
#[test]
fn extremes_do_not_panic() {
    let zero = StepperMotor {
        phases: 0,
        steps_per_rev: 0,
        ..M
    };
    assert_eq!(zero.step_angle_mdeg(), 0);
    assert_eq!(zero.microstep_angle_udeg(0), 0);
    assert_eq!(zero.electrical_cycles_per_rev(), 0);
    let big = StepperMotor {
        phase: PhaseWinding {
            resistance_mohm: u32::MAX,
            inductance_uh: u32::MAX,
            rated_current_ma: u32::MAX,
        },
        ..M
    };
    assert_eq!(big.copper_loss_mw(u32::MAX), u32::MAX);
    assert_eq!(big.supply_for_rated_current_mv(u32::MAX), u32::MAX);
    assert_eq!(M.microstep_angle_udeg(u32::MAX), 0);
}
