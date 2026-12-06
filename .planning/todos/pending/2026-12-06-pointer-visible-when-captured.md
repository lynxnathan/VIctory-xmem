---
created: 2026-12-06T18:10:00.000Z
title: The pointer stays on screen while the capture is held (XWayland)
area: input
severity: major
files:
  - crates/victory-hle/src/modules/gameinput/mouse.rs:165-200
  - crates/victory-hle/src/modules/gameinput/mouse.rs:310-320
  - crates/victory-hle/src/modules/lifecycle.rs:379-386
---

## Problem

Reported from play 2026-12-06, on a Wayland session with Wine on XWayland: the pointer is
still drawn over the captured client area — the wait cursor ("spinner") the title shows while
it loads can stay there after the world appears.

Two causes, both of which have to be fixed:

1. **`SetCursor(NULL)` is not "hide" through Wine on X11.** It becomes
   `XDefineCursor(win, None)`, which *inherits* the parent window's cursor. The compositor
   then draws that inherited cursor over the surface. On Windows `NULL` means "no cursor";
   on X11 `None` means "ask my parent". The window class cursor is an arrow
   (`host.rs:10320`), so the inherited one is visible.
2. **`WM_SETCURSOR` only fires when the pointer moves over the client area.** While the
   capture warps the pointer back to the centre, it never does, so the hook never runs. A
   cursor the title sets directly stays until the next move — which is why it "fixed itself"
   once and came back later.

## Solution

Applied and built (not yet confirmed in game): a 1x1 fully transparent cursor made with
`CreateCursor` and set wherever the capture hides the pointer — on acquire, in both
`WM_SETCURSOR` hooks (`mouse.rs`, `lifecycle.rs`), and re-asserted once per frame in
`mouse::read` when `GetCursor()` is not ours. A real cursor image cannot be inherited, so the
X11 inheritance path is closed; the per-frame check covers the title setting its own cursor
without a mouse move.

Verify after a restart: the pointer is absent in the world, comes back on Esc, and no spinner
survives the load. If it still shows, the next suspect is the compositor drawing the cursor for
the XWayland surface regardless of the window cursor (the fix then belongs in the Wine/XWayland
pointer-constraints path, not here).

## Update 2026-12-06 18:45 — still visible, rebooting to test

The blank cursor and the per-frame re-assert did not clear it: the pointer is still drawn.
Nothing in the run's log said whether the capture was held at all — `acquire` returned in
silence and only a toggle logged — so the next run now logs `mouse capture acquired`,
`mouse capture not acquired` with its reason, and one line when the title's cursor had to be
taken away. The machine is being rebooted first, to rule out a wedged XWayland/compositor
cursor state before reading those lines.

If the capture turns out never to be acquired on this session, the fix is to acquire on the
first frame the window is foreground rather than only at window creation, on a click, or on a
mouse move — all of which assume the window was already active when it was made.
