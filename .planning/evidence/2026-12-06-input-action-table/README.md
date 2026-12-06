# Evidence: the input action table, 2026-12-06

Everyone agrees the stand-in pad's W/S needs one bit of context — in a car the keys are the
pedals, on foot they move. `crates/victory-loader/src/vehicle.rs` answered "in a car" by
reading the title's action table at hardcoded offsets, and those offsets were, until this
session, unverified: a `wip:` commit and a magic constant.

They are verified. This is the run that did it, so the next person can redo it instead of
trusting it.

## Question

Do `ACTION_COUNT = 0xab77bd4`, `ACTION_ARRAY = 0xab77bd8`, stride `0x160`, hash at `+0x128`,
and "active" as bit 1 of `+0x158` describe the title's action table, or does the feature
silently never fire?

## Image

`game_scarlett_master.exe`, 120,181,760 bytes, PE32+, image base `0x140000000`, `.text` RVA
`0x1000` (99,875,174 bytes). Read-only static analysis; the running title was not touched.

## Method

1. `llvm-objdump -d --section=.text` on the whole image and grep for the addresses — this
   **failed silently** because the address was typed as an RVA (`0xab77bd8`) where the
   disassembler prints a VA (`0x14ab77bd8`). One nibble, no hits, wrong conclusion.
2. `tools/xref.c` scans `.text` for RIP-relative displacements resolving into a target window.
   Fast, and it does not care where instruction boundaries are.
3. `llvm-objdump --start-address/--stop-address` around each hit to confirm the instruction.

## Result

```
$ ./xref game_scarlett_master.exe 0xab77bd4
0x1410e68e4 -> 0x14ab77bd4   ctx: 41 54 56 57 55 53 48 83 ec 20 8b 05  [f0 12 a9 09]
0x1410e68de: movl 0x9a912f0(%rip),%eax      ; count        (15 sites)

$ ./xref game_scarlett_master.exe 0xab77bd8
0x1401d6437 -> 0x14ab77bd8   ctx: 61 f7 c0 44 09 c2 89 14 88 4c 8b 3d  [a1 17 9a 0a]
0x1401d6430: movq 0x9a17a1(%rip),%r15       ; array        (115 sites)

$ ./xref game_scarlett_master.exe 0xab77bd0
0x14553ca62 -> 0x14ab77bd0   ctx: 0a 44 8a 35 bb d8 63 05 89 e8 3b 2d  [6e b1 63 05]
0x14553ca5c: cmpl 0x563b16e(%rip),%ebp      ; capacity     (4 sites)
```

The iteration, at `0x1410e68de` — the count, the array, the stride, and the per-entry call:

```asm
1410e68de: movl 0x9a912f0(%rip),%eax   # 0x14ab77bd4
1410e68e6: testq %rax,%rax
1410e68e9: je    0x1410e6913
1410e68eb: movq 0x9a912e6(%rip),%rdi   # 0x14ab77bd8
1410e68f2: imulq $0x160,%rax,%rbx
1410e68f9: movq %rdi,%rcx
1410e68fc: movl %esi,%edx
1410e68fe: callq 0x1410e6a40
1410e6903: addq $0x160,%rdi
1410e690a: addq $-0x160,%rbx
1410e6911: jne  0x1410e68f9
```

The flag `vehicle.rs` reads, tested and maintained by the title:

```asm
1401d6446: testb $0x2,0x158(%r15,%rdi)   ; active?      (reader)
1401d66b0: orb   $0x2,0x158(%rcx)        ; set
1401d6798: andb  $-0x3,0x158(%rcx)       ; clear
```

The hash at `+0x128`, loaded by index in the entry constructor:

```asm
14553c9a4: movq 0x70(%rsp),%r10
14553ca4f: movl (%r10,%rcx),%ebx         ; dword table, indexed
14553cb24: movl %ebx,0x128(%rdi)
14553cb2a: movw %bp,0x12c(%rdi)          ; and the index beside it
```

And the constant itself: `joaat("INPUT_VEH_ACCELERATE")` is `0x5b9fd4e2`, which occurs exactly
once in the 120 MB image — file `0x61902d4`, a dword in a `.rdata` table whose neighbours are
`INPUT_VEH_BRAKE`, `INPUT_VEH_HANDBRAKE`, `INPUT_VEH_EXIT`, `INPUT_VEH_AIM`, `INPUT_VEH_ATTACK`
at 4-byte stride. The title never compares against the literal; it indexes that table.

## Verdict

All five claims hold on this build. The feature's `+0x128` scan reaches the same data by a
different route than the title's own lookup — not wrong, just independent.

One inference remains unobserved at runtime: that the table the constructor reads `+0x128` from
*is* the `.rdata` joaat table (`%r10` is a parameter there, not a direct `.rdata` reference).
A single runtime log of `+0x128` beside `+0x12c` would close it.

Written up in `docs/RE-INPUT-ACTIONS.md`; the scanner is `tools/xref.c`.
