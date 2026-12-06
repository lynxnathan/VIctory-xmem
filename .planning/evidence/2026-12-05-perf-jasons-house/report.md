# Nadine — Jason's house, 2026-12-05/06

Goal: ~40 fps at the player's settings, fewer p99 hitches. Method: benchmark runs with
`VICTORY_BENCH=nort|rt VICTORY_BENCH_KEEP=1` (measures the player's own output, upscaler and
cap; see `4dd8e0f`), 120 s measured per run, same save (free roam from the last save, so the
camera and crowd differ a little between runs — differences under ~10% are not conclusions).

Settings throughout: 2560x1440 output, FSR 4 balanced, frame generation off, `ultra` preset
except where noted; `VICTORY_CARD_KEPT_MB=4096` (title room 12 208 MB instead of 4 016 MB).

| run | change | avg | 1% low | slowest s | fastest s |
|---|---|---|---|---|---|
| D | RT on, uncapped | 29.2 | 17.6 | 21.0 | 33.7 |
| E | RT off, uncapped | 33.7 | 18.4 | 19.4 | 39.7 |
| F | E + LOD 0.5 / cull 2.5 / bias 0.5, uncapped | 37.3 | 21.4 | 24.4 | 41.0 |
| G | F + 25 ms cap (40 fps) | 38.5 | 23.1 | 25.7 | 40.6 |
| H | F + 33.333 ms cap (30 fps) | 29.9 | **27.0** | 24.8 | 30.7 |
| I | F + low shadows, uncapped | 35.5 | 19.9 | 24.9 | 41.4 |

PortWatch-style runs (4K output, FSR 4 quality, uncapped) for reference:
RT on 22.7 avg / 11.4 1% (A), RT on with the old 4 GB room 23.1 / 14.7 (B), RT off 27.7 / 17.3 (C).

## What the numbers say

- **Ray tracing costs ~15%** (D→E), not 2×.
- **Draw distance is the bigger lever** (E→F, +11%): LOD 0.5, small-object cull 2.5 and vehicle
  bias 0.5 cut mean draws from ~5 600 to ~4 350.
- **A cap only helps where there is headroom.** At 40 fps the frame budget is 25 ms and the
  uncapped average is already ~26 ms, so nothing absorbs a spike: 1% low 23.1. At 30 fps there
  is ~20% slack: 1% low 27.0, i.e. 90% of the average, the same effect issue #145 measured.
- **Long frames in play are GPU waits**, not copy waits: `long frame` lines show
  `gpu_wait_ms` 18–34 ms with `copy_ms` under 3 and `preparing_ms` under 6. The multi-second
  `copy_ms` spikes appear only during load (VRAM log).
- **The VRAM knob bought no average** (A 22.7 vs B 23.1) but no harm, and it removes
  demotion-for-room entirely (`0 pages down for room`). Kept.
- Settings cannot find another 25% for a smooth 40: the remaining cost is structural
  (~12k draws a frame, and #369's finding of ~3 000 tiny dependent dispatches at ~41% of the
  frame). That is the next phase of work, not a switch.

## PR triage (only what was worth reading)

- **#38 hardware BVH64 fix** — already in `main` (`8aec563`). Nothing to pull.
- **#369 seven perf commits** — its own reviewer measured no average gain on RX 7800 XT and the
  tuned knobs hurt; only the memo fast path helped 1% lows on RX 6800 XT. Pulled only
  `3f75a65` (`VICTORY_CARD_KEPT_MB`) because it removes the artificial 4 GB title budget.
- **#533 memo (standalone)** — subset of #369; not taken.
- **#552 time-sliced sweeps / bounded residency** (+1163) — targets constrained 8 GB VRAM
  systems; our title now has 12 GB room and 0 demotions for room. Not worth taking blind.
- **#398 bounded page exchange** — draft, same constrained-VRAM premise.
- **#93 / #215 / #221** — already merged in `main`.

## Live configuration chosen

`run.conf`: RT off, LOD 0.5 / cull 2.5 / vehicle bias 0.5, 40 fps cap (25 ms), 1440p + FSR 4
balanced, frame generation off, `VICTORY_CARD_KEPT_MB=4096`.

If 40 fps with occasional spikes feels worse than 30 solid, `VICTORY_FRAME_INTERVAL_MS=33.333`
is the measured smooth option (1% low 27.0).
