# VIctory xmem — Keyboard & Mouse Input Reliability

## What This Is

A focused workstream inside VIctory xmem, the Linux/AMD reimplementation of the VIctory
loader for the Xbox build of the title. Keyboard-and-mouse (KBM) play must reach the title
exactly as a physical gamepad would, in every in-game context — menus and submenus, dialogs,
cutscenes, scripted scenes, minigames, the map, radial wheels, vehicles, low-framerate
scenes — so a press is never silently dropped. VIctory injects a stand-in pad and translates
keys into the title's own action bindings; this project makes that delivery correct and
verifiable rather than contextual guesswork.

## Core Value

Press A — or Enter, Space or the left mouse button where they stand for it — and it
confirms: in every scene, the first time, every time.

## Requirements

### Validated

<!-- Capabilities the current code already has; this project must not regress them. -->

- ✓ Raw keyboard events reach the title's keyboard device through the relay
  (`keyboard_events::relay`, forwarding on unless `VICTORY_KEYBOARD_EVENTS=0`) — existing
- ✓ Key → action-list → pad-source translation from `config/native-keys.default.txt`
  (`VICTORY_NATIVE_KEYS` reloads within 1 s) — existing
- ✓ Frame-synchronized mouse look to the right stick, mouse buttons as `F13..F17` keys,
  wheel notches as `WheelUp/WheelDown` with a 55 ms latch — existing
- ✓ Held keyboard axes mirrored into the stand-in pad reading (`held_axes`) — existing
- ✓ Arrow keys as the pad d-pad in play (`VICTORY_ARROWS_DPAD=0` restores actions) — existing
- ✓ Play/menu/map/wheel/vehicle classification from the live RAGE action table
  (`watch_menus`, 50 ms poll) — existing
- ✓ One always-present pad by default (`VICTORY_ONE_PAD=0` opts out), so plugging a pad does
  not show the controller-disconnected screen — existing
- ✓ Physical pads (XInput, Sony HID) with rumble — existing

### Active

- [ ] **TRACE-01** Debug-gated per-event input trace: relay input, context at key-down,
      resolved action and pad source/value, whether the title took the event, key releases,
      and the stand-in pad reading on change — with names, not only hex
- [ ] **TRACE-02** A log→timeline tool that turns one session into a readable input timeline
      (key → context → action → source → event → pad reading)
- [ ] **TRACE-03** Reproducible evidence for the failing scene: session log, route notes and
      the observed-vs-expected press recorded under `.planning/`
- [ ] **CTX-01** Menus whose actions are active on bit 3 are menus in every reader
      (`in_menu_now`, `action_active`, `resolve_active_sources`), without calling a menu play
- [ ] **CTX-02** No stale-context window at a transition: a key-down is translated with the
      context of that instant (today up to 50 ms stale), and the bound is measured
- [ ] **CTX-03** A key-down never resolves to nothing while an action it names is bound to a
      pad source: menu list, then play list, then the key's own actions that carry a source
- [ ] **CTX-04** Scripted scenes that take walking away stay play; scenes that poll the pad
      reading get pad input (regression: binoculars zoom, first-mission boat)
- [ ] **CTX-05** Context is observable: one log line per change with the actions that decided it
- [ ] **DEL-01** Every KBM button press reaches both paths the title uses — the action-source
      event stream and the stand-in pad button reading — with the asymmetry documented
- [ ] **DEL-02** Short taps are never lost: a press begun and ended between two title polls is
      held for a minimum window in the pad reading and/or delivered as a reliable edge
- [ ] **DEL-03** No duplicate presses: mirroring a key into the pad reading must not read as a
      second press (the `held_axes` "a button pressed twice is two presses" constraint)
- [ ] **DEL-04** Mouse buttons carry the console pad's triggers/buttons in the pad reading
      (LMB=RT, RMB=LT, MMB=R3) while keeping the F13..F17 bindings; no click resolves into two
      triggers
- [ ] **DEL-05** A click that re-locks the mouse capture is still delivered (re-derive the
      unmerged capture fix on current `main`)
- [ ] **DEL-06** Press fidelity is the same at 5–30 FPS as at 60 FPS
- [ ] **SCENE-01** Confirm works in every menu/submenu class: pause, settings, map, shop,
      YES/NO footer dialogs, phone, radial wheels, cutscene skip, mission pass/fail screens
- [ ] **SCENE-02** Confirm works in the reported scripted scene (exact scene recorded once
      reached; today the only known failure)
- [ ] **SCENE-03** Cancel/back (B / Backspace / Esc) works wherever confirm does
- [ ] **SCENE-04** An input-consumer audit names every way the title reads input (GameInput pad
      reading, keyboard device events, RAGE action table) and which scene classes use which
- [ ] **DEV-01** Device identity is stable: with one pad the title sees the same pad before and
      after a physical pad connects; prompts do not churn because a key arrived
- [ ] **TEST-01** Offline tests over synthetic action tables: context classification, bit-1/bit-3
      menus, press resolution fallbacks, tap latching, duplicate-press rules
- [ ] **TEST-02** A synthetic scene harness replays key sequences through the resolver and
      asserts emitted pad events and pad readings
- [ ] **TEST-03** Existing input tests stay green (`victory-hle` gameinput, `victory-loader`
      keyboard_events)
- [ ] **UAT-01** A documented UAT matrix (scene, keys, expected) run before and after each fix
- [ ] **UAT-02** The reported scene passes with KBM and no pad-path regression
- [ ] **DOC-01** `docs/CONTROLS.md` and `docs/DIAGNOSTICS.md` describe the trace and the
      delivery model
- [ ] **DOC-02** Unmerged input branches (`fix/controller-input`, `test/menu-input`, `pr448`,
      `fix/input-pad-model`, `fix/capture-relock-mutes-click`, `exp/pad-only-mouse`) triaged:
      folded, superseded, or closed with the reason

### Out of Scope

- Frame-generation HUD glitches (blurry/vsync-like) — parked as backlog 999.1; separate
  rendering work, not input
- Keyboard prompt movie / icons (`feat/kbm-icons`, parked commit) — artwork work
- DualSense haptics, adaptive triggers, PlayStation icons — untouched
- Controller-only behaviour changes — only where needed to keep pad paths working
- Performance, shader and pipeline work — untouched

## Context

**The title and the harness.** The title is the Xbox build of GTA VI. VIctory's HLE gives it
`gameinput.dll`: XInput pads, Sony pads over HID, a keyboard device, and (while no pad is
connected, or always with `VICTORY_ONE_PAD`, the default) one stand-in pad fed by the keyboard
and mouse. Two input models coexist:

1. **Native actions** (`native_input()`, on unless `VICTORY_NATIVE_INPUT=0`): the title's own
   keyboard device broadcasts key events; `keyboard_events::translate` resolves the key's
   action list to an action the title currently has active, reads that action's pad binding
   record, and replays the key as that pad source event (`0x3000..=0x3013`).
2. **Stand-in pad reading**: what `IGameInput::GetCurrentReading` returns. In native mode it is
   built from the mouse only plus `held_axes()` — *axes*, deliberately not buttons.

**The user's configuration:** `VICTORY_KBM_PC=1`; `VICTORY_NATIVE_INPUT` default (on);
`VICTORY_ONE_PAD` default (on); no custom `VICTORY_NATIVE_KEYS` (compiled-in
`config/native-keys.default.txt`). So the native path is live and the `PC_BUTTONS` fallback
table is dead code in this configuration.

**The reported failure (confirmed 2026-12-05):** "can't send A / confirm on certain scenes" —
a mission gameplay menu / game save override menu, reached by playing to it. The trace showed
Enter's press dropped with `no active action with a pad source`: the menu's
`INPUT_GAME_MENU_ACCEPT`/`CANCEL`/`UP`/`DOWN` were active, but the accept action carries its
active state on bit 3 and the resolver accepted bit 1 only (#73, #448). A left click in the
same session left no key event at all: the click that re-locked the capture had muted itself
(#383). Both are fixed on `fix/kbm-input` (745ab13, 8bf04a2); the scene now takes A from Enter
and from the mouse. Evidence: `.planning/evidence/2026-12-05-game-menu-confirm/`.

**Known failure mechanisms, from code and prior sessions:**

- `in_menu_now` and `action_active` test action state bit 1 only; menus that flag their
  actions on bit 3 are read as play, so a menu's keys are resolved against the play list —
  "a menu where A does nothing" (`test/menu-input`, `fix/controller-input`; #73, #448).
- Scenes that poll the pad reading see no keyboard buttons at all in native mode. The arrow
  keys were special-cased into the pad for exactly this reason (binoculars zoom, boat).
- The stand-in pad has no button latch: wheel notches and map zoom each got an ad-hoc 55 ms
  latch because 20–30 FPS polls miss them, but a key tap has no equivalent.
- `translate` resolves at key-down against the actions active *at that instant*; a press that
  lands before the title activates its action is dropped with no trace.
- `watch_menus` polls context every 50 ms, so a press at a transition can be translated with
  the previous context.
- The mouse buttons reach the title as keys and, on an unmerged branch, as triggers; a click
  re-locking the capture was muted by its own re-lock (#383).

**Prior work, unmerged.** `fix/controller-input` (0331db5, old base b2449c4): bit-3 menus,
mouse triggers, capture re-lock, `VICTORY_DEBUG_PAD`. `test/menu-input`: bit-3 plus triggers.
`pr448`: submenu acceptance. `fix/input-pad-model`: pad built whole, then reverted to
"keys are not duplicated into the pad" because pad-arriving keys flip the title's prompts.
`exp/pad-only-mouse`: pad carries the mouse only. `fix/capture-relock-mutes-click`: the
re-lock fix alone. None are on `main`.

**Branch:** `fix/kbm-input` off `main` (71a650f). `feat/kbm-icons` is parked with its WIP
committed as `cc72800`.

## Constraints

- **No proprietary data in the repository** — every test uses synthetic action tables and
  logs that contain only our own keys/ids, never game data. `cargo xtask policy` is
  authoritative.
- **One game run at a time** — a run is a systemd scope and holds the prefix, caches and the
  GPU; instrumented verification is manual and slow, so each run must be planned.
- **Windows target** — the code builds for `x86_64-pc-windows-msvc` under Wine; tests run
  through `./build.sh test` with the Windows SDK.
- **Debug/trace logs exist only in the diagnostics build** (`PROFILE=diag`,
  `--features diagnostics`); a release build caps logging at info.
- **Every claim needs evidence** — a trace line or a synthetic test; no guessing at title
  internals.
- **Physical pad paths must keep working** — the stand-in, XInput and HID paths share state.

## Key Decisions

| Decision | Rationale | Outcome |
|----------|-----------|---------|
| Work on `fix/kbm-input` off `main`, not on `feat/kbm-icons` | The icon work is parked art; input changes must be reviewable alone | — Pending |
| Fold the unmerged input branches as evidence, re-derive on current `main` | They carry validated causes (bit-3, capture, triggers) on a stale base | — Pending |
| Instrument first, behavior unchanged in the diagnostics phase | The failing press must be attributed to a stage before touching delivery | — Pending |
| Diagnostics build for traces, release build for frame-rate fidelity | Trace needs debug/trace; FPS behavior needs the real profile | — Pending |
| Treat failures as delivery-model bugs, not title bugs, until proven otherwise | Every known case has had a delivery explanation | ✓ Good — the first scene was two delivery bugs |
| Accept a menu action's bit-3 active state only in menus | The play action carries bit 3 too while a menu is open, so accepting it everywhere would call a menu play | ✓ Good — the reported scene confirms |

## Evolution

This document evolves at phase transitions and milestone boundaries.

**After each phase transition**:
1. Requirements invalidated? → Move to Out of Scope with reason
2. Requirements validated? → Move to Validated with phase reference
3. New requirements emerged? → Add to Active
4. Decisions to log? → Add to Key Decisions
5. "What This Is" still accurate? → Update if drifted

**After each milestone**:
1. Full review of all sections
2. Core Value check — still the right priority?
3. Audit Out of Scope — reasons still valid?
4. Update Context with current state

---
*Last updated: 2026-12-05 after initialization*
