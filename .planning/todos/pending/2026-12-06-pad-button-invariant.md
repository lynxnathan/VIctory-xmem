---
created: 2026-12-06T15:20:00.000Z
updated: 2026-12-06T15:45:00.000Z
title: Pin the pad button table across its four sources
area: input
severity: minor
files:
  - crates/victory-hle/src/modules/gameinput.rs:47-59
  - crates/victory-hle/src/modules/gameinput.rs:86-87
  - crates/victory-hle/src/modules/gameinput.rs:1254-1261
  - crates/victory-hle/src/modules/gameinput/hid.rs:76-77
  - crates/victory-hle/src/modules/gameinput/hid.rs:245-260
---

## Problem

Reported from play on 2026-12-06: LB and RB acted inverted on a pad, and LB did nothing in
most menus. **Not reproduced.** After changing the title's own control settings the same pad
behaved correctly, so the observed inversion was most likely a title-side controller preset
being applied to a pad the title had identified differently than the player expected — not a
wrong bit in our tables.

That said, nothing in this tree would have caught a real inversion, and the same complaint will
come back. The button path has four sources that must agree bit for bit:

| source | table |
|---|---|
| XInput | `gameinput.rs:1254-1261` |
| Sony HID (DualShock 4, DualSense; USB and Bluetooth) | `hid.rs:76-77`, `sony_buttons` |
| generic HID | `hid.rs` `ButtonMap` (positional) |
| keyboard stand-in | `gameinput.rs:86-87` (Tab → LB, Q → RB) |

The API constants are correct for what we emulate — `deps/msvc/Windows Kits/10/Include/
10.0.26100/um/GameInput.h` gives `GameInputGamepadLeftShoulder = 0x400`,
`RightShoulder = 0x800`, and `gameinput.rs:54-55` matches. Triggers were checked the same day
and are right in all four paths (DualSense's triggers precede the sequence byte, the DualShock
4's follow the button bytes).

## Solution

One test, one table: every button and both triggers, asserted for each source, so that any
future inversion fails a test instead of a playtest. The existing per-source tests check
hand-picked buttons; the missing one checks that the four sources agree on the *whole* word.

Second half, cheap and worth it for exactly the combinatorial reason this report evaporated:
the in-game control preset decides what a shoulder press means, so evidence for any future
input report should name the preset alongside the scene and device. Record where the title keeps
that setting (its settings file under the game's data folder) and cite it in
`.planning/evidence/`.

The menu half — LB dead in menus — is unverified and unverifiable without a repro; if it returns,
the first check is which reading the menu class polls (action stream vs pad reading).
