# Roadmap: VIctory xmem — Keyboard & Mouse Input Reliability

## Overview

Prove where a KBM press dies before changing how it is delivered, then fix delivery in
layers: the context a key is resolved in, the two paths a press must reach (action stream and
pad reading), the mouse's own buttons and triggers, and the scripted scenes that read the pad.
Each layer gets an offline test with synthetic action tables, and each is checked in game
against a documented UAT matrix before the next begins.

Two fixes already landed on `fix/kbm-input` while gathering the first evidence, because the
trace named them outright: menus whose actions are active on bit 3 (`745ab13`) and the click
that re-locked the mouse capture and muted itself (`8bf04a2`). The phases below keep their
remaining work and verification.

## Phases

- [ ] **Phase 1: Trace and evidence** - A press can be followed from key to pad, and a failing session is reproducible evidence
- [ ] **Phase 2: Offline harness** - Synthetic action tables and a scene harness prove the delivery rules without the title
- [ ] **Phase 3: Context truth** - The context a press is resolved in is the context of that instant, and never resolves to nothing
- [ ] **Phase 4: Pad delivery and tap latching** - Every press reaches the pad reading too, short taps survive, and nothing is delivered twice
- [ ] **Phase 5: Mouse and triggers** - Mouse buttons carry the console pad's triggers and buttons in the reading, without double-firing
- [ ] **Phase 6: Scene audit and scripted scenes** - Every input consumer is named, and the scene classes that read the pad are covered
- [ ] **Phase 7: Device identity** - One stable pad: no prompt or icon churn caused by KBM input
- [ ] **Phase 8: UAT matrix** - The documented matrix passes before and after each fix, including the reported scene
- [ ] **Phase 9: Docs and branch triage** - The delivery model and trace are documented, and the unmerged input branches are resolved

## Phase Details

### Phase 1: Trace and evidence
**Goal**: Follow one press through every stage — relay input, context, resolved action, pad
source, what the title took, pad reading — and keep the session that fails as evidence.
**Depends on**: Nothing (first phase)
**Requirements**: TRACE-01, TRACE-02, TRACE-03
**Success Criteria** (what must be TRUE):
  1. `VICTORY_LOG=keyboard_events=debug,gameinput=debug,info` on a diagnostics build prints
     every key event, its context, the resolved action/source (or why it was dropped), and
     every change of the stand-in pad reading
  2. A tool turns one session log into a timeline that reads key → context → action → source →
     event → pad
  3. The first reported failure is stored under `.planning/evidence/` with route notes and the
     before/after press
**Plans**: 3 plans

Plans:
- [x] 01-01: Debug trace of key events, translation decisions, drops and pad readings (bc88d4a)
- [ ] 01-02: Log → input timeline tool
- [ ] 01-03: Evidence pack for the reported scene (game save override / mission gameplay menu)

### Phase 2: Offline harness
**Goal**: The delivery rules are testable without the title: synthetic action tables, bit-1 and
bit-3 menus, and a scene that replays keys into the resolver.
**Depends on**: Phase 1
**Requirements**: TEST-01, TEST-02, TEST-03
**Success Criteria** (what must be TRUE):
  1. Context classification and press resolution run against synthetic action tables in unit
     tests, including a menu whose accept is bit-3 only and a menu whose play action carries
     bit 3 too
  2. A harness replays key sequences and asserts both the pad events emitted and the pad
     reading that would be built from them
  3. Existing input tests stay green
**Plans**: TBD

### Phase 3: Context truth
**Goal**: A key-down is translated with the context of that instant, and never resolves to
nothing while an action it names is bound to a pad source.
**Depends on**: Phase 2
**Requirements**: CTX-01, CTX-02, CTX-03, CTX-05
**Success Criteria** (what must be TRUE):
  1. Menus whose actions are active on bit 3 confirm, in every reader, without a menu being
     called play (landed: 745ab13)
  2. A press at a context transition is not translated with the previous context, and the
     bound is measured
  3. When no active action resolves, the key's own actions that carry a pad source are tried
     before the press is reported dropped
  4. Context changes log the actions that decided them
**Plans**: TBD

### Phase 4: Pad delivery and tap latching
**Goal**: A press reaches the stand-in pad's reading as well as the action stream, survives a
tap shorter than the title's poll, and is never delivered twice.
**Depends on**: Phase 3
**Requirements**: DEL-01, DEL-02, DEL-03, DEL-06
**Success Criteria** (what must be TRUE):
  1. A held A from Enter, Space or LMB appears in the pad reading (buttons) as it does for a
     physical pad, and the reason for any remaining asymmetry is written where it lives
  2. A 20 ms tap delivered between two title frames is still seen by a scene polling the reading
  3. No scene sees one press as two
  4. Fidelity at 5–30 FPS matches 60 FPS
**Plans**: TBD

### Phase 5: Mouse and triggers
**Goal**: Mouse buttons appear as the console pad's triggers and button in the reading, and
clicks are never lost or doubled.
**Depends on**: Phase 4
**Requirements**: DEL-04, DEL-05
**Success Criteria** (what must be TRUE):
  1. LMB reads as RT, RMB as LT, MMB as R3 in the pad reading, while `F13..F17` keep the key
     bindings
  2. One click never resolves into two triggers
  3. A click that re-locks the capture is delivered (landed: 8bf04a2)
**Plans**: TBD

### Phase 6: Scene audit and scripted scenes
**Goal**: Every way the title reads input is named, and the scene classes that read the pad
(scripted scenes, minigames, dialogs) get what they read.
**Depends on**: Phase 5
**Requirements**: CTX-04, SCENE-01, SCENE-02, SCENE-03, SCENE-04
**Success Criteria** (what must be TRUE):
  1. An audit lists the input consumers (GameInput pad reading, keyboard device events, RAGE
     action table) and the scene classes that use each
  2. Confirm and cancel work in every menu class in the matrix, including the reported mission
     gameplay menu / save overrides
  3. Known pad-reading scenes still behave: binoculars zoom, first-mission boat, YES/NO footer
     dialogs
**Plans**: TBD

### Phase 7: Device identity
**Goal**: With one pad, the title sees the same pad before and after a physical pad connects,
and KBM input does not churn prompts or icons.
**Depends on**: Phase 6
**Requirements**: DEV-01
**Success Criteria** (what must be TRUE):
  1. Plugging a pad in mid-scene does not show the controller-disconnected screen or reset the
     input device the title uses
  2. A key that arrives as an action and in the pad reading does not flip the title's prompts
**Plans**: TBD

### Phase 8: UAT matrix
**Goal**: A documented matrix of scenes and presses passes, before and after the fixes, on a
release build at real frame rates.
**Depends on**: Phase 7
**Requirements**: UAT-01, UAT-02
**Success Criteria** (what must be TRUE):
  1. The matrix (scene, keys, expected) is committed under `.planning/uat/` and run for every
     phase that changes delivery
  2. The reported scene passes with KBM, and a physical pad shows no regression
**Plans**: TBD

### Phase 9: Docs and branch triage
**Goal**: The delivery model is documented, and every unmerged input branch has a verdict.
**Depends on**: Phase 8
**Requirements**: DOC-01, DOC-02
**Success Criteria** (what must be TRUE):
  1. `docs/CONTROLS.md` and `docs/DIAGNOSTICS.md` describe the trace and the two delivery paths
  2. `fix/controller-input`, `test/menu-input`, `pr448`, `fix/input-pad-model`,
     `fix/capture-relock-mutes-click`, `exp/pad-only-mouse` are folded, superseded, or closed
     with the reason recorded
**Plans**: TBD

## Performance workstream — Nadine

Not in the original phase list: the title's frame rate became the second half of the
work once input was delivered. Tracked here so both live in one timeline.

- [x] **N1: 40 fps at Jason's house** — measured levers: RT off (~15%), LOD 0.5 / cull 2.5
  (~11%), cap only with headroom (1% low 23 at 40 fps vs 27 at 30). Settings saved in
  `profiles/5800x-rx9070xt-32gb.conf`; evidence in
  `.planning/evidence/2026-12-05-perf-jasons-house/`.
- [x] **N2: the frame cap, once and for all** — the screen's rate from the first frame (login,
  videos, loading), a slower setting when one is asked; the title's own limiter patched with
  it. `frame_cap_ms()` tested; commit `31af38b5`.
- [x] **N3: the PR field** — triaged 178 open PRs; 9 merged clean onto `main` for the 60 fps
  branch (`feat/nadine-60`): #385 in-flight list cap, #596 residency sticky + kick split,
  #626 backlog staging, #650/#651 batching, #655/#665/#666 texture staging and handoff,
  #660 mesh lane counts. Conflicts refused (not guessed): #656/#662/#657/#659/#664/#562/#361.
- [ ] **N4: 60 fps with the same visuals** — the remaining structural cost (mesh/dispatch,
  texture staging) lands from upstream; measure with the perf-log protocol.
- [ ] **N5: frame swap** — `docs/DESIGN-UM-PAGE-MOVES.md` (kernel-cited), RADV frames in
  place (probe passes), Stage 2 swap+settle next, then the dependency chunk; gate is
  `tools/um-probe/` with the frame-reuse case.
- [ ] **N6: the hitch census** — `tools/session-fps.sh` to emit the perf-log fields
  (`p95`, `p99`, `1% low`, `frames >100ms`, landing waits) so any PR is comparable on tails.

## Backlog

### Phase 999.1: Frame generation HUD glitches (BACKLOG)

**Goal:** FidelityFX frame generation makes some HUD components glitch, blur, or show
vsync-like artefacts. Rendering work, not input; parked 2026-12-05 while KBM input reliability
is fixed.
**Requirements:** TBD
**Plans:** 0 plans

Plans:
- [ ] TBD (promote with /gsd:review-backlog when ready)

## Progress

**Execution Order:**
Phases execute in numeric order: 1 → 2 → 3 → 4 → 5 → 6 → 7 → 8 → 9

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Trace and evidence | 2/3 | In progress | - |
| 2. Offline harness | 0/TBD | Not started | - |
| 3. Context truth | 0/TBD | Not started | - |
| 4. Pad delivery and tap latching | 0/TBD | Not started | - |
| 5. Mouse and triggers | 0/TBD | Not started | - |
| 6. Scene audit and scripted scenes | 0/TBD | Not started | - |
| 7. Device identity | 0/TBD | Not started | - |
| 8. UAT matrix | 0/TBD | Not started | - |
| 9. Docs and branch triage | 0/TBD | Not started | - |
