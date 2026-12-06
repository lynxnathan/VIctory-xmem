# 01-01 — Trace, evidence, and what it found

**Landed:** `bc88d4a` (trace: every key event, translation decision, drop, pad reading on
change), `745ab13` (bit-3 menus, since superseded), `8bf04a2` (capture re-lock), `ad9b6e4`
(one pad, −2 868 lines net), `31af38b5` (frame cap), plus the evidence packs:
`.planning/evidence/2026-12-05-game-menu-confirm/` and
`.planning/evidence/2026-12-05-perf-jasons-house/`.

**What the trace found:** Enter dropped in a game-menu because the accept action was active on
state bit 3 while the resolver read bit 1; LMB never arrived because the click that re-locked
the capture muted itself. Both fixed, then made moot: the action layer was deleted and the
keyboard/mouse now build the stand-in pad's state directly.

**Not done in this phase:** the log→timeline tool (the trace made it unnecessary for the first
bug), and the UAT matrix (tracked as UAT-01).
