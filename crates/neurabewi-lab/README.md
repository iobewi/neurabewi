# NeuraBeWI Lab — SIM-08

Local host-only application. Run `cargo run -p neurabewi-lab --release`
and open http://127.0.0.1:8080. No frontend build or remote assets.

SIM-08A candidate: fixed illustrative nominal NEMA17 profile derived from
SIM-07C, separate simulation thread, bounded history of cycle-end ground truth,
manual excitation and mechanical torque, pause/reset, observer snapshots.
The browser never computes the physical state. HTTP polling is an initial
transport, not the final high-rate streaming protocol.

The UI places lifecycle controls first, then actuator and manual excitation,
then compact plots with modal expansion. Data are actual cycle-end values,
not intra-cycle extrema. Child/parent frames are raw diagnostic text for now.
No bench validation claim or export yet.

Next: versioned editable complete profiles; typed sensor observations and
intra-cycle instrumentation; WebSocket/decimation preserving extrema;
recorded commands and replay; immutable human-validated profiles and
self-contained reports/archives. No neural controller or hardware validation.
The final validated bench export must reference actual traces and exact
configuration/build, and a modification must create a new revision.

The qualified stepper-sim remains unchanged. Dependencies require a Cargo.lock
update in the development environment. Local-only bind; no remote deployment.
