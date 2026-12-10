# SIM-08B2 R1 — bounded publication and reads

Supersedes B2 transport details in PLAN-B2. Keep the three electrical rings
and exact aggregation unchanged. Single published store; plant integration
never holds its mutex. Append at most one 20-cycle batch per lock acquisition.
No full-ring snapshots. State metadata committed atomically with rings,
including reset and command acknowledgement. Publication per batch rather
than 100 ms. State history sampled each 200 cycles (10 ms virtual), 2000
samples retained, initial/recovery latest 200 samples; latest actual
cycle-end state is separate. Cursor is next_after, not latest cycle.
No claim that sampled state history preserves electrical peaks; trace
rings do. Dashboard remains provisional until B3.

Trace reads return pages of at most 128 complete fast/long buckets or
16 complete detail cycles. next_after identifies page end; more indicates
further retained data. Default oldest-first on replacement; live=true
selects bounded latest page, reports gap/replace if data skipped. No
claim of continuous streaming at 5 Hz for fast/detail; use long for live
monitoring and detail for on-demand capture. Long cursor must be aligned
to 200-cycle boundary. Partial long bucket returned only at tail.
Two concurrent trace serialization jobs; excess requests return 429.
Serialization via spawn_blocking; no serialization under mutex or on
physics thread. Response size bounded by page (nominal fixed profile).
Command queue 128, explicit 429 retained when full.

Qualification: 8 lab tests expected, fmt/clippy, debug/release.
Re-run transport oracle on all levels with pagination, aligned/misaligned
cursor, rollover, live gaps, partial, reset, state cursor and slow readers.
Collector arithmetic unchanged: verify differential targeted oracle;
no need to rerun 1.25M-cycle full physical oracle, but fill rings for RSS
and performance. Compare same modes/conditions with A/B2; measure state,
long live and fast/detail live/page independently and concurrently.
Test 64 parallel command clients, 30 delayed resets, pause/reconnect.
P95 <100 ms and max <250 ms for ordinary state/commands under trace load.
Measure actual bandwidth, response sizes, RSS, lock hold/wait, throughput.
Record 429 explicitly. No claims of continuous fast/detail capture.
No physical changes, no B3, no merge.