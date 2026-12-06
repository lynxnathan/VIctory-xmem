# ReBAR and the card budget (coordination note, 2026-12-06)

## What the code does now

`crates/victory-gpu/src/um.rs`: `room = card - CARD_KEPT_FOR_HOST` (12 GiB), floored at
`CARD_FOR_TITLE_AT_LEAST` (1 GiB). `VICTORY_CARD_KEPT_MB` (cherry-picked from #369, `ac84a62`)
overrides the 12 GiB.

- 16 GiB card, default: room **4 016 MB**.
- 16 GiB card, `VICTORY_CARD_KEPT_MB=4096`: room **12 208 MB** (what this machine runs).
- 12 GiB card, default: `12272 - 12288` saturates → floor **1 024 MB** (issue #119: everything
  lands in GTT, `Not enough memory for command submission`, device removed 0x887A0005).
- Without ReBAR the whole path is moot: `card_memory` returns `None`, title memory stays in RAM.

## Measured here (RX 9070 XT 16 GiB, ReBAR on, BAR 0 = 16 GB)

Room 4 016 → 12 208 MB:
- demotion "for room" 2 565 → **0** in the residency line
- average unchanged in the 120 s runs (22.7 vs 23.1 at 4K; within scene noise)
- so the knob is a *tail* lever at best on 16 GiB, and a *boot-or-die* lever on 12 GiB

## The rule that fits both

```
kept = card / 4            // 25% to the host
room = max(card - kept, 1 GiB)
```

- 16 GiB → keep 4 GiB → 12 GiB room (exactly this machine's measured-good setting)
- 12 GiB → keep 3 GiB → 9 GiB room (issue #119 asks for ~9 GB)
- 8 GiB → keep 2 GiB → 6 GiB room

Issue #119 proposes the same shape (`card - card/4`, or `card - 4 GiB`) and asks for an env
override; #369 supplies the override. The gap is only the default: a fixed 12 GiB is a 16 GiB
card's number, and it is fatal on 12 GiB.

## Same-hardware evidence worth reusing (issue #591, RX 9070 XT + 5800X)

- `VICTORY_BVH_HARDWARE=1`: **+10% in the city** (16.4 → 18.1), +6% at spawn. We already run the
  default (hardware on, node test `on=true`).
- Ray tracing off: **+39% in the city** — larger than our +15% at Jason's house; scene-dependent.
- `VICTORY_PAGES=0`: **+4%** (16.4 → 17.0) — not yet A/B'd here; cheap to test.
- #533 (memo): a little help; #522/#551/#553/#555 and the CPU PR stack: no gain there.
