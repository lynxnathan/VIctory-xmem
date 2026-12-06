# Unified memory page probe

`tools/um-probe/run.sh` builds and runs a Vulkan program that drives the patched
RADV page API the way VIctory does, with no game and no Wine:

- open a pool of 32 × 64 KiB pages on the card;
- write a fresh pattern, move every page up, read them back, move them down, read
  them back — 200 times, so a frame reused before its copy lands shows up;
- move pages 1..31 up and down while page 0 is read in a loop, checking that an
  untouched page keeps its bytes.

It is the regression test for `radv_amdgpu_um_pool_place` (SET_PLACEMENT today, frame
swap next): a move that loses, duplicates or reorders a page fails here in a second
instead of during a run. Run it after any change to the page-move path; it must print
`PASS`. It uses the RADV built in `deps/mesa/build`, so `./setup.sh mesa` (or
`ninja -C deps/mesa/build`) first.
