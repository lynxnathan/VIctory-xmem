# Evidence: confirm dropped in a menu (2026-12-05)

**Scene**: mission gameplay menu / game save override menu (reached by playing; the user
identified it as "a particular one" that requires getting there in game). Its action table
showed `INPUT_GAME_MENU_ACCEPT`, `INPUT_GAME_MENU_CANCEL`, `INPUT_GAME_MENU_UP`,
`INPUT_GAME_MENU_DOWN` active while the play action was off.

**Reported**: A / confirm does nothing. Enter and LMB both tried.

**Build**: `fix/kbm-input` at 71a650f + debug trace, diagnostics profile (`PROFILE=diag`),
`VICTORY_LOG=keyboard_events=debug,gameinput=debug,...,info`.
**Log**: `local/run/kbm-input-live2.log` (not committed; slice below).

## Before

```
18:40:32.015  INFO  input context changed menu=true map=false wheel=false veh=false
                    menu_actions=["0x43dbf61f","0x308588e6","0x911cb09e","0x4403f97f"]
18:40:41.983  DEBUG key translated: context key=0xd kind=7 in_menu=true in_veh=false play=6 menu=4
18:40:41.983  WARN  key press dropped: no active action with a pad source key=0xd in_menu=true actions=10 held=0
18:40:42.583  WARN  key press dropped: no active action with a pad source key=0xd in_menu=true actions=10 held=0
18:40:42.535  DEBUG key released key=0xd held=0
```

- `0x43dbf61f` = `INPUT_GAME_MENU_ACCEPT`, `0x308588e6` = `INPUT_GAME_MENU_CANCEL`,
  `0x911cb09e` = `INPUT_GAME_MENU_UP`, `0x4403f97f` = `INPUT_GAME_MENU_DOWN`.
- The accept action was active on action-state **bit 3**; `resolve_active_sources` accepted
  bit 1 only, so none of Enter's ten actions resolved and the press was dropped.
- No `key=0x7c` (F13, LMB) event appears in the whole session: the click that re-locked the
  mouse capture had muted itself in `acquire` (`blocked` seeded from the held button, #383).

## After

```
18:59:08.250  DEBUG key translated: context key=0xd kind=7 in_menu=true in_veh=false play=6 menu=4
18:59:08.250  DEBUG key sent as its active action's pad source key=0xd action=0x43dbf61f source=0x3006 chord=1 value=1.0
```

The user confirmed the scene takes A after 745ab13 (bit-3 menus) and 8bf04a2 (capture
re-lock). The stand-in pad reading still showed `buttons=0x0` while the press was held: the
delivery asymmetry that Phase 4 (DEL-01) is for.

## Files

- `session-slice.txt` — 103 lines around the failure, ANSI stripped, GPU/stats noise removed
- Commits: `745ab13` (bit-3 in the three readers), `8bf04a2` (capture re-lock), `bc88d4a`
  (the trace that found both)
