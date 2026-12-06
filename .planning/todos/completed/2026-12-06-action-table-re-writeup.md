---
completed: 2026-12-06T15:25:00.000Z
created: 2026-12-06T14:53:49.458Z
title: Write up the input action table's layout from the image
area: docs
severity: major
files:
  - crates/victory-loader/src/vehicle.rs:12-18
  - crates/victory-hle/src/modules/gameinput.rs:108-125
---

## Problem

`vehicle.rs` asserts five things about the title's input action table —
`ACTION_COUNT = 0xab77bd4`, `ACTION_ARRAY = 0xab77bd8`, stride `0x160`,
the action's hash at `+0x128`, and its active flag as bit 1 of `+0x158` — and
none of them are written down anywhere but in that file's constants. The commit
that introduced them is marked `wip:` and says the offsets are unverified, which
is no longer true but is the last thing a reader sees.

All five were confirmed against `game_scarlett_master.exe` in the 2026-12-06
session (see `.planning/evidence/2026-12-06-input-action-table/`):

- `0xab77bd4` is the count: `movl 0x9a912f0(%rip),%eax # 0x14ab77bd4` at
  `0x1410e68de`, `0x1414052a8`, `0x14553ca49`.
- `0xab77bd8` is the array: `movq ... # 0x14ab77bd8`, 20 sites.
- stride `0x160`: `imulq $0x160,%rax,%rbx` then `addq $0x160,%rdi` loop at
  `0x1410e68f2`.
- `+0x158` bit 1 is active: `testb $0x2,0x158(%r15,%rdi)` at `0x1401d6446`;
  set and cleared by `orb $0x2,0x158(%rcx)` / `andb $-0x3,0x158(%rcx)` in
  `0x1401d6681`..`0x1401d6798`.
- `+0x128` is the name hash: the entry constructor at `0x14553ca40` loads it by
  index from the `.rdata` hash table (`movl (%r10,%rcx),%ebx`) and stores it
  (`movl %ebx,0x128(%rdi)`).

Also found: a capacity dword sits just before the count at `0xab77bd0`
(`cmpl 0x14ab77bd0,%ebp` in the append path), so the table is
`{u32 capacity; u32 count; void **array}` and grows while playing.

## Solution

Write `docs/RE-INPUT-ACTIONS.md`: the layout, the instruction excerpts, the
`.rdata` name-hash table (joaat of `INPUT_*`, dword entries from file
`0x6190058`), the method (`tools/xref.c` + `llvm-objdump` windows), and the
caveat that every offset is an RVA of one Xbox (Scarlett) build and must be
re-verified when the executable changes. Then drop the "unverified" caveat from
the `wip:` commit message's successor and point `vehicle.rs` at the doc.
