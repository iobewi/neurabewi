# SIM-08B2 — bounded collector and incremental transport

Fixed nominal profile, 50 us PWM. No new dependencies, no changes to stepper-sim.
Fast ring 40,000 complete cycles (2 s); long ring 6,000 complete 200-cycle
buckets (60 s) plus one separately identified partial bucket; detailed ring
400 complete cycles (20 ms). Nine channels: IA, IB, VA, VB, VM, ADS A+,
A-, B+, B-. First/last include unknown endpoints as null; min/max only known
endpoints, counts known/unknown. Sampled extrema only. Detail preserves both
ends, fractional offsets and logical drive codes 0 coast, 1 forward, 2 reverse,
3 brake. No continuous extrema claim. No persistent capture.

GET /api/state?generation=N&after=C retains the compatibility full response
without a cursor, adds latest and replace; browser merges deltas. GET
/api/trace?level=fast|long|detail&generation=N&after=C returns complete
records after cursor, or replace=true if generation mismatch, gap or future
cursor. next_after refers to last complete record, not the partial bucket.
Long cursor must be the last_cycle of a complete bucket. Partial is replaced
on each read, never appended as complete. No new websocket dependency:
HTTP cursor polling is the transport selected for B2. Full history on
reconnect can be large. B3 will consume the trace endpoints.

Physics owns the collector. Typed immutable snapshots are copied on
publication and serialized by HTTP handlers, outside physics. No lock
held during integration. Copying all histories is intentionally a first
implementation; measure overhead before optimizing. Publication before
acknowledgment is preserved. Bounded histories, not bounded concurrent
HTTP response memory. Single local laboratory, not hardened remote service.

Qualification: fmt/clippy, 7 lab tests debug/release (4 existing + 3 new),
physical non-regression targeted because stepper-sim unchanged. Independent
oracle for extrema/unknown counts, ring rollover, partial completion,
fractional detail and cursors. Test reset with delayed reads, concurrent
commands, pause/fault, reconnect, slow clients and gap recovery. Measure RSS,
physics throughput, bytes and latency at same settings as A, plus trace
queries, including long-window rollover. Compare actual browser bandwidth
and unchanged cursor response. Verify no serialization on physics thread.
No B3 plotting changes or claim of improved measured performance until test.
