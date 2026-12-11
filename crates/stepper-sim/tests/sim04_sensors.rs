//! SIM-04: independently check the physical sensor transfer and raw codes.
use hw_ads1115::{Channel, Pga, Ticket};
use hw_as5600::AngleTracker;
use hw_hr8833::Drive;
use hw_ina240::{CurrentSense, Gain};
use hw_ntc::{Arm, NtcTable, Point, SensorDivider, Temperature};
use hw_rc_divider::RcDivider;
use stepper_sim::bridge::{BridgeModel, BusModel, Diodes, PoweredMotor, Source};
use stepper_sim::sensors::physical::{
    BusChannel, CurrentChannel, NtcModel, PhaseVoltage, RcNode, SarAdc, SensorError,
    TemperatureChannel, parent_raw_angle,
};
use stepper_sim::{Load, Parameters};

const ADC: SarAdc = SarAdc {
    bits: 12,
    full_scale_uv: 3_300_000,
};

const DIVIDER: RcDivider = RcDivider {
    r_high_ohm: 47_000,
    r_low_ohm: 10_000,
    c_pf: 100_000,
};

const PHASE: PhaseVoltage = PhaseVoltage {
    divider: DIVIDER,
    pin_min_uv: 0,
    pin_max_uv: 3_300_000,
};

fn ticket(channel: Channel, pga: Pga) -> Ticket {
    Ticket {
        channel,
        seq: 42,
        pga,
    }
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:e} vs {expected:e}"
    );
}

#[test]
fn sar_quantizes_endpoints_and_half_scale() {
    for (input, raw, saturated) in [
        (-1.0, 0, true),
        (0.0, 0, true),
        (825_000.0, 1024, false),
        (1_650_000.0, 2048, false),
        (2_475_000.0, 3071, false),
        (3_300_000.0, 4095, true),
        (4_000_000.0, 4095, true),
    ] {
        let s = ADC.sample(input).unwrap();
        assert_eq!(s.raw, raw);
        assert_eq!(s.saturated, saturated);
        near(
            f64::from(s.microvolts),
            f64::from(raw) * 3_300_000.0 / 4095.0,
            0.5,
        );
    }
    assert_eq!(ADC.sample(f64::NAN), Err(SensorError::Input));
    assert_eq!(
        SarAdc { bits: 17, ..ADC }.sample(0.0),
        Err(SensorError::Configuration)
    );
}

#[test]
fn ina240_signed_current_and_analog_or_adc_saturation() {
    let channel = CurrentChannel {
        sense: CurrentSense::new(Gain::A1, 25_000, 1_650_000),
        min_uv: 50_000,
        max_uv: 3_250_000,
        adc: ADC,
    };
    for current in [-1.5, -0.15, 0.0, 0.15, 1.5] {
        let s = channel.sample(current).unwrap();
        let ideal_uv = 1_650_000.0 + 500_000.0 * current;
        near(f64::from(s.adc.microvolts), ideal_uv, 404.0);
        near(f64::from(s.current.ua), current * 1e6, 810.0);
        assert!(!s.current.saturated);
    }
    for current in [-4.0, 4.0] {
        let s = channel.sample(current).unwrap();
        assert!(s.current.saturated);
        assert!(!s.adc.saturated);
        near(
            f64::from(s.current.ua),
            current.signum() * 3_200_000.0,
            810.0,
        );
    }
    let narrow = CurrentChannel {
        adc: SarAdc {
            full_scale_uv: 2_000_000,
            ..ADC
        },
        ..channel
    };
    let s = narrow.sample(1.5).unwrap();
    assert!(s.adc.saturated && s.current.saturated);
    assert_eq!(s.current.ua, 700_000);
}

#[test]
fn ads_differential_conversion_preserves_ticket_and_sign() {
    for channel in [Channel::Diff01, Channel::Diff23] {
        for voltage in [-5.0, -4.1, 0.0, 4.1, 5.0] {
            let t = ticket(channel, Pga::Fsr1_024);
            let s = PHASE.sample_differential(voltage, t).unwrap();
            assert_eq!(s.conversion.ticket, t);
            assert!(!s.conversion.saturated());
            // Nominal divider 10/57; full-scale code spacing is 31.25 uV.
            let expected = (voltage * 1e6 * 10.0 / 57.0 / 31.25).round();
            near(f64::from(s.conversion.raw), expected, 1.0);
            near(f64::from(s.phase_uv), voltage * 1e6, 95.0);
        }
    }
    for (v, code) in [(-7.0, i16::MIN), (7.0, i16::MAX)] {
        let s = PHASE
            .sample_differential(v, ticket(Channel::Diff01, Pga::Fsr1_024))
            .unwrap();
        assert_eq!(s.conversion.raw, code);
        assert!(s.conversion.saturated());
        let wide = PHASE
            .sample_differential(v, ticket(Channel::Diff01, Pga::Fsr2_048))
            .unwrap();
        assert!(!wide.conversion.saturated());
        near(f64::from(wide.phase_uv), v * 1e6, 185.0);
    }
}

#[test]
fn ads_pin_limits_are_independent_of_differential_range() {
    let t = ticket(Channel::Diff01, Pga::Fsr1_024);
    let a = PHASE.sample_pins(0.8, 0.3, t).unwrap();
    let b = PHASE.sample_pins(2.8, 2.3, t).unwrap();
    assert_eq!(a.conversion.raw, 16_000);
    assert_eq!(a, b);
    assert_eq!(PHASE.sample_pins(3.5, 3.4, t), Err(SensorError::InputRange));
    assert_eq!(
        PHASE.sample_pins(-0.1, 0.0, t),
        Err(SensorError::InputRange)
    );
    assert_eq!(
        PHASE.sample_pins(0.1, 0.0, ticket(Channel::Single0, Pga::Fsr1_024)),
        Err(SensorError::Configuration)
    );
}

#[test]
fn rc_step_and_discharge_match_exact_exponential() {
    let tau = 47_000.0 * 10_000.0 / 57_000.0 * 100e-9;
    let target = 5.0 * 10.0 / 57.0;
    let mut node = RcNode::new(DIVIDER, 0.0).unwrap();
    for index in 1..=5 {
        node.advance(5.0, tau).unwrap();
        near(
            node.output_v(),
            target * (1.0 - (-f64::from(index)).exp()),
            1e-14,
        );
    }
    let initial = node.output_v();
    node.advance(0.0, tau).unwrap();
    near(node.output_v(), initial * (-1.0_f64).exp(), 1e-14);
    let before = node.output_v().to_bits();
    assert_eq!(node.advance(2.0, -1.0), Err(SensorError::Input));
    assert_eq!(node.output_v().to_bits(), before);
    let mut resistive = RcNode::new(RcDivider { c_pf: 0, ..DIVIDER }, 1.0).unwrap();
    resistive.advance(-5.0, tau).unwrap();
    near(resistive.output_v(), -target, 1e-14);
}

#[test]
fn unequal_rc_paths_convert_common_mode_into_differential_signal() {
    let mut pos = RcNode::new(DIVIDER, 0.0).unwrap();
    let mut neg = RcNode::new(
        RcDivider {
            c_pf: 110_000,
            ..DIVIDER
        },
        0.0,
    )
    .unwrap();
    let tau = 47_000.0 * 10_000.0 / 57_000.0 * 100e-9;
    pos.advance(5.0, tau).unwrap();
    neg.advance(5.0, tau).unwrap();
    let expected = 5.0 * 10.0 / 57.0 * ((-1.0_f64 / 1.1).exp() - (-1.0_f64).exp());
    near(pos.output_v() - neg.output_v(), expected, 1e-14);
    let s = PHASE
        .sample_pins(
            pos.output_v(),
            neg.output_v(),
            ticket(Channel::Diff01, Pga::Fsr1_024),
        )
        .unwrap();
    assert!(s.phase_uv > 100_000);
}

#[test]
fn dynamic_bus_sample_follows_regeneration_not_nominal_supply() {
    let mut p = Parameters::experimental();
    p.copper_temp_coefficient = 0.0;
    let mut m = PoweredMotor::new(
        p,
        0.0,
        BridgeModel {
            drive_resistance_ohm: 0.2,
            brake_resistance_ohm: 0.15,
            diodes: Diodes {
                forward_drop_v: 0.5,
            },
        },
        BusModel {
            capacitance_f: 0.001,
            initial_voltage_v: 4.1,
            source: Source::Isolated,
        },
    )
    .unwrap();
    let channel = BusChannel {
        divider: DIVIDER,
        adc: ADC,
    };
    m.step_static(Drive::Forward, Drive::Brake, Load::default(), 0.001)
        .unwrap();
    let before = m.observe();
    let b = channel.sample(before.bus_voltage_v).unwrap();
    m.step_static(Drive::Coast, Drive::Brake, Load::default(), 0.001)
        .unwrap();
    let after = m.observe();
    let a = channel.sample(after.bus_voltage_v).unwrap();
    assert!(a.bus_uv > b.bus_uv);
    assert!(a.bus_uv < 4_100_000);
    for (s, v) in [(b, before.bus_voltage_v), (a, after.bus_voltage_v)] {
        assert!(!s.adc.saturated);
        near(f64::from(s.bus_uv), v * 1e6, 2310.0);
    }
}

#[test]
fn ntc_beta_and_table_conversion_with_rail_faults() {
    // Independent rounded beta-3950 reference points, not a measured table.
    let points = [
        Point {
            ohm: 33_621,
            centi_c: 0,
        },
        Point {
            ohm: 10_000,
            centi_c: 2500,
        },
        Point {
            ohm: 3588,
            centi_c: 5000,
        },
        Point {
            ohm: 1270,
            centi_c: 8000,
        },
    ];
    let model = NtcModel {
        r25_ohm: 10_000,
        beta_k: 3950,
    };
    assert_eq!(model.resistance(25.0).unwrap(), 10_000);
    assert_eq!(model.resistance(50.0).unwrap(), 3588);
    assert_eq!(model.resistance(-273.15), Err(SensorError::Input));
    for arm in [Arm::High, Arm::Low] {
        let channel = TemperatureChannel {
            model,
            divider: SensorDivider {
                sensor_arm: arm,
                fixed_ohm: 10_000,
                supply_uv: 3_300_000,
                c_pf: 0,
            },
            adc: ADC,
            table: NtcTable::new(&points).unwrap(),
        };
        let s = channel.sample(25.0).unwrap();
        assert_eq!(s.adc.raw, 2048);
        let Temperature::Centi(t) = s.temperature.unwrap() else {
            panic!("expected temperature in range");
        };
        assert!((t - 2500).abs() <= 3);
        assert!(channel.sample_resistance(0).unwrap().temperature.is_err());
        assert!(
            channel
                .sample_resistance(u32::MAX)
                .unwrap()
                .temperature
                .is_err()
        );
        assert_eq!(
            channel.sample_resistance(500).unwrap().temperature,
            Ok(Temperature::AboveRange)
        );
        assert_eq!(
            channel.sample_resistance(100_000).unwrap().temperature,
            Ok(Temperature::BelowRange)
        );
    }
}

#[test]
fn parent_encoder_wrap_and_tracking_use_shared_contract() {
    let turn = std::f64::consts::TAU;
    let angle = |code: f64| (code + 0.25) * turn / 4096.0;
    assert_eq!(parent_raw_angle(0.0).unwrap(), 0);
    assert_eq!(parent_raw_angle(1e-18).unwrap(), 0);
    assert_eq!(parent_raw_angle(-1e-18).unwrap(), 4095);
    assert_eq!(parent_raw_angle(turn).unwrap(), 0);
    assert_eq!(parent_raw_angle(angle(-1.0)).unwrap(), 4095);
    assert_eq!(parent_raw_angle(std::f64::consts::PI).unwrap(), 2048);
    let mut tracker = AngleTracker::new(32);
    for (code, position) in [
        (4094.0, 4094),
        (4095.0, 4095),
        (4096.0, 4096),
        (4098.0, 4098),
        (4095.0, 4095),
    ] {
        let s = tracker.update(parent_raw_angle(angle(code)).unwrap());
        assert_eq!(s.position, Some(position));
        assert!(s.plausible);
    }
    let bad = tracker.update(parent_raw_angle(angle(6143.0)).unwrap());
    assert!(!bad.plausible);
    assert_eq!(bad.position, None);
    assert_eq!(tracker.update(2048).position, None);
}
