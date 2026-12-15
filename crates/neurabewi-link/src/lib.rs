//! Local sensor and actuator protocol shared by the independent Lab and controller.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::io::{self, ErrorKind};
use std::net::SocketAddr;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Version of the controller protocol.
pub const VERSION: u32 = 2;
/// Default loopback address for the separate controller connection.
pub const DEFAULT_ADDRESS: &str = "127.0.0.1:8082";
/// Virtual PWM cycles per controller update.
pub const TICK_CYCLES: u64 = 19;
/// Maximum magnitude of a requested duty, in percent.
pub const MAX_DUTY_PERCENT: i16 = 25;

const MAX_FRAME: u32 = 2048;

/// First frame sent by the controller.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hello {
    /// Protocol version.
    pub version: u32,
    /// Initial seed used for each generation.
    pub seed: u64,
}

/// Identifies a command boundary in one simulation generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TickId {
    /// Changes at reset or profile application.
    pub generation: u64,
    /// Number of completed PWM cycles before the command applies.
    pub cycle: u64,
}

/// Quality of a published sample at the snapshot time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    /// Valid and within the configured maximum age.
    Fresh,
    /// Valid but older than the configured maximum age.
    Stale,
    /// Failed, clipped or outside the configured validity limits.
    Invalid,
}

/// Published SAR acquisition in native codes, with its original metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reading {
    /// Per-channel acquisition sequence.
    pub sequence: u32,
    /// Start of the acquisition in virtual nanoseconds.
    pub t_start: u64,
    /// End of conversion in virtual nanoseconds.
    pub t_ready: u64,
    /// Publication time in virtual nanoseconds.
    pub t_available: u64,
    /// Code, retained even on clipping, or absent on acquisition failure.
    pub raw: Option<u16>,
    /// Clipping observed by the acquisition chain.
    pub saturated: bool,
    /// Quality evaluated at the snapshot time.
    pub quality: Quality,
}

impl Reading {
    /// Return the code only if it is valid, fresh and already published.
    #[must_use]
    pub fn fresh_code(self, now: u64) -> Option<u16> {
        if self.quality == Quality::Fresh
            && !self.saturated
            && self.t_start <= self.t_ready
            && self.t_ready <= self.t_available
            && self.t_available <= now
        {
            self.raw
        } else {
            None
        }
    }
}

/// Four operational SAR channels. An absent reading has no published acquisition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measurements {
    /// INA240 A and B in that order.
    pub current: [Option<Reading>; 2],
    /// VM divider.
    pub bus: Option<Reading>,
    /// NTC divider.
    pub temperature: Option<Reading>,
}

/// Child-facing publication used by the controller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tick {
    /// Identifier echoed by the reply.
    pub id: TickId,
    /// Virtual publication snapshot time, in nanoseconds.
    pub now: u64,
    /// SAR resolution, shared by the four operational channels.
    pub adc_bits: u8,
    /// Raw SAR acquisitions. ADS1115 and AS5600 data are outside this contract.
    pub measurements: Measurements,
}

/// Controller reply with duties and diagnostic data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    /// Command boundary this reply targets.
    pub id: TickId,
    /// Requested signed PWM in percent, zero for coast.
    pub duty: [i16; 2],
    /// Encoded Q15 perceptions and availability.
    pub inputs: [i16; 12],
    /// Recurrent neuron outputs in Q15.
    pub state: [i16; 6],
    /// Readout neuron outputs in Q15.
    pub outputs: [i16; 2],
}

/// Parse a numeric loopback address.
///
/// # Errors
/// Returns an error for malformed or non-loopback addresses.
pub fn local_address(value: &str) -> io::Result<SocketAddr> {
    let addr: SocketAddr = value
        .parse()
        .map_err(|error| io::Error::new(ErrorKind::InvalidInput, error))?;
    if !addr.ip().is_loopback() {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "expected a loopback address",
        ));
    }
    Ok(addr)
}

/// Read one JSON frame prefixed with a four-byte big-endian size.
///
/// # Errors
/// Returns an error for I/O failure, an invalid size or malformed JSON.
pub async fn read<T: DeserializeOwned>(stream: &mut (impl AsyncRead + Unpin)) -> io::Result<T> {
    let size = stream.read_u32().await?;
    if !(1..=MAX_FRAME).contains(&size) {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "invalid controller frame size",
        ));
    }
    let size =
        usize::try_from(size).map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?;
    let mut bytes = vec![0; size];
    stream.read_exact(&mut bytes).await?;
    serde_json::from_slice(&bytes).map_err(|error| io::Error::new(ErrorKind::InvalidData, error))
}

/// Write one length-prefixed JSON frame.
///
/// # Errors
/// Returns an error for serialization failure, an invalid size or I/O failure.
pub async fn write<T: Serialize>(
    stream: &mut (impl AsyncWrite + Unpin),
    message: &T,
) -> io::Result<()> {
    let body = serde_json::to_vec(message)
        .map_err(|error| io::Error::new(ErrorKind::InvalidData, error))?;
    let size = u32::try_from(body.len())
        .ok()
        .filter(|value| (1..=MAX_FRAME).contains(value))
        .ok_or_else(|| io::Error::new(ErrorKind::InvalidData, "invalid controller frame size"))?;
    let mut frame = Vec::from(size.to_be_bytes());
    frame.extend_from_slice(&body);
    stream.write_all(&frame).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const READING: Reading = Reading {
        sequence: 17,
        t_start: 10,
        t_ready: 20,
        t_available: 30,
        raw: Some(2048),
        saturated: false,
        quality: Quality::Fresh,
    };

    #[test]
    fn v2_round_trip_keeps_codes_and_metadata_and_excludes_reserved_sensors() {
        let tick = Tick {
            id: TickId {
                generation: 1,
                cycle: 19,
            },
            now: 50,
            adc_bits: 12,
            measurements: Measurements {
                current: [Some(READING), None],
                bus: None,
                temperature: Some(Reading {
                    quality: Quality::Invalid,
                    raw: None,
                    ..READING
                }),
            },
        };
        let json = serde_json::to_value(tick).unwrap();
        assert_eq!(serde_json::from_value::<Tick>(json.clone()).unwrap(), tick);
        for reserved in ["voltage", "angle", "ads1115", "as5600"] {
            let mut forged = json.clone();
            forged["measurements"][reserved] = json!(17);
            assert!(serde_json::from_value::<Tick>(forged).is_err());
        }

        let v1 = json!({
            "id": { "generation": 1, "cycle": 19 },
            "now": 50,
            "measurements": [1000, -1000, 2000, null, 4_100_000, 2500]
        });
        assert!(serde_json::from_value::<Tick>(v1.clone()).is_err());
        // A resolution field cannot turn the historical physical array into a v2 tick.
        let mut v1_with_adc_bits = v1;
        v1_with_adc_bits["adc_bits"] = json!(12);
        assert!(serde_json::from_value::<Tick>(v1_with_adc_bits).is_err());
    }

    #[test]
    fn only_a_fresh_available_unsaturated_code_reaches_the_encoder() {
        assert_eq!(READING.fresh_code(30), Some(2048));
        assert_eq!(READING.fresh_code(29), None);
        for reading in [
            Reading {
                quality: Quality::Stale,
                ..READING
            },
            Reading {
                quality: Quality::Invalid,
                ..READING
            },
            Reading {
                raw: None,
                ..READING
            },
            Reading {
                saturated: true,
                ..READING
            },
            Reading {
                t_start: 21,
                ..READING
            },
            Reading {
                t_available: 19,
                ..READING
            },
        ] {
            assert_eq!(reading.fresh_code(50), None);
        }
    }
}
