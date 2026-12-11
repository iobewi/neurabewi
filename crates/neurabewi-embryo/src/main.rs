//! Standalone Embryo controller for `NeuraBeWI` Lab.
#![forbid(unsafe_code)]

mod embryo;

use neurabewi_link::{DEFAULT_ADDRESS, Hello, Tick, VERSION, local_address, read, write};
use std::io::ErrorKind;
use tokio::net::TcpStream;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let seed: u64 = args
        .next()
        .ok_or("Usage: neurabewi-embryo SEED [CONTROLLER_ADDRESS]")?
        .parse()?;
    let addr = args.next();
    if args.next().is_some() {
        return Err("Usage: neurabewi-embryo SEED [CONTROLLER_ADDRESS]".into());
    }
    let mut stream =
        TcpStream::connect(local_address(addr.as_deref().unwrap_or(DEFAULT_ADDRESS))?).await?;
    stream.set_nodelay(true)?;
    write(
        &mut stream,
        &Hello {
            version: VERSION,
            seed,
        },
    )
    .await?;
    let mut controller = embryo::Embryo::new(seed);
    let mut generation = None;
    loop {
        let tick: Tick = match read(&mut stream).await {
            Ok(tick) => tick,
            Err(error) if error.kind() == ErrorKind::UnexpectedEof && generation.is_some() => {
                return Ok(());
            }
            Err(error) => return Err(error.into()),
        };
        if generation != Some(tick.id.generation) {
            controller = embryo::Embryo::new(seed);
            generation = Some(tick.id.generation);
        }
        write(&mut stream, &controller.tick(tick)).await?;
    }
}
