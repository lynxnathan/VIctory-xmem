---
gsd_state_version: '1.0'
status: executing
progress:
  total_phases: 9
  completed_phases: 0
  total_plans: 3
  completed_plans: 1
  percent: 33
---

# Project State

## Project Reference

See: .planning/PROJECT.md (updated 2026-12-05)

**Core value:** Press A — or Enter, Space or the left mouse button where they stand for it —
and it confirms: in every scene, the first time, every time.
**Current focus:** input delivered; the second half is performance (Nadine, see ROADMAP).

## Current Position

Phase: 1 of 9 (Trace and evidence) — input track complete enough to ship
Workstream: Nadine (performance), N1–N3 done, N4/N5 in progress
Status: In progress
Last activity: 2026-12-06 — 9 perf PRs merged into `feat/nadine-60`, the frame cap rewritten,
the frame-swap design and probe landed

Progress: [████░░░░░░] 40%

## Where the work is tracked

| Thing | Where |
|---|---|
| Input (the one pad, trace, capture, bit-3) | branch `feat/one-pad` (pushed to fork) |
| 60 fps integration: main + 9 perf PRs + input + cap | branch `feat/nadine-60` (pushed) |
| Frame swap: design, RADV frames, probe | branch `feat/um-frame-swap` (pushed) |
| Measured evidence, Nadine report, ReBAR note | `.planning/evidence/2026-12-05-perf-jasons-house/` |
| Input evidence (menu confirm) | `.planning/evidence/2026-12-05-game-menu-confirm/` |
| Frame cap rule and tests | `crates/victory-loader/src/frame_rate.rs` (`frame_cap_ms`) |
| Design (kernel-cited, not implemented past Stage 1) | `docs/DESIGN-UM-PAGE-MOVES.md` |
| Acceptance test for page moves | `tools/um-probe/` (`run.sh`, prints PASS) |
| Benchmark protocol (upstream) | `docs/perf-log.md` |
| Input action table, verified | `docs/RE-INPUT-ACTIONS.md`, `tools/xref.c` |
| Priors (open PRs, git log) | `AGENTS.md` |

## Accumulated Context

### Decisions

- Menus accept an action's bit-3 active state; play does not (745ab13) — since superseded by
  deleting the action layer entirely (ad9b6e4, one pad).
- The cap is the screen's rate from the first frame; a setting applies only when it is slower
  (31af38b5). `frame_cap_ms()` unit-tested; `title` is the escape hatch.
- `VICTORY_CARD_KEPT_MB=4096` locally is a stopgap: the real fix is upstream's
  `VICTORY_UM_CARD_MB` + `max(card−12 GiB, 30%)` default (#267), `VICTORY_TITLE_VRAM_MB`
  (rdna2-3), and #522's ReBAR-aware residency. Do not add a fourth knob.
- The hitch work is structural and mostly upstream: #385 (landing waits), #596 (kick hold),
  #626/#655/#665/#666 (texture staging), #660 (mesh), #303/#552 (residency). Our contribution
  is measurement, not another patch.
- The frame swap is the deep fix: page moves must not fence the shared root reservation
  (design doc, sections 5–6).

### Pending Todos

Captured todos (GSD, `.planning/todos/pending/`):

- [2026-12-06] [input] Pin the pad button table across its four sources — [todo file](.planning/todos/pending/2026-12-06-pad-button-invariant.md)

Strategic, not yet todos:

- N5 Stage 2: fixed-domain frames, swap + settle, `PKT3_DMA_DATA` copy IB, `PROT_NONE` at the
  CPU aliases; extend `tools/um-probe` with the frame-reuse case; then Stage 3 (dependency
  chunk, release `bo_lock` after the copy submit).
- N6: extend `tools/session-fps.sh` to the perf-log fields.
- Resolve-or-refuse the conflicting PRs: #361 (bench custom), #562 (residency on #596),
  #656/#662/#657/#659/#664.
- Backlog 999.1: frame-generation HUD glitches (blurry/vsync-like components).

### Blockers/Concerns

- The game runs the **installed** RADV (`deps/mesa-inst`); the frame refactor exists only in
  `deps/mesa/build`, so tonight's build measures the PRs, not the swap.
- `tests/load_probe` fails under Wine on a backslash manifest path (environment).
- `victory-hle` 162 passed, 2 failed on this host: `net` (`WSAConnectByList` missing) and
  `xgamesave` (link limit) — not ours.
- `victory-loader` 83 passed after the input layer left (three tests went with it).

## Deferred Items

| Category | Item | Status | Deferred At | Milestone |
|----------|------|--------|-------------|-----------|
| Rendering | Frame generation HUD glitches (999.1) | Backlog | 2026-12-05 | — |
| Driver | Frame swap Stage 2+ | Next (feat/um-frame-swap) | 2026-12-06 | — |

## Session Continuity

Last session: 2026-12-06 18:45
Stopped at: the perf batch (#625 #677 #642 #643 #628 #676 #688) merged and built, then the
captured-pointer fix and its diagnostics built; the machine is being rebooted to rule out a
wedged XWayland/compositor cursor before testing again
Resume file: .planning/todos/pending/2026-12-06-pointer-visible-when-captured.md

After the reboot, `./run.sh play` and read the log for three new lines: `mouse capture acquired`,
`the title put a cursor on a captured window` (fires once per capture), and
`mouse capture not acquired` with its reason. Those three say whether the capture is held at
all, which is the question the previous run's log could not answer.
