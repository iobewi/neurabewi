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

/// Child-facing publication used by the controller.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tick {
    /// Identifier echoed by the reply.
    pub id: TickId,
    /// Virtual publication snapshot time, in nanoseconds.
    pub now: u64,
    /// SAR resolution, shared by the four operational channels.
    pub adc_bits: u8,
    /// Raw SAR codes: current A/B, two reserved slots, bus and thermistor.
    /// Reserved ADS slots are always `None` in operation.
    /// Absent, invalid or stale values are represented by `None`.
    pub measurements: [Option<u16>; 6],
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
