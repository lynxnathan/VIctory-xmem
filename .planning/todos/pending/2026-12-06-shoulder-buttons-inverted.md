---
created: 2026-12-06T15:20:00.000Z
title: LB and RB act inverted, and LB does nothing in most menus
area: input
severity: major
files:
  - crates/victory-hle/src/modules/gameinput.rs:47-59
  - crates/victory-hle/src/modules/gameinput.rs:86-87
  - crates/victory-hle/src/modules/gameinput.rs:1257-1258
  - crates/victory-hle/src/modules/gameinput/hid.rs:76-77
---

## Problem

Reported from play 2026-12-06: on a pad, **LB and RB act inverted**, and **LB does not
work at all in most menus**. Everything else on the pad behaves.

The bit values themselves are correct for the API we emulate — `GameInput.h` in
`deps/msvc/Windows Kits/10/Include/10.0.26100/um/` says:

```
GameInputGamepadLeftShoulder    = 0x00000400,
GameInputGamepadRightShoulder   = 0x00000800,
```

and `gameinput.rs:54-55` uses exactly that. So the defect is not "wrong constant" in the
obvious sense. Candidates, in the order worth checking:

1. **The title's own GameInput → action mapping may put 0x400 on the action a player calls
   RB.** If so, every path is inverted identically and the fix is in our mapping tables
   (`gameinput.rs:1257-1258` for XInput, `hid.rs:76-77` for Sony pads, `gameinput.rs:86-87`
   for the keyboard stand-in), not in the API constants.
2. **LB is being consumed before the menus see it.** Menus may read the shoulder as an
   *action* (`INPUT_FRONTEND_LB`) from the action table rather than from the pad reading,
   so a pad button that reaches only the reading is invisible to them — which would look
   exactly like "inverted in play, dead in menus".
3. The Sony/basic HID path (`sony_buttons`, second report byte `0x01`/`0x02`) is correct for
   a DualShock 4, but not for every pad the `ButtonMap` admits; one of the FP/DPAD-ish
   mappings may swap 4 and 5.

## Solution

Settle (1) statically before touching code: `tools/xref.c` and `llvm-objdump` can find the
title's own mapping table — the code that reads a `GameInputGamepadButtons` bit and selects a
RAGE action. The bit is the immediate `0x400`/`0x800`; the action is a joaat the
`docs/RE-INPUT-ACTIONS.md` method already resolves. If the title really does call 0x400 "RB",
our tables flip and nothing else changes; if it does not, the bug is in (2) or (3).

Then add the test this has never had: one table, asserting the exact bit for every button on
every source (XInput, Sony HID, generic HID, keyboard stand-in), so an inversion cannot be
introduced silently again. That test is the "clean up the input code for real" part — the
button path has four tables and one of them is currently unchecked.

The menu half (LB dead in menus) is verified in game, in the scenes the UAT matrix will name,
because it depends on which reading the menu class polls.
