# The input action table, in the image

[Back to README](../README.md)

`crates/victory-loader/src/vehicle.rs` reads the title's input action table to answer one
question — is the player in a vehicle — so that W/S can be the pedals in a car and movement on
foot. Every offset it uses was found by hand in a disassembler and, until this page, was written
down nowhere but in that file's constants.

This records what the offsets are, the instructions that prove each one, and how to check them
again when the executable changes.

Everything here is an **image RVA**. At runtime the address is `image.base() + rva`, which is
what `vehicle.rs` does with the base the loader reports; it is not a fixed virtual address,
because the loader may map the image anywhere.

## The image these were verified against

| | |
|---|---|
| file | `game_scarlett_master.exe` (Xbox/Scarlett build) |
| size | 120,181,760 bytes |
| format | PE32+, x86-64 |
| image base | `0x140000000` |
| `.text` | RVA `0x1000`, `0x5f3f966` bytes |
| `.rdata` | RVA `0x5f41000` |
| `.data` | RVA `0x67e2000` |

**These RVAs belong to that build.** A title update that changes any of the code below moves
them. `tools/xref.c` (below) re-finds them in about a second; doing that after every update is
cheaper than debugging a feature that silently stopped firing.

## The table

A three-word header in `.data`, then a pointer to a heap array of fixed-size entries:

```
0xab77bd0  u32   capacity
0xab77bd4  u32   count
0xab77bd8  ptr   array            count entries of 0x160 bytes each
```

Capacity and count are adjacent, and something that appends an entry compares the count against
the capacity and grows the array first — so the array moves while the title runs. **Re-read the
pointer every time; never cache it.**

Evidence:

- count — `movl 0x9a912f0(%rip),%eax  # 0x14ab77bd4` at `0x1410e68de` (15 candidate sites in
  `.text`)
- capacity — `cmpl 0x563b16e(%rip),%ebp  # 0x14ab77bd0` in the append path at `0x14553ca5c`
  (4 sites)
- array — `movq 0x9a912e6(%rip),%rdi  # 0x14ab77bd8` at `0x1410e68eb` (115 candidate sites)
- stride — `imulq $0x160,%rax,%rbx` at `0x1410e68f2`, `0x1401d641e`, `0x14544ace9`

The canonical iteration, which is also the shape `vehicle.rs` copies:

```asm
1410e68de: movl  0x9a912f0(%rip),%eax   # count
1410e68e6: testq %rax,%rax
1410e68e9: je    .done
1410e68eb: movq  0x9a912e6(%rip),%rdi   # array
1410e68f2: imulq $0x160,%rax,%rbx       # count * stride
1410e68f9: movq  %rdi,%rcx
1410e68fc: movl  %esi,%edx
1410e68fe: callq 0x1410e6a40            # per-entry
1410e6903: addq  $0x160,%rdi
1410e690a: addq  $-0x160,%rbx
1410e6911: jne   .loop
```

## An entry

Only some fields are reconstructed. The entry constructor (`0x14553ca40`) initialises all of
these; the five small vectors are inline-buffer containers (`{count, pointer}` with the buffer
right after it), which is why the record is as wide as it is.

| offset | type | what it is | evidence |
|---|---|---|---|
| `+0x000`, `+0x018`, `+0x030`, `+0x080`, `+0x0d0` | vector | `{u64 count, ptr}`, inline buffer at `+0x10, +0x28, +0x40, +0x90, +0xe0` | constructor stores |
| `+0x110` | 16 bytes | copied from `.rdata` at `0x14617aca0` | `vmovdqu` in constructor |
| `+0x120` | u32 | `1` | constructor |
| `+0x124` | u32 | `0` | constructor |
| `+0x128` | u32 | **the action's name hash** | see below |
| `+0x12c` | u16 | the action's index | constructor |
| `+0x12e`, `+0x12f` | u8 | unknown | constructor |
| `+0x130` | ptr | `0` at construction | constructor |
| `+0x158` | u8 | **flags; bit 1 (`0x2`) = active**, bit 3 (`0x8`) also used | see below |
| `+0x160` | | end of record | stride |

Active-ness is the field `vehicle.rs` reads, and the title tests, sets and clears it:

```asm
1401d6446: testb $0x2,0x158(%r15,%rdi)   ; the action's flag byte
1401d6452: je    .skip                   ; not active -> no event
...
1401d6681: orb   $0x8,0x158(%rsi)        ; another meaning, not reconstructed
1401d66b0: orb   $0x2,0x158(%rcx)        ; set active
1401d6798: andb  $-0x3,0x158(%rcx)       ; clear active (and $~0x2)
```

`0x1401d63e0` is the best entry point to read: it walks a list of `u16` action indices, skips
the ones already in a bitmap, and for each newly active one calls `0x1401d6660` and then tests
`+0x158 & 2` before dispatching an event.

### The name hash at `+0x128`

The constructor takes the index of the new entry in `%eax`, scales it by `0x160`, and then fills
`+0x128` with a dword read from a table keyed by that index:

```asm
14553ca4f: movl (%r10,%rcx),%ebx        ; hash of the action at this index
...
14553cb1f: callq 0x141a16f80
14553cb24: movl %ebx,0x128(%rdi)        ; -> entry+0x128
14553cb2a: movw %bp,0x12c(%rdi)         ; index as u16
```

That table is in `.rdata`: consecutive dwords, each a **joaat** of the action's name. Verified
members, as file offsets (add the section delta to get an RVA):

| file offset | action | joaat |
|---|---|---|
| `0x6190058` | `INPUT_LOOK_LR` | `0xa987235f` |
| `0x619005c` | `INPUT_LOOK_UD` | `0xd2047988` |
| `0x6190100` | `INPUT_SPRINT` | `0x8ffc75d6` |
| `0x6190104` | `INPUT_JUMP` | `0xd9d0e1c0` |
| `0x6190108` | `INPUT_ENTER` | `0xcefd9220` |
| `0x6190110` | `INPUT_AIM` | `0xf84fa74f` |
| `0x6190144` | `INPUT_MOVE_LR` | `0x4d8fb4c1` |
| `0x6190148` | `INPUT_MOVE_UD` | `0xfda83190` |
| `0x61902c8` | `INPUT_VEH_AIM` | `0xd7cafcef` |
| `0x61902cc` | `INPUT_VEH_ATTACK` | `0xf4330038` |
| **`0x61902d4`** | **`INPUT_VEH_ACCELERATE`** | **`0x5b9fd4e2`** |
| `0x61902d8` | `INPUT_VEH_BRAKE` | `0x6e1f639b` |
| `0x61902e4` | `INPUT_VEH_EXIT` | `0xfefab9b4` |
| `0x61902e8` | `INPUT_VEH_HANDBRAKE` | `0x65d24c98` |
| `0x6190668` | `INPUT_FRONTEND_PAUSE` | `0xd82e0bd2` |
| `0x6190670` | `INPUT_FRONTEND_ACCEPT` | `0xc7b5340a` |
| `0x6190674` | `INPUT_FRONTEND_CANCEL` | `0x156f7119` |

The order is grouped — look, movement, vehicle, frontend — which is what an index enum sorted
by category looks like, not an alphabetical hash table. The dword for
`INPUT_VEH_ACCELERATE` is the constant in `vehicle.rs`. Note that the literal `0x5b9fd4e2`
appears **once in the whole image** (that `.rdata` dword): the title never compares against it
inline, it indexes this table. The stand-in pad's scan of `+0x128` is therefore an independent
route to the same value, not a copy of the title's own lookup.

joaat, for recomputing any other name:

```
h = 0
for c in name.lower(): h = (h + c); h = (h + (h << 10)); h ^= (h >> 6)     // u32 throughout
h = (h + (h << 3)); h ^= (h >> 11); h = (h + (h << 15))
```

## What is proven, and what is not

Proven by the title's own code: the header layout at `0xab77bd0`, the `0x160` stride, the
active flag at `+0x158` bit 1, and that `+0x128` is filled from an index-keyed dword table.

Strong inference, not yet observed at runtime: that the table `+0x128` is filled from **is** the
`.rdata` joaat table. The index key and the values match, but the load's base register (`%r10`)
is a parameter of the constructor, not a direct `.rdata` reference — one runtime log of
`entry+0x128` next to `entry+0x12c` would settle it.

Not reconstructed: the contents of the five vectors, the `+0x110` block, `+0x12e`/`+0x12f`, the
flag bits other than 1 and 3, and whether the whole table is rebuilt on a mode change. Nothing
in this tree depends on those.

## Re-verifying on a new build

```sh
cc -O2 -o xref tools/xref.c

# the count, the array and the capacity
./xref game_scarlett_master.exe 0xab77bd4
./xref game_scarlett_master.exe 0xab77bd8
./xref game_scarlett_master.exe 0xab77bd0

# a candidate, in context (HIT is the address xref printed)
llvm-objdump -d --no-show-raw-insn --start-address=HIT-16 --stop-address=HIT+16 \
    game_scarlett_master.exe
```

A hit is a *candidate*: the scan assumes every byte offset could be a displacement, so the
printed context bytes are there to be checked. A real one reads as `mov`/`lea` with a
RIP-relative memory operand whose disp32 is the last four bytes.

When an updated executable moves the table, the check is: the struct still holds
`capacity, count, ptr` in that order, the iteration still multiplies by `0x160`, and the entry
still has a `u32` at `+0x128` that equals the joaat of `INPUT_VEH_ACCELERATE`. All three are one
`xref` pass and one disassembly window each.
