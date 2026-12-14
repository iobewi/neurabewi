//! SIM-04: static sensor transfer laws and explicit raw conversions.
//! Scheduling, noise, ADC calibration and thermal contact are not implicit.

use hw_ads1115::{Channel, Conversion, Ticket};
use hw_ina240::{Current, CurrentSense};
use hw_ntc::{NtcTable, RailFault, Temperature};
use hw_rc_divider::{RcDivider, SensorDivider};

/// Invalid configuration or input outside the representable numerical domain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensorError {
    /// Invalid sensor parameters or incompatible channel.
    Configuration,
    /// Nonfinite or unrepresentable physical quantity.
    Input,
    /// Absolute input voltage outside the configured operating interval.
    InputRange,
}

/// Ideal unipolar SAR converter. Full scale is configurable, not a P4 calibration.
#[derive(Clone, Copy, Debug)]
pub struct SarAdc {
    /// Number of bits (1 through 16).
    pub bits: u8,
    /// Upper endpoint of the ideal transfer, in microvolts.
    pub full_scale_uv: u32,
}

/// Converter code with its acquisition clipping flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RawSarSample {
    /// Unsigned converter code.
    pub raw: u16,
    /// SAR endpoint or clipping by the upstream amplifier.
    pub saturated: bool,
}

/// Raw SAR code and reconstructed voltage, with explicit clipping indication.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SarSample {
    /// Unsigned converter code.
    pub raw: u16,
    /// Reconstructed input in microvolts.
    pub microvolts: u32,
    /// Code at either endpoint, or input beyond the converter range.
    pub saturated: bool,
}

impl SarAdc {
    /// Ideal endpoint-inclusive quantization, rounded to the nearest code.
    ///
    /// # Errors
    /// Invalid bit count or full scale, or a nonfinite input.
    pub fn sample(self, uv: f64) -> Result<SarSample, SensorError> {
        Ok(self.reconstruct(self.sample_raw(uv)?))
    }

    pub(crate) fn max_code(self) -> Result<u16, SensorError> {
        if !(1..=16).contains(&self.bits) || self.full_scale_uv == 0 {
            return Err(SensorError::Configuration);
        }
        Ok(u16::MAX >> (16 - self.bits))
    }

    fn sample_raw(self, uv: f64) -> Result<RawSarSample, SensorError> {
        let max = self.max_code()?;
        if !uv.is_finite() {
            return Err(SensorError::Input);
        }
        let scaled = (uv / f64::from(self.full_scale_uv) * f64::from(max))
            .round()
            .clamp(0.0, f64::from(max));
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let raw = scaled as u16;
        Ok(RawSarSample {
            raw,
            saturated: raw == 0 || raw == max,
        })
    }

    fn scaled_voltage(self, raw: u16, max: u16) -> u64 {
        // Numerator of the rounded reconstruction; used directly for limit checks.
        u64::from(raw) * u64::from(self.full_scale_uv) + u64::from(max) / 2
    }

    fn microvolts(self, raw: u16, max: u16) -> u32 {
        u32::try_from(self.scaled_voltage(raw, max) / u64::from(max))
            .expect("ADC voltage fits in its configured full scale")
    }

    fn reconstruct(self, sample: RawSarSample) -> SarSample {
        let max = self
            .max_code()
            .expect("ADC configuration checked during acquisition");
        SarSample {
            raw: sample.raw,
            microvolts: self.microvolts(sample.raw, max),
            saturated: sample.raw == 0 || sample.raw == max,
        }
    }
}

/// One INA240 channel, including its actual analog output limits.
#[derive(Clone, Copy, Debug)]
pub struct CurrentChannel {
    /// Shared integer shunt/gain/reference contract.
    pub sense: CurrentSense,
    /// Lower useful analog output, in microvolts.
    pub min_uv: i32,
    /// Upper useful analog output, in microvolts.
    pub max_uv: i32,
    /// Downstream SAR converter.
    pub adc: SarAdc,
}

/// Current acquisition before temporal scheduling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrentSample {
    /// Raw ADC observation.
    pub adc: SarSample,
    /// Shared reconstructed current, saturated if either stage clips.
    pub current: Current,
}

fn signed_micro(value: f64) -> Result<i32, SensorError> {
    let v = (value * 1e6).round();
    if !v.is_finite() || v < f64::from(i32::MIN) || v > f64::from(i32::MAX) {
        return Err(SensorError::Input);
    }
    #[allow(clippy::cast_possible_truncation)]
    Ok(v as i32)
}

fn valid_divider(d: RcDivider) -> bool {
    d.r_high_ohm > 0 && d.r_low_ohm > 0
}

impl CurrentChannel {
    /// Convert actual phase current through amplifier, output clipping and SAR.
    ///
    /// # Errors
    /// Invalid output range, ADC configuration or unrepresentable input.
    pub fn sample(self, amperes: f64) -> Result<CurrentSample, SensorError> {
        self.reconstruct(self.sample_raw(amperes)?)
    }

    pub(crate) fn sample_raw(self, amperes: f64) -> Result<RawSarSample, SensorError> {
        if self.min_uv < 0 || self.max_uv <= self.min_uv {
            return Err(SensorError::Configuration);
        }
        let output = self.sense.output_uv(signed_micro(amperes)?);
        let clipped = output.clamp(self.min_uv, self.max_uv);
        let mut sample = self.adc.sample_raw(f64::from(clipped))?;
        let max = self.adc.max_code()?;
        let scaled = self.adc.scaled_voltage(sample.raw, max);
        let limit = |uv: i64| u64::try_from(uv).expect("positive voltage limit") * u64::from(max);
        if scaled >= limit(i64::from(i32::MAX) + 1) {
            return Err(SensorError::Input);
        }
        sample.saturated |= output <= self.min_uv
            || output >= self.max_uv
            || scaled < limit(i64::from(self.min_uv) + 1)
            || scaled >= limit(i64::from(self.max_uv));
        Ok(sample)
    }

    pub(crate) fn reconstruct(self, sample: RawSarSample) -> Result<CurrentSample, SensorError> {
        let adc = self.adc.reconstruct(sample);
        let uv = i32::try_from(adc.microvolts).map_err(|_| SensorError::Input)?;
        let mut current = self.sense.measure(uv, self.min_uv, self.max_uv);
        current.saturated = sample.saturated;
        Ok(CurrentSample { adc, current })
    }
}

/// Stateful first-order RC divider for explicitly held input intervals.
/// No sampling clock is owned by this component.
#[derive(Clone, Copy, Debug)]
pub struct RcNode {
    divider: RcDivider,
    output_v: f64,
}

impl RcNode {
    /// Initialize a capacitor at an explicit output voltage.
    ///
    /// # Errors
    /// Invalid divider or nonfinite initial voltage.
    pub fn new(divider: RcDivider, initial_output_v: f64) -> Result<Self, SensorError> {
        if !valid_divider(divider) {
            return Err(SensorError::Configuration);
        }
        if !initial_output_v.is_finite() {
            return Err(SensorError::Input);
        }
        Ok(Self {
            divider,
            output_v: initial_output_v,
        })
    }

    /// Physical divider components used by the virtual circuit.
    #[must_use]
    pub const fn divider(self) -> RcDivider {
        self.divider
    }

    /// Present capacitor voltage, in volts.
    #[must_use]
    pub fn output_v(self) -> f64 {
        self.output_v
    }

    /// Advance under a constant terminal voltage; exact exponential response.
    /// A zero capacitance gives instantaneous resistive division.
    ///
    /// # Errors
    /// Nonfinite voltage, invalid duration or unrepresentable result.
    pub fn advance(&mut self, input_v: f64, dt_s: f64) -> Result<(), SensorError> {
        self.advance_mean(input_v, dt_s).map(|_| ())
    }

    /// Advance the RC node and return its exact mean output over the held interval.
    ///
    /// # Errors
    /// Nonfinite voltage, invalid duration or unrepresentable result.
    pub fn advance_mean(&mut self, input_v: f64, dt_s: f64) -> Result<f64, SensorError> {
        if !input_v.is_finite() || !dt_s.is_finite() || dt_s <= 0.0 {
            return Err(SensorError::Input);
        }
        let high = f64::from(self.divider.r_high_ohm);
        let low = f64::from(self.divider.r_low_ohm);
        let target = input_v * (low / (high + low));
        let tau = high * low / (high + low) * f64::from(self.divider.c_pf) * 1e-12;
        let next = if tau == 0.0 {
            target
        } else {
            self.output_v + (target - self.output_v) * -(-dt_s / tau).exp_m1()
        };
        // Mean of the same exponential. The series avoids cancellation
        // in 1 - (1 - exp(-x))/x for very short intervals.
        let mean = if tau == 0.0 {
            target
        } else {
            let x = dt_s / tau;
            let fraction = if x < 1e-3 {
                x * (0.5 + x * (-1.0 / 6.0 + x * (1.0 / 24.0 - x / 120.0)))
            } else {
                1.0 + (-x).exp_m1() / x
            };
            self.output_v + (target - self.output_v) * fraction
        };
        if !next.is_finite() || !mean.is_finite() {
            return Err(SensorError::Input);
        }
        self.output_v = next;
        Ok(mean)
    }
}

/// Matched nominal divider reconstruction for an ADS1115 phase channel.
#[derive(Clone, Copy, Debug)]
pub struct PhaseVoltage {
    /// Nominal divider used by the firmware for reconstruction.
    pub divider: RcDivider,
    /// Configured lower valid input voltage, in microvolts (per pin).
    pub pin_min_uv: i32,
    /// Configured upper valid input voltage, in microvolts (per pin).
    pub pin_max_uv: i32,
}

/// Signed differential converter result and reconstructed phase voltage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PhaseSample {
    /// Original channel, sequence and PGA remain attached to the raw code.
    pub conversion: Conversion,
    /// Reconstructed differential motor voltage, in microvolts.
    pub phase_uv: i32,
}

impl PhaseVoltage {
    /// Convert two already conditioned pin voltages, not the motor truth.
    /// Each pin is validated independently before differential conversion.
    ///
    /// # Errors
    /// Invalid configuration, nonfinite inputs or pin-range violation.
    pub fn sample_pins(
        self,
        positive_v: f64,
        negative_v: f64,
        ticket: Ticket,
    ) -> Result<PhaseSample, SensorError> {
        self.sample_pins_raw(positive_v, negative_v, ticket)
            .map(|code| self.reconstruct(code))
    }

    pub(crate) fn sample_pins_raw(
        self,
        positive_v: f64,
        negative_v: f64,
        ticket: Ticket,
    ) -> Result<Conversion, SensorError> {
        self.validate_pins(positive_v, negative_v, ticket)?;
        Self::convert((positive_v - negative_v) * 1e6, ticket)
    }

    pub(crate) fn validate_pins(
        self,
        positive_v: f64,
        negative_v: f64,
        ticket: Ticket,
    ) -> Result<(), SensorError> {
        if !valid_divider(self.divider)
            || self.pin_min_uv >= self.pin_max_uv
            || !matches!(ticket.channel, Channel::Diff01 | Channel::Diff23)
        {
            return Err(SensorError::Configuration);
        }
        for pin in [positive_v, negative_v] {
            if !pin.is_finite() {
                return Err(SensorError::Input);
            }
            let uv = pin * 1e6;
            if uv < f64::from(self.pin_min_uv) || uv > f64::from(self.pin_max_uv) {
                return Err(SensorError::InputRange);
            }
        }
        Ok(())
    }

    /// Convert a differential terminal voltage using matched, settled dividers.
    /// This path cannot establish pin common-mode validity. No RC transient or
    /// ADS conversion-window averaging is implied.
    ///
    /// # Errors
    /// Invalid divider/channel or unrepresentable voltage.
    pub fn sample_differential(
        self,
        volts: f64,
        ticket: Ticket,
    ) -> Result<PhaseSample, SensorError> {
        if !valid_divider(self.divider)
            || !matches!(ticket.channel, Channel::Diff01 | Channel::Diff23)
        {
            return Err(SensorError::Configuration);
        }
        let divided = self.divider.divided_uv(signed_micro(volts)?);
        Self::convert(f64::from(divided), ticket).map(|code| self.reconstruct(code))
    }

    fn convert(uv: f64, ticket: Ticket) -> Result<Conversion, SensorError> {
        if !uv.is_finite() {
            return Err(SensorError::Input);
        }
        let code = (uv / f64::from(ticket.pga.full_scale_uv()) * 32768.0)
            .round()
            .clamp(-32768.0, 32767.0);
        #[allow(clippy::cast_possible_truncation)]
        let raw = code as i16;
        Ok(Conversion { ticket, raw })
    }

    pub(crate) fn reconstruct(self, conversion: Conversion) -> PhaseSample {
        PhaseSample {
            conversion,
            phase_uv: self.divider.input_uv(conversion.microvolts()),
        }
    }
}

/// Bus divider and SAR conversion. The actual bus, not the nominal supply,
/// is passed by the powered plant adapter.
#[derive(Clone, Copy, Debug)]
pub struct BusChannel {
    /// Voltage divider.
    pub divider: RcDivider,
    /// SAR converter.
    pub adc: SarAdc,
}

/// Bus voltage sample after quantization.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BusSample {
    /// Raw ADC observation and clipping flag.
    pub adc: SarSample,
    /// Reconstructed bus voltage in microvolts.
    pub bus_uv: i32,
}

impl BusChannel {
    /// Sample the actual dynamic bus of the powered motor (settled divider).
    ///
    /// # Errors
    /// Invalid divider, ADC or unrepresentable input.
    pub fn sample(self, bus_voltage_v: f64) -> Result<BusSample, SensorError> {
        self.reconstruct(self.sample_raw(bus_voltage_v)?)
    }

    pub(crate) fn sample_raw(self, bus_voltage_v: f64) -> Result<RawSarSample, SensorError> {
        if !valid_divider(self.divider) {
            return Err(SensorError::Configuration);
        }
        let uv = self.divider.divided_uv(signed_micro(bus_voltage_v)?);
        let sample = self.adc.sample_raw(f64::from(uv))?;
        let max = self.adc.max_code()?;
        if self.adc.scaled_voltage(sample.raw, max) >= (1_u64 << 31) * u64::from(max) {
            return Err(SensorError::Input);
        }
        Ok(sample)
    }

    pub(crate) fn reconstruct(self, sample: RawSarSample) -> Result<BusSample, SensorError> {
        let adc = self.adc.reconstruct(sample);
        let reconstructed = i32::try_from(adc.microvolts).map_err(|_| SensorError::Input)?;
        Ok(BusSample {
            adc,
            bus_uv: self.divider.input_uv(reconstructed),
        })
    }
}

/// Physical NTC beta law, separate from the firmware calibration table.
#[derive(Clone, Copy, Debug)]
pub struct NtcModel {
    /// Resistance at 25 °C.
    pub r25_ohm: u32,
    /// Beta coefficient in kelvin.
    pub beta_k: u32,
}

impl NtcModel {
    /// Convert a supplied surface temperature, not winding temperature.
    ///
    /// # Errors
    /// Invalid coefficients or temperature/resistance outside numerical range.
    pub fn resistance(self, surface_c: f64) -> Result<u32, SensorError> {
        if self.r25_ohm == 0 || self.beta_k == 0 {
            return Err(SensorError::Configuration);
        }
        let kelvin = surface_c + 273.15;
        if !kelvin.is_finite() || kelvin <= 0.0 {
            return Err(SensorError::Input);
        }
        let ohm = (f64::from(self.r25_ohm)
            * (f64::from(self.beta_k) * (1.0 / kelvin - 1.0 / 298.15)).exp())
        .round();
        if !ohm.is_finite() || ohm < 1.0 || ohm > f64::from(u32::MAX) {
            return Err(SensorError::Input);
        }
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        Ok(ohm as u32)
    }
}

/// NTC bridge and ADC. The caller supplies the physical sensor temperature
/// (or a resistance for fault injection); contact/lag is not assumed.
#[derive(Clone, Copy, Debug)]
pub struct TemperatureChannel<'a> {
    /// Physical thermistor.
    pub model: NtcModel,
    /// Shared resistive bridge.
    pub divider: SensorDivider,
    /// SAR converter.
    pub adc: SarAdc,
    /// Firmware reconstruction table.
    pub table: NtcTable<'a>,
}

/// Temperature reading with explicit rail fault and table range result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TemperatureSample {
    /// Raw ADC reading.
    pub adc: SarSample,
    /// Reconstructed temperature or rail fault.
    pub temperature: Result<Temperature, RailFault>,
}

impl TemperatureChannel<'_> {
    /// Sample physical surface temperature through the complete static chain.
    ///
    /// # Errors
    /// Invalid physical NTC, divider, ADC or temperature.
    pub fn sample(self, surface_c: f64) -> Result<TemperatureSample, SensorError> {
        self.sample_raw(surface_c)
            .map(|sample| self.reconstruct(sample))
    }

    pub(crate) fn sample_raw(self, surface_c: f64) -> Result<RawSarSample, SensorError> {
        self.sample_resistance_raw(self.model.resistance(surface_c)?)
    }

    /// Sample a resistance directly, including zero and the open-circuit limit.
    ///
    /// # Errors
    /// Invalid divider or ADC configuration.
    pub fn sample_resistance(self, ohm: u32) -> Result<TemperatureSample, SensorError> {
        self.sample_resistance_raw(ohm)
            .map(|sample| self.reconstruct(sample))
    }

    fn sample_resistance_raw(self, ohm: u32) -> Result<RawSarSample, SensorError> {
        if self.divider.fixed_ohm == 0 || self.divider.supply_uv == 0 {
            return Err(SensorError::Configuration);
        }
        self.adc.sample_raw(f64::from(self.divider.output_uv(ohm)))
    }

    pub(crate) fn valid_codes(self) -> Option<std::ops::RangeInclusive<u16>> {
        let max = self.adc.max_code().ok()?;
        let points = self.table.points();
        let resistance = points.last()?.ohm..=points.first()?.ohm;
        // The inverse of the divider is monotone between the rails.
        // Search the endpoints once when configuring the bench.
        let mut valid = (1..max).filter(|&raw| {
            self.divider
                .sensor_ohm(self.adc.microvolts(raw, max))
                .is_some_and(|ohm| resistance.contains(&ohm))
        });
        let first = valid.next()?;
        Some(first..=valid.next_back().unwrap_or(first))
    }

    pub(crate) fn reconstruct(self, sample: RawSarSample) -> TemperatureSample {
        let adc = self.adc.reconstruct(sample);
        let temperature = if adc.saturated {
            Err(RailFault)
        } else {
            hw_ntc::temperature_from_output(&self.divider, &self.table, adc.microvolts)
        };
        TemperatureSample { adc, temperature }
    }
}

/// Parent-only ideal raw encoder reading from an angle in radians.
/// Mounting zero and orientation must be supplied by the caller if needed.
///
/// # Errors
/// Nonfinite angle.
pub fn parent_raw_angle(angle_rad: f64) -> Result<u16, SensorError> {
    if !angle_rad.is_finite() {
        return Err(SensorError::Input);
    }
    Ok(raw_encoder_code(angle_rad))
}

pub(crate) fn raw_encoder_code(angle_rad: f64) -> u16 {
    let fraction = angle_rad.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss
    )]
    let raw = (fraction * hw_as5600::CODES_PER_REV as f64).floor() as u16;
    // A tiny negative angle may round to TAU during rem_euclid.
    raw.min(0x0fff)
}

/// Advance the two measurement capacitors for a floating winding with a
/// prescribed differential EMF. The winding is an ideal floating voltage
/// source for this high-impedance sensing approximation. The sum of the
/// two currents into the divider high resistors is exactly zero.
///
/// Both capacitors must be nonzero. No input clamp or loading feedback
/// into the motor model is implied. Returns the interval mean at each pin.
///
/// # Errors
/// Invalid components, nonfinite quantities or an excessive integration step.
pub fn advance_floating(
    nodes: &mut [RcNode; 2],
    emf_v: f64,
    dt_s: f64,
) -> Result<[f64; 2], SensorError> {
    let [a, b] = nodes.map(RcNode::divider);
    let ra = f64::from(a.r_high_ohm);
    let rb = f64::from(b.r_high_ohm);
    let ga = 1.0 / f64::from(a.r_low_ohm);
    let gb = 1.0 / f64::from(b.r_low_ohm);
    let ca = f64::from(a.c_pf) * 1e-12;
    let cb = f64::from(b.c_pf) * 1e-12;
    let g = 1.0 / (ra + rb);
    let rate = ((2.0 * g + ga) / ca).max((2.0 * g + gb) / cb);
    if !emf_v.is_finite()
        || !dt_s.is_finite()
        || dt_s <= 0.0
        || !rate.is_finite()
        || dt_s * rate > 0.1
    {
        return Err(SensorError::Input);
    }
    let initial = [nodes[0].output_v, nodes[1].output_v, 0.0, 0.0];
    // Integrate the capacitor equations and their normalized aperture mean.
    // Using normalized time avoids dividing tiny voltage integrals by dt.
    let result = crate::integration::rk4(initial, 1.0, |x| {
        let i = (emf_v - x[0] + x[1]) * g;
        let dx = [
            dt_s * (i - ga * x[0]) / ca,
            dt_s * (-i - gb * x[1]) / cb,
            x[0],
            x[1],
        ];
        if x.iter().chain(dx.iter()).all(|v| v.is_finite()) {
            Ok(dx)
        } else {
            Err(crate::Error::NumericalFailure)
        }
    })
    .map_err(|_| SensorError::Input)?;
    nodes[0].output_v = result[0];
    nodes[1].output_v = result[1];
    Ok([result[2], result[3]])
}

/// Floating winding terminal potentials from the instantaneous capacitor
/// voltages and Kirchhoff's current law at the ideal floating source.
///
/// # Errors
/// Nonfinite differential EMF or unrepresentable result.
pub fn floating_terminals(nodes: [RcNode; 2], emf_v: f64) -> Result<[f64; 2], SensorError> {
    let ra = f64::from(nodes[0].divider.r_high_ohm);
    let rb = f64::from(nodes[1].divider.r_high_ohm);
    let va = nodes[0].output_v;
    let vb = nodes[1].output_v;
    let i = (emf_v - va + vb) / (ra + rb);
    let pins = [va + ra * i, vb - rb * i];
    if pins.iter().all(|v| v.is_finite()) {
        Ok(pins)
    } else {
        Err(SensorError::Input)
    }
}
