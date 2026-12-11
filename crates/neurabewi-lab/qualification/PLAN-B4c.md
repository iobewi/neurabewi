# SIM-08B4c — Native perception plots

Base B4b a83c31353dc859e3b2fe4458e85ac86c6da9928b.
Frontend only. Six compact cards, shared oscilloscope, no conversions.
A/B overlaid and independently selectable. Parent tracker position/delta.
Native steps at publication time; validity and cycle-boundary quality
retained, stale dashed, unknown/invalid marked, no interpolation.
Quality before first known boundary or after new valid publication is
unknown until observed. Codes outside JS safe integer range not plotted.
Cursor exposes native valid value, sequence, publication time.
Tail page every 500 ms: explicitly intermittent preview, no interpolation
between separate pages; one page retained, not continuous live recording.
Freeze, capture latest, start at oldest retained page, next/previous
within retained ring. Seed preserved for sequential paging. Overrun
replacement signalled. No automatic backfill or new server API.
Existing X/Y zoom and resize reused. No physical change.

Qualification: node --check; short browser smoke with native page oracle
(steps, seeds, A/B, invalid/missing/stale injected if needed), zoom/freeze,
one reset, one next/previous sequence and overflow. Check polling cadence
and no JS error. No replay of historical campaigns. No merge.
