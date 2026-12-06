# Requirements: VIctory xmem — Keyboard & Mouse Input Reliability

**Defined:** 2026-12-05
**Core Value:** Press A — or Enter, Space or the left mouse button where they stand for it — and it confirms: in every scene, the first time, every time.

## v1 Requirements

### Diagnostics

- [ ] **TRACE-01**: A debug-gated input trace records, per event: relay input (key, kind,
  value, forwarded), the context at key-down (play/menu/map/wheel/vehicle and the actions
  that decided it), the resolved action and pad source/value, whether the title took the
  event, key releases, and the stand-in pad reading on change — with key and action names
  where known
- [ ] **TRACE-02**: A tool turns one session log into a readable input timeline
  (key → context → action → source → event → pad reading), so a failing press is located by
  inspection, not hand-grepping
- [ ] **TRACE-03**: Reproducible evidence for the failing scene is recorded under
  `.planning/`: session log, route notes, the observed and the expected press

### Context Detection

- [ ] **CTX-01**: Menus whose actions are active on bit 3 are recognised as menus by every
  reader (`in_menu_now`, `action_active`, `resolve_active_sources`), while the play action's
  bit 3 does not turn a menu into play
- [ ] **CTX-02**: A key-down is translated with the context of that instant — no stale
  window at a transition — and the bound is measured and documented
- [ ] **CTX-03**: A key-down never resolves to nothing while an action the key names is bound
  to a pad source: try the menu list, then the play list, then the key's own actions that
  carry a pad source
- [ ] **CTX-04**: Scripted scenes that take walking away stay play, and scenes that poll the
  pad reading receive pad input (regression: binoculars zoom, first-mission boat)
- [ ] **CTX-05**: Every context change logs one line carrying the actions that decided it

### Press Delivery

- [ ] **DEL-01**: Every KBM button press reaches both paths the title uses — the action-source
  event stream and the stand-in pad's button reading — and the reason for any remaining
  asymmetry is documented where it lives
- [ ] **DEL-02**: A press begun and ended between two title polls is not lost: it is held for
  a minimum window in the pad reading and/or delivered as a reliable edge
- [ ] **DEL-03**: Mirrored presses are not duplicated: a key in the pad reading does not read
  as a second press of the same button
- [ ] **DEL-04**: Mouse buttons carry the console pad's triggers and buttons in the pad
  reading (LMB=RT, RMB=LT, MMB=R3) while keeping the `F13..F17` key bindings, and no click
  resolves into two triggers
- [ ] **DEL-05**: A click that re-locks the mouse capture is still delivered to the title
- [ ] **DEL-06**: Press fidelity at 5–30 FPS matches 60 FPS (same presses delivered, no
  spurious ones)

### Scenes

- [ ] **SCENE-01**: Confirm works in every menu/submenu class: pause, settings, map, shop,
  YES/NO footer dialogs, phone, radial wheels, cutscene skip, mission pass/fail
- [ ] **SCENE-02**: Confirm works in the reported scene — the mission gameplay menu / game
  save override menu whose `INPUT_GAME_MENU_*` actions are active on bit 3 — and in the
  scripted scenes reached only by playing
- [ ] **SCENE-03**: Cancel/back (B / Backspace / Esc) works wherever confirm does
- [ ] **SCENE-04**: An audit names every input consumer in the title (GameInput pad reading,
  keyboard device events, RAGE action table) and which scene classes read which

### Device Identity

- [ ] **DEV-01**: Device identity is stable: with one pad the title sees the same pad before
  and after a physical pad connects, and KBM input does not make prompts or icons churn

### Tests

- [ ] **TEST-01**: Offline tests over synthetic action tables cover context classification,
  bit-1/bit-3 menus, press-resolution fallbacks, tap latching and duplicate-press rules
- [ ] **TEST-02**: A synthetic scene harness replays key sequences through the resolver and
  asserts the emitted pad events and the pad readings built from them
- [ ] **TEST-03**: Existing input tests stay green (`victory-hle` gameinput,
  `victory-loader` keyboard_events)

### Verification

- [ ] **UAT-01**: A documented UAT matrix (scene, keys, expected) is run before and after each
  fix phase
- [ ] **UAT-02**: The reported scene passes with KBM, and the physical-pad paths show no
  regression

### Documentation & Rollout

- [ ] **DOC-01**: `docs/CONTROLS.md` and `docs/DIAGNOSTICS.md` describe the trace and the
  delivery model (one pad; keys as actions and as the pad reading)
- [ ] **DOC-02**: The unmerged input branches (`fix/controller-input`, `test/menu-input`,
  `pr448`, `fix/input-pad-model`, `fix/capture-relock-mutes-click`, `exp/pad-only-mouse`) are
  triaged: folded, superseded, or closed with the reason recorded

### Performance (Nadine)

- [x] **PERF-01**: At Jason's house, the measured levers are known and their cost quantified
  (RT ~15%, draw distance ~11%, cap-with-headroom)
- [x] **PERF-02**: The frame cap is the screen's own rate from the first frame, and a setting
  only when it is slower; the title's limiter is patched with it
- [x] **PERF-03**: The perf PR field is triaged; 9 PRs merged and building on one branch,
  conflicts refused rather than guessed
- [ ] **PERF-04**: 60 fps with the same visuals, from upstream's structural work, measured
  with `docs/perf-log.md`'s protocol
- [ ] **PERF-05**: Page moves no longer fence the shared root reservation (frame swap:
  Stage 2 swap+settle, Stage 3 dependency, probe extended for frame reuse)
- [ ] **PERF-06**: A hitch census (`p95`, `p99`, `1% low`, `frames >100ms`, landing waits)
  that any PR can be compared with

## v2 Requirements

Deferred, not in the current roadmap.

### Delivery Hardening

- **DELV-01**: A press budget/latency report per session (presses delivered, dropped,
  latched) printed at exit for field diagnosis
- **DELV-02**: Per-scene delivery policy table driven by configuration, not code, if more
  scene classes turn out to need their own rule

## Out of Scope

| Feature | Reason |
|---------|--------|
| Frame-generation HUD glitches (blurry / vsync-like) | Rendering work, parked as backlog 999.1 |
| Keyboard prompt movie / icons | Parked `feat/kbm-icons` commit; artwork, not input |
| DualSense haptics, adaptive triggers, PlayStation icons | Separate subsystem, untouched here |
| Controller-only behavior changes | Only as required to keep pad paths working |
| Performance and shader work | No input dependency |

## Traceability

| Requirement | Phase | Status |
|-------------|-------|--------|
| TRACE-01 | Phase 1 | Pending |
| TRACE-02 | Phase 1 | Pending |
| TRACE-03 | Phase 1 | Pending |
| TEST-01 | Phase 2 | Pending |
| TEST-02 | Phase 2 | Pending |
| TEST-03 | Phase 2 | Pending |
| CTX-01 | Phase 3 | Pending |
| CTX-02 | Phase 3 | Pending |
| CTX-03 | Phase 3 | Pending |
| CTX-05 | Phase 3 | Pending |
| DEL-01 | Phase 4 | Pending |
| DEL-02 | Phase 4 | Pending |
| DEL-03 | Phase 4 | Pending |
| DEL-06 | Phase 4 | Pending |
| DEL-04 | Phase 5 | Pending |
| DEL-05 | Phase 5 | Pending |
| CTX-04 | Phase 6 | Pending |
| SCENE-01 | Phase 6 | Pending |
| SCENE-02 | Phase 6 | Pending |
| SCENE-03 | Phase 6 | Pending |
| SCENE-04 | Phase 6 | Pending |
| DEV-01 | Phase 7 | Pending |
| UAT-01 | Phase 8 | Pending |
| UAT-02 | Phase 8 | Pending |
| DOC-01 | Phase 9 | Pending |
| DOC-02 | Phase 9 | Pending |

**Coverage:**
- v1 requirements: 26 total
- Mapped to phases: 26
- Unmapped: 0 ✓

---
*Requirements defined: 2026-12-05*
*Last updated: 2026-12-05 after initial definition*
