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
self-contained reports/archives.
The final validated bench export must reference actual traces and exact
configuration/build, and a modification must create a new revision.

The qualified stepper-sim remains unchanged. Dependencies require a Cargo.lock
update in the development environment. Local-only bind; no remote deployment.

## R1
Single owner thread with bounded mutation queue and acknowledgement after
publication. Immutable JSON snapshots at most every 100 ms while running,
plus immediate publication after accepted commands and faults. HTTP readers
never wait on plant integration. Short batches (20 cycles). No guarantee
of real-time speed. Generation identifies resets; UI ignores polls launched
before mutations and synchronizes from acknowledged state. Disabled modes
canonicalize duty to zero. Plot labels explicitly identify cycle-end current;
full intra-cycle instrumentation remains SIM-08B. HTTP still transfers full
bounded history; incremental transport remains pending. Workspace lints enabled.


## Continuous rotation

The position display and physical position trace report accumulated angle.
The rotor drawing and the position command use the local angle in `[-π, π)`.
The latest local angle is available as `rotor_angle_rad` in `GET /api/state`.
The historical `angle_rad` sample and the child and parent perception formats
keep their existing meanings. The parent position and displacement traces
still come from AS5600 observations at the configured sample cadence.


## Mode Embryon

Le Lab démarre en mode manuel par défaut. Pour activer le réseau expérimental
à poids figés, lancer `cargo run --locked --release -p neurabewi-lab -- --embryo 42`.
Le superviseur peut alors appliquer un couple physique et voir les commandes
des deux ponts. La [procédure des premiers essais](qualification/EMBRYO-FIRST-TRIALS.md)
décrit le réseau, le lancement sans interface et les résultats des témoins.
