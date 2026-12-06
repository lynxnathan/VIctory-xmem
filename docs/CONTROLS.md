# Controls

[Back to README](../README.md)

Keyboard, mouse and a controller all drive the same stand-in pad, and the title
sees a pad: one layout, no modes. What each key is on the pad is fixed, and the
title's own bindings decide what that means in play, in menus, in vehicles, in
cutscenes and in scripted scenes.

Prompts are the pad's (controller glyphs) for now.

### Keys

| Keys | Pad |
|---|---|
| W/A/S/D | Left stick (in a vehicle: W/S are the pedals, RT/LT, as LMB/RMB are) |
| I/J/K/L | Right stick |
| Up, Down, Left, Right arrows | D-pad up, down, left, right |
| M | D-pad up |
| Z | D-pad down |
| G | D-pad left |
| E | D-pad right |
| Enter, Left Shift, Right Shift | A |
| Backspace, R | B |
| Space, X | X |
| F | Y |
| Tab | LB |
| Q | RB |
| Left Ctrl, Right Ctrl | L3 |
| C, Caps Lock, H | R3 |
| Esc, P | Menu |
| V | View |

### Mouse

| Input | Pad |
|---|---|
| Motion (while locked) | Right stick |
| Left button | RT (shoot, gas) |
| Right button | LT (aim, brake-reverse) |
| Middle button | R3 |
| `F2`, backtick/tilde or `F6` | Toggles mouse lock |
| Esc | Releases the mouse (and is Menu) |

`VICTORY_MOUSE_SENS` scales mouse look; `VICTORY_MOUSE_INVERT_Y=1` inverts Y.

The menus are the console's: use the keyboard there (arrows, Enter, Backspace).

### DualSense (`VICTORY_DUALSENSE=1`)

- Light bar, adaptive triggers and actuator haptics, as sent by the PS5 build.
- Two PS5-only behaviours are ported: the R2 throttle notch in vehicles, and
  how a single rumble strength is split between the two motors.
- Rumble adds to the haptics.
- Light bar and trigger output goes through `/dev/hidrawN`, which **must be
  writable by you** (Steam's udev rules do this).
- Haptics use channels 3 and 4 of the controller's USB audio device.
- `VICTORY_DUALSENSE_ICONS_PATH` points at PlayStation button prompts and a
  DualSense controller picture built from your own copies with
  [`tools/dualsense-icons.py`](../tools/dualsense-icons.py). See
  [PlayStation button prompts](DUALSENSE-ICONS.md). Without it the Xbox icons
  stay.
- **Haptics need wired USB.** Light bar and triggers over Bluetooth are untested.

### DualShock 4 (`VICTORY_DUALSHOCK=1`)

Light bar colours only, over USB or Bluetooth. No adaptive triggers or actuator
haptics.

`VICTORY_RUMBLE_GAIN` and `VICTORY_DUALSENSE_RUMBLE=0` apply to both Sony
controllers.
