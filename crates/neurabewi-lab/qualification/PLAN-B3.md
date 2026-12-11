# SIM-08B3 — Electrical instruments

Base B2 R2 48ab69a323d49132c1b7eb7525edd20d8073f59e.
Frontend only, no physical/transport changes or new dependencies.
One shared long trace poll every 250 ms, cursor next_after, live=true,
bounded client history 6000 complete buckets + replaceable partial.
Initial live view receives at most 128 complete buckets; history grows
with observation, not an automatic download of all 60 seconds.
Compact electric plots use the last 200 retained long buckets.
Min/max pixel bins preserve all visible sampled extrema, red marks unknown
coverage. Do not join across gaps or infer continuous extrema.
General graphs use 10 ms samples; no interpolation across missing samples.
Detailed capture is explicitly manual, frozen, bounded to 16 cycles per
page; fast capture 128 cycles. Paging can recover older retained data
but cannot promise a stable archive while the ring rotates.
Logical bridge commands codes 0..3, not physical conduction paths.
Scope: channel selection, numerical extrema/counts, cursor time,
freeze/resume of long/general views independent of plant. Single modal.
Generation change clears all captures; old requests discarded via epoch
and generation; 429 reported, no retry storm. No B4 sensor structuring
or active/draft redesign. No export or persistent capture in B3.

Qualification:
- Existing 8 lab tests, fmt/clippy locked, no Rust behavior changes.
- Browser JS syntax check, Playwright real server, screenshots at desktop
  and narrow viewport. Verify controls, reset race 30/30, reconnect.
- Independent canvas/DOM oracle using actual HTTP records: channel mapping,
  extrema pixel bins, unknown markings, partial replacement, fractional
  time, segment jumps, no gap bridging, same generation only.
- Exercise all nine plots, all applicable resolution modes, paging,
  capture/freeze, channel toggles, cursor, 429 and delayed trace responses.
- Show peak in discontinuous PWM where cycle-end current is zero.
- Compare bandwidth/latencies/RSS with B2 under same conditions, dashboard
  and expanded scope, no concurrent external VS Code client. Ordinary
  state/commands P95 <100 ms and max <250 ms. Report actual frame cadence.
- No fake traces in application, no full history polling, no tight paging
  loop. Verify paused repeated reads do not grow memory.
- Keep screenshots and evidence outside git; no merge or B4.
