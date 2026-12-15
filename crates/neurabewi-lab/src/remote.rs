//! Controller transport and PWM-boundary state owned by the Lab.

use crate::{Mode, Mutation, Phase, Request, send_request};
use axum::http::StatusCode;
use neurabewi_link::{
    Hello, MAX_DUTY_PERCENT, Measurements, Output, TICK_CYCLES, Tick, TickId, VERSION, read, write,
};
use serde::Serialize;
use std::io::{self, ErrorKind};
use std::time::Duration;
use stepper_sim::{
    bench::{ChildFrame, Quality, Reading},
    sensors::physical::RawSarSample,
};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::mpsc,
    time::timeout,
};

const IO_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Serialize)]
pub(crate) struct Activity {
    pub(crate) seed: u64,
    pub(crate) tick: u64,
    pub(crate) input_time_ns: u64,
    pub(crate) inputs: [i16; 12],
    pub(crate) state: [i16; 6],
    pub(crate) outputs: [i16; 2],
    pub(crate) phases: [Phase; 2],
}

impl Activity {
    pub(crate) fn new(seed: u64) -> Self {
        Self {
            seed,
            tick: 0,
            input_time_ns: 0,
            inputs: [0; 12],
            state: [0; 6],
            outputs: [0; 2],
            phases: [Phase::COAST; 2],
        }
    }

    pub(crate) fn record(&mut self, now: u64, output: Output) {
        self.tick += 1;
        self.input_time_ns = now;
        self.inputs = output.inputs;
        self.state = output.state;
        self.outputs = output.outputs;
        self.phases = output.duty.map(|duty| Phase {
            duty,
            mode: if duty == 0 { Mode::Coast } else { Mode::Slow },
        });
    }
}

pub(crate) fn publication(id: TickId, frame: &ChildFrame) -> Tick {
    let now = frame.now;
    Tick {
        id,
        now,
        adc_bits: frame.adc_bits,
        measurements: Measurements {
            current: frame.current.map(|reading| publish_reading(reading, now)),
            bus: publish_reading(frame.bus, now),
            temperature: publish_reading(frame.temperature, now),
        },
    }
}

fn publish_reading(reading: Reading<RawSarSample>, now: u64) -> Option<neurabewi_link::Reading> {
    let observation = reading.observation?;
    observation.age(now)?;
    let quality = match reading.quality {
        Quality::Missing => return None,
        Quality::Fresh => neurabewi_link::Quality::Fresh,
        Quality::Stale => neurabewi_link::Quality::Stale,
        Quality::Invalid => neurabewi_link::Quality::Invalid,
    };
    let sample = observation.value.ok();
    Some(neurabewi_link::Reading {
        sequence: observation.sequence,
        t_start: observation.t_start,
        t_ready: observation.t_ready,
        t_available: observation.t_available,
        raw: sample.map(|s| s.raw),
        saturated: sample.is_some_and(|s| s.saturated),
        quality,
    })
}

pub(crate) struct Link {
    pub(crate) id: u64,
    send: mpsc::Sender<Tick>,
    pending: Option<TickId>,
    next_cycle: u64,
    pub(crate) activity: Activity,
}

impl Link {
    pub(crate) fn new(id: u64, tx: mpsc::Sender<Tick>, seed: u64, cycle: u64) -> Self {
        Self {
            id,
            send: tx,
            pending: None,
            next_cycle: cycle,
            activity: Activity::new(seed),
        }
    }

    pub(crate) fn reset(&mut self) {
        // Keep the outstanding request until its reply is drained. Its
        // old generation cannot arm a command on the reset bench.
        self.next_cycle = 0;
        self.activity = Activity::new(self.activity.seed);
    }

    /// True if the current PWM period can run, false while awaiting a reply.
    pub(crate) fn gate(
        &mut self,
        id: TickId,
        frame: impl FnOnce() -> ChildFrame,
    ) -> Result<bool, ()> {
        if id.cycle < self.next_cycle {
            return Ok(true);
        }
        if self.pending.is_none() {
            self.send
                .try_send(publication(id, &frame()))
                .map_err(|_| ())?;
            self.pending = Some(id);
        }
        Ok(false)
    }

    pub(crate) fn accept(&mut self, current: TickId, now: u64, output: Output) -> bool {
        if self.pending != Some(output.id) {
            return false;
        }
        self.pending = None;
        if output.id == current {
            self.activity.record(now, output);
            self.next_cycle = current.cycle.saturating_add(TICK_CYCLES);
        }
        true
    }
}

pub(crate) struct Peer {
    stream: TcpStream,
    pub(crate) seed: u64,
}

impl Peer {
    pub(crate) async fn handshake(mut stream: TcpStream) -> io::Result<Self> {
        stream.set_nodelay(true)?;
        let hello: Hello = timeout(IO_TIMEOUT, read(&mut stream)).await??;
        if hello.version != VERSION {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!(
                    "unsupported controller protocol version {} (required: {VERSION})",
                    hello.version
                ),
            ));
        }
        Ok(Self {
            stream,
            seed: hello.seed,
        })
    }

    pub(crate) async fn exchange(&mut self, tick: Tick) -> io::Result<Output> {
        timeout(IO_TIMEOUT, async {
            write(&mut self.stream, &tick).await?;
            let reply: Output = read(&mut self.stream).await?;
            if reply.id != tick.id
                || reply
                    .duty
                    .iter()
                    .any(|duty| duty.unsigned_abs() > MAX_DUTY_PERCENT.unsigned_abs())
            {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "invalid controller reply",
                ));
            }
            Ok(reply)
        })
        .await?
    }

    async fn relay(
        &mut self,
        id: u64,
        mut rx: mpsc::Receiver<Tick>,
        tx: &mpsc::Sender<Request>,
    ) -> io::Result<()> {
        loop {
            let mut probe = [0];
            tokio::select! {
                // Peek does not consume any part of a frame when the other branch wins.
                result = self.stream.peek(&mut probe) => {
                    return match result? {
                        0 => Ok(()),
                        _ => Err(io::Error::new(ErrorKind::InvalidData, "unsolicited controller data")),
                    };
                }
                tick = rx.recv() => {
                    let Some(tick) = tick else { return Ok(()) };
                    let output = self.exchange(tick).await?;
                    if send_request(tx, Mutation::ControllerReply { id, output }).await != StatusCode::NO_CONTENT {
                        return Ok(());
                    }
                }
            }
        }
    }
}

pub(crate) async fn serve(listener: TcpListener, tx: mpsc::Sender<Request>) -> io::Result<()> {
    let mut id = 0_u64;
    let mut active = None::<tokio::task::JoinHandle<()>>;
    loop {
        let (stream, _) = listener.accept().await?;
        if active.as_ref().is_some_and(|task| !task.is_finished()) {
            continue;
        }
        id = id
            .checked_add(1)
            .ok_or_else(|| io::Error::other("controller connection ID exhausted"))?;
        let tx = tx.clone();
        active = Some(tokio::spawn(async move {
            let mut peer = match Peer::handshake(stream).await {
                Ok(peer) => peer,
                Err(error) => {
                    eprintln!("Contrôleur refusé : {error}");
                    return;
                }
            };
            let (send, receive) = mpsc::channel(1);
            if send_request(
                &tx,
                Mutation::Attach {
                    id,
                    send,
                    seed: peer.seed,
                },
            )
            .await
                != StatusCode::NO_CONTENT
            {
                eprintln!("Contrôleur refusé : le Lab doit être en pause");
                return;
            }
            let error = peer
                .relay(id, receive, &tx)
                .await
                .err()
                .map(|error| error.to_string());
            let _ = send_request(&tx, Mutation::Detach { id, error }).await;
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, Command, Session, mutate};
    use hw_hr8833::Drive;

    fn output(id: TickId) -> Output {
        Output {
            id,
            duty: [15, -20],
            inputs: [0; 12],
            state: [0; 6],
            outputs: [0; 2],
        }
    }

    #[test]
    fn only_a_current_reply_can_unlock_the_pwm_and_reset_drains_old_reply() {
        let (send, mut receive) = mpsc::channel(1);
        let mut lab = Session::new();
        let mut generation = 0;
        assert_eq!(
            mutate(
                &mut lab,
                &mut generation,
                &Mutation::Attach {
                    id: 1,
                    send,
                    seed: 42
                }
            ),
            StatusCode::NO_CONTENT
        );
        lab.running = true;
        assert!(lab.tick(generation));
        let initial = receive.try_recv().unwrap();
        assert_eq!(initial.measurements.current, [None; 2]);
        assert_eq!(initial.measurements.bus, None);
        assert_eq!(initial.measurements.temperature, None);
        assert_eq!(lab.cycles, 0);
        assert!(lab.tick(generation));
        assert!(receive.try_recv().is_err());

        assert_eq!(
            mutate(&mut lab, &mut generation, &Mutation::Control(Action::Reset)),
            StatusCode::NO_CONTENT
        );
        lab.running = true;
        assert!(lab.tick(generation));
        assert!(receive.try_recv().is_err());
        assert_eq!(
            mutate(
                &mut lab,
                &mut generation,
                &Mutation::ControllerReply {
                    id: 1,
                    output: output(initial.id)
                }
            ),
            StatusCode::NO_CONTENT
        );
        assert_eq!(lab.controller.as_ref().unwrap().activity.tick, 0);
        assert_eq!(lab.cycles, 0);

        assert!(lab.tick(generation));
        let first = receive.try_recv().unwrap();
        assert_eq!(
            first.id,
            TickId {
                generation,
                cycle: 0
            }
        );
        assert_eq!(
            mutate(
                &mut lab,
                &mut generation,
                &Mutation::ControllerReply {
                    id: 1,
                    output: output(first.id)
                }
            ),
            StatusCode::NO_CONTENT
        );
        assert!(lab.tick(generation));
        let second = receive.try_recv().unwrap();
        assert_eq!(second.id.cycle, TICK_CYCLES);
        assert_eq!(lab.cycles, TICK_CYCLES);
        assert!(lab.pending.iter().all(|(_, segments)| {
            segments
                .iter()
                .any(|segment| segment.drives[0] == Drive::Forward)
                && segments
                    .iter()
                    .any(|segment| segment.drives[1] == Drive::Reverse)
        }));
        assert_eq!(lab.controller.as_ref().unwrap().activity.tick, 1);
    }

    #[test]
    fn connected_controller_leaves_the_virtual_hand_available_and_disconnect_pauses() {
        let (send, _receive) = mpsc::channel(1);
        let mut lab = Session::new();
        let mut generation = 0;
        assert_eq!(
            mutate(
                &mut lab,
                &mut generation,
                &Mutation::Attach {
                    id: 1,
                    send,
                    seed: 0
                }
            ),
            StatusCode::NO_CONTENT
        );
        let parent = Command {
            torque_mnm: 12.0,
            position_deg: Some(5.0),
            ..Command::default()
        };
        assert_eq!(
            mutate(&mut lab, &mut generation, &Mutation::Command(parent)),
            StatusCode::NO_CONTENT
        );
        let manual = Command {
            a: Phase {
                duty: 10,
                mode: Mode::Slow,
            },
            ..parent
        };
        assert_eq!(
            mutate(&mut lab, &mut generation, &Mutation::Command(manual)),
            StatusCode::UNPROCESSABLE_ENTITY
        );
        lab.running = true;
        assert_eq!(
            mutate(
                &mut lab,
                &mut generation,
                &Mutation::Detach { id: 1, error: None }
            ),
            StatusCode::NO_CONTENT
        );
        assert!(!lab.running);
        assert!(lab.controller.is_none());
        assert_eq!(lab.command.a, Phase::COAST);
        assert_eq!(lab.command.position_deg, Some(5.0));
        assert_eq!(
            mutate(&mut lab, &mut generation, &Mutation::Command(manual)),
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            mutate(&mut lab, &mut generation, &Mutation::Control(Action::Start)),
            StatusCode::NO_CONTENT
        );
        assert!(!lab.tick(generation));
        assert!(lab.cycles > 0);
    }

    #[test]
    fn publication_preserves_raw_codes_metadata_and_quality() {
        let mut lab = Session::new();
        lab.advance_cycle().unwrap();
        let mut frame = lab.bench.child_frame();
        let id = TickId {
            generation: 0,
            cycle: 1,
        };
        let tick = publication(id, &frame);
        assert_eq!(tick.adc_bits, frame.adc_bits);
        assert_eq!(tick.now, frame.now);
        for (reading, source) in tick.measurements.current.into_iter().zip(frame.current) {
            let reading = reading.unwrap();
            let source = source.observation.unwrap();
            assert_eq!(
                reading.fresh_code(frame.now),
                Some(source.value.unwrap().raw)
            );
            assert_eq!(reading.sequence, source.sequence);
            assert_eq!(reading.t_start, source.t_start);
            assert_eq!(reading.t_ready, source.t_ready);
            assert_eq!(reading.t_available, source.t_available);
        }
        frame.current[0].quality = Quality::Stale;
        frame.current[1].quality = Quality::Invalid;
        frame.current[1]
            .observation
            .as_mut()
            .unwrap()
            .value
            .as_mut()
            .unwrap()
            .saturated = true;
        frame.bus.observation.as_mut().unwrap().t_available = frame.now + 1;
        let measures = publication(id, &frame).measurements;
        let [stale, invalid] = measures.current.map(Option::unwrap);
        assert_eq!(stale.quality, neurabewi_link::Quality::Stale);
        assert_eq!(invalid.quality, neurabewi_link::Quality::Invalid);
        assert!(invalid.saturated);
        assert!(invalid.raw.is_some());
        assert_eq!(stale.fresh_code(frame.now), None);
        assert_eq!(invalid.fresh_code(frame.now), None);
        assert_eq!(measures.bus, None);
        assert!(
            measures
                .temperature
                .unwrap()
                .fresh_code(frame.now)
                .is_some()
        );
    }

    #[tokio::test]
    async fn handshake_rejects_v1_before_exchange() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap())
            .await
            .unwrap();
        let (server, _) = listener.accept().await.unwrap();
        write(
            &mut client,
            &Hello {
                version: 1,
                seed: 7,
            },
        )
        .await
        .unwrap();
        let error = Peer::handshake(server).await.err().unwrap();
        assert_eq!(error.kind(), ErrorKind::InvalidData);
        assert!(error.to_string().contains("version 1 (required: 2)"));
    }
}
