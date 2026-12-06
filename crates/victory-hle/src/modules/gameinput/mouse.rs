//! Keyboard and mouse as the stand-in pad: raw mouse motion becomes the right
//! stick on the frame the title reads, the buttons become the pad's triggers
//! and clicks, and the keys come from the table in `gameinput.rs`.
//!
//! Frame-synchronized RAGE/GTA mouse-to-stick integration:
//! - Raw `WM_INPUT` mouse deltas accumulate continuously across all OS/USB packets
//!   without being drained or decayed by the 8 ms background GameInput poll thread.
//! - On each game frame (`IGameInput::GetCurrentReading`), `sample_for_frame()`
//!   consumes the full integrated delta over actual frame `dt`, coalescing multiple
//!   same-frame subsystem queries (`< 4 ms`) so camera and HUD see the same input.
//! - Re-centers the hidden cursor when locked so XWayland/Hyprland never hits
//!   window borders, with automatic `GetCursorPos` warp fallback if raw input is
//!   absent.
//! - `F2` / `` ` `` / `F6` toggles mouse lock; `Esc` releases it; clicking
//!   inside re-locks.

use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_F2, VK_F6, VK_LBUTTON, VK_MBUTTON, VK_OEM_3, VK_RBUTTON,
};
use windows_sys::Win32::UI::Input::{
    GetRawInputData, MOUSE_MOVE_ABSOLUTE, MOUSE_VIRTUAL_DESKTOP, RAWINPUT, RAWINPUTDEVICE,
    RAWINPUTHEADER, RID_INPUT, RIM_TYPEMOUSE, RegisterRawInputDevices,
};
use windows_sys::Win32::UI::WindowsAndMessaging as wm;
use windows_sys::core::w;

use super::{KeyState, PadState, RIGHT_STICK, keyboard_pad, lock, merged};

/// Mouse look sensitivity multiplier (`VICTORY_MOUSE_SENS`, default `1.0`).
pub(super) fn sensitivity() -> f32 {
    static SCALE: LazyLock<f32> = LazyLock::new(|| {
        std::env::var("VICTORY_MOUSE_SENS")
            .ok()
            .and_then(|s| s.trim().parse::<f32>().ok())
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(1.0)
    });
    *SCALE
}

/// Invert vertical mouse look (`VICTORY_MOUSE_INVERT_Y=1`).
fn invert_y() -> bool {
    static INVERT: LazyLock<bool> =
        LazyLock::new(|| std::env::var_os("VICTORY_MOUSE_INVERT_Y").is_some_and(|v| v == "1"));
    *INVERT
}

/// Frame-synchronized mouse-to-right-stick integrator.
/// Accumulates every mouse packet between actual game `GetCurrentReading` frames,
/// coalesces repeated queries within the same frame (< 4 ms), and maps angular
/// velocity through RAGE's inner stick deadzone (~0.16) with a smooth power curve.
#[derive(Default)]
struct Motion {
    pending: [f32; 2],
    velocity: [f32; 2],
    last_stick: [f32; 2],
    sampled: Option<Instant>,
    last_raw: Option<Instant>,
    idle_frames: u8,
}

impl Motion {
    fn add(&mut self, dx: f32, dy: f32, now: Instant, from_raw: bool) {
        if dx != 0.0 || dy != 0.0 {
            self.pending[0] += dx;
            self.pending[1] -= dy;
            if from_raw {
                self.last_raw = Some(now);
            }
        }
    }

    fn reset(&mut self) {
        self.pending = [0.0; 2];
        self.velocity = [0.0; 2];
        self.last_stick = [0.0; 2];
        self.idle_frames = 0;
    }

    /// Consumes accumulated mouse deltas once per game frame. Multiple queries
    /// within 4 ms (same game frame across RAGE camera/HUD subsystems) receive
    /// the exact same stick vector instead of draining to zero.
    fn sample_frame(&mut self, now: Instant, sens: f32, invert: bool) -> [f32; 2] {
        if let Some(prev) = self.sampled
            && now.duration_since(prev) < Duration::from_millis(4)
        {
            return self.last_stick;
        }
        let dt = self
            .sampled
            .replace(now)
            .map_or(0.033, |t| now.duration_since(t).as_secs_f32())
            .clamp(0.008, 0.150);

        let mut deltas = std::mem::take(&mut self.pending);
        if invert {
            deltas[1] = -deltas[1];
        }
        deltas[0] *= sens;
        deltas[1] *= sens;

        let moved = deltas[0] != 0.0 || deltas[1] != 0.0;
        if !moved {
            self.idle_frames = self.idle_frames.saturating_add(1);
            if self.idle_frames >= 2 {
                self.velocity = [0.0; 2];
                self.last_stick = [0.0; 2];
                return [0.0; 2];
            }
            // One brief half-decay frame bridges slight USB/Wayland packet jitter
            // before stopping cleanly with zero drift.
            self.velocity[0] *= 0.35;
            self.velocity[1] *= 0.35;
        } else {
            self.idle_frames = 0;
            // Convert integrated pixels over this frame into normalized angular velocity.
            let target_x = deltas[0] / (dt * 1050.0);
            let target_y = deltas[1] / (dt * 1050.0);
            let blend = 0.72_f32;
            self.velocity[0] += blend * (target_x - self.velocity[0]);
            self.velocity[1] += blend * (target_y - self.velocity[1]);
        }

        let [x, y] = self.velocity;
        let len = x.hypot(y);
        if len < 0.004 {
            self.last_stick = [0.0; 2];
            return [0.0; 2];
        }
        // RAGE camera stick deadzone (~0.16) + slightly sub-linear response curve so
        // fine micro-aim crosses deadzone smoothly while fast flicks hit full speed.
        let shaped = len.min(1.0).powf(0.85);
        let gain = (0.16 + 0.84 * shaped) / len;
        self.last_stick = [(x * gain).clamp(-1.0, 1.0), (y * gain).clamp(-1.0, 1.0)];
        self.last_stick
    }
}

#[derive(Default)]
struct Capture {
    window: usize,
    clip: Option<RECT>,
    center: Option<POINT>,
    pending_warp: Option<(i32, i32, Instant)>,
    motion: Motion,
    raw_delta: (i32, i32),
    absolute: Option<(usize, i32, i32)>,
    blocked: u8,
}

static CAPTURE: LazyLock<Mutex<Capture>> = LazyLock::new(|| Mutex::new(Capture::default()));
/// Logged once per capture when the title's own cursor had to be taken away:
/// that is the case a captured window must not show, and the one worth
/// knowing about in a log.
static REASSERTED: AtomicBool = AtomicBool::new(false);
static WANTED: AtomicBool = AtomicBool::new(true);
static RAW: OnceLock<bool> = OnceLock::new();

/// The invisible cursor a captured window shows.
///
/// `SetCursor(NULL)` means "no cursor" on Windows, but through Wine on X11 it
/// becomes `XDefineCursor(win, None)`, which *inherits* the parent window's
/// cursor rather than hiding anything — and under XWayland the compositor then
/// draws that inherited cursor over the client area. That is why a captured
/// window keeps a pointer, and why the wait cursor the title shows while it
/// loads can stay on screen after the world appears. A real, fully transparent
/// cursor image has no such ambiguity: the window owns it and nothing is drawn.
fn blank() -> wm::HCURSOR {
    static BLANK: OnceLock<usize> = OnceLock::new();
    let handle = *BLANK.get_or_init(|| {
        // SAFETY: a 1x1 monochrome cursor with zeroed AND and XOR planes is
        // fully transparent. Made once and kept for the process.
        (unsafe {
            wm::CreateCursor(
                std::ptr::null_mut(),
                0,
                0,
                1,
                1,
                [0u8; 4].as_ptr().cast(),
                [0u8; 4].as_ptr().cast(),
            )
        }) as usize
    });
    handle as wm::HCURSOR
}

/// Hides the pointer inside our client area: the captured window's cursor.
pub(in crate::modules) fn hide_cursor() {
    // SAFETY: a cursor this thread's window may show.
    unsafe { wm::SetCursor(blank()) };
}

/// Whether the capture owns the pointer (the title hides the cursor then).
pub(in crate::modules) fn captured() -> bool {
    lock(&CAPTURE).window != 0
}

pub(in crate::modules) fn install(hwnd: HWND) {
    // SAFETY: window creation calls us with a live title window. A child
    // cannot own pointer capture.
    unsafe {
        if wm::GetAncestor(hwnd, wm::GA_ROOT) != hwnd {
            return;
        }
    }
    RAW.get_or_init(|| {
        let mouse = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 2,
            dwFlags: 0,
            hwndTarget: null_mut(),
        };
        // SAFETY: one device descriptor of the advertised size.
        let ok =
            unsafe { RegisterRawInputDevices(&mouse, 1, size_of::<RAWINPUTDEVICE>() as u32) } != 0;
        if !ok {
            tracing::warn!(
                "could not register foreground raw mouse input; using cursor-warp fallback"
            );
        }
        ok
    });
    acquire(hwnd);
}

fn mouse_buttons() -> u8 {
    // SAFETY: queries of physical mouse button state (LMB, RMB, MMB, X1, X2).
    unsafe {
        u8::from(GetAsyncKeyState(VK_LBUTTON.into()) < 0)
            | (u8::from(GetAsyncKeyState(VK_RBUTTON.into()) < 0) << 1)
            | (u8::from(GetAsyncKeyState(VK_MBUTTON.into()) < 0) << 2)
            | (u8::from(GetAsyncKeyState(0x05) < 0) << 3)
            | (u8::from(GetAsyncKeyState(0x06) < 0) << 4)
    }
}

fn clip_to_client(hwnd: HWND) -> Option<(RECT, POINT)> {
    let mut rect = RECT::default();
    let mut start = POINT::default();
    // SAFETY: a live title window; the rectangles and points are writable.
    unsafe {
        if wm::GetClientRect(hwnd, &mut rect) == 0 || rect.right <= 1 || rect.bottom <= 1 {
            return None;
        }
        let mut end = POINT {
            x: rect.right,
            y: rect.bottom,
        };
        if ClientToScreen(hwnd, &mut start) == 0 || ClientToScreen(hwnd, &mut end) == 0 {
            return None;
        }
        let bounds = RECT {
            left: start.x,
            top: start.y,
            right: end.x,
            bottom: end.y,
        };
        let center = POINT {
            x: (bounds.left + bounds.right) / 2,
            y: (bounds.top + bounds.bottom) / 2,
        };
        let _ = wm::ClipCursor(&bounds);
        Some((bounds, center))
    }
}

fn recenter(center: POINT) -> POINT {
    // SAFETY: repositions cursor inside our focused clipped client area and
    // reads back the actual position (DPI / Wayland safe).
    unsafe {
        let _ = wm::SetCursorPos(center.x, center.y);
        let mut actual = center;
        if wm::GetCursorPos(&mut actual) != 0 {
            actual
        } else {
            center
        }
    }
}

fn acquire(hwnd: HWND) {
    if !WANTED.load(Relaxed) {
        return;
    }
    // SAFETY: queries of the foreground and the supplied window.
    if unsafe {
        wm::GetForegroundWindow() != hwnd
            || wm::GetAncestor(hwnd, wm::GA_ROOT) != hwnd
            || wm::IsIconic(hwnd) != 0
    } {
        // Why a capture was refused is the first thing to read in a log when
        // the pointer stays on screen: the per-frame hide only runs captured.
        tracing::debug!(
            foreground = unsafe { wm::GetForegroundWindow() } == hwnd,
            root = unsafe { wm::GetAncestor(hwnd, wm::GA_ROOT) } == hwnd,
            iconic = unsafe { wm::IsIconic(hwnd) } != 0,
            "mouse capture not acquired"
        );
        return;
    }
    let mut state = lock(&CAPTURE);
    if state.window == hwnd as usize {
        return;
    }
    let Some((clip, center)) = clip_to_client(hwnd) else {
        tracing::debug!("mouse capture not acquired: no client area");
        return;
    };
    let anchor = recenter(center);
    *state = Capture {
        window: hwnd as usize,
        clip: Some(clip),
        center: Some(anchor),
        blocked: mouse_buttons(),
        ..Capture::default()
    };
    // An integer flag on our own window, then the invisible cursor.
    hide_cursor();
    REASSERTED.store(false, Relaxed);
    tracing::info!("mouse capture acquired; the pointer is hidden while it holds");
}

fn release(hwnd: HWND) {
    let mut state = lock(&CAPTURE);
    if state.window != hwnd as usize || hwnd.is_null() {
        return;
    }
    // SAFETY: the rectangle is writable and we clear only our own clip/properties.
    unsafe {
        let mut current = RECT::default();
        if let Some(ours) = state.clip
            && wm::GetClipCursor(&mut current) != 0
            && (current.left, current.top, current.right, current.bottom)
                == (ours.left, ours.top, ours.right, ours.bottom)
        {
            wm::ClipCursor(null());
        }
        if wm::GetForegroundWindow() == hwnd {
            wm::SetCursor(wm::LoadCursorW(null_mut(), wm::IDC_ARROW));
        }
    }
    state.motion.reset();
    *state = Capture::default();
}

fn toggle_capture(hwnd: HWND) {
    let captured = !WANTED.fetch_xor(true, Relaxed);
    if captured {
        acquire(hwnd);
    } else {
        release(hwnd);
    }
    tracing::info!(captured, "mouse look capture toggled");
}

fn raw_motion(hwnd: HWND, handle: LPARAM) -> bool {
    let mut state = lock(&CAPTURE);
    if state.window != hwnd as usize {
        return false;
    }
    let mut packet = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    // SAFETY: WM_INPUT supplied the handle, and packet is a fixed-size, aligned mouse buffer.
    let read = unsafe {
        GetRawInputData(
            handle as _,
            RID_INPUT,
            (&raw mut packet).cast(),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        )
    };
    if read == u32::MAX
        || read
            < (size_of::<RAWINPUTHEADER>() + size_of::<windows_sys::Win32::UI::Input::RAWMOUSE>())
                as u32
        || packet.header.dwType != RIM_TYPEMOUSE
    {
        return false;
    }
    // SAFETY: the header selects the mouse member.
    let mouse = unsafe { packet.data.mouse };
    let (x, y) = (mouse.lLastX, mouse.lLastY);
    let now = Instant::now();
    // Ignore synthetic WM_INPUT packets Wine/XWayland may emit right after
    // SetCursorPos warps the hidden cursor back to the client center.
    if mouse.usFlags & MOUSE_MOVE_ABSOLUTE == 0
        && let Some((wx, wy, at)) = state.pending_warp
    {
        if now.duration_since(at) > Duration::from_millis(50) {
            state.pending_warp = None;
        } else if (x - wx).abs() <= 2 && (y - wy).abs() <= 2 && (wx != 0 || wy != 0) {
            state.pending_warp = None;
            return true;
        }
    }
    let (dx, dy) = if mouse.usFlags & MOUSE_MOVE_ABSOLUTE == 0 {
        state.absolute = None;
        (x as f32, y as f32)
    } else {
        let device = packet.header.hDevice as usize;
        let last = state.absolute.replace((device, x, y));
        let Some((previous, px, py)) = last else {
            return true;
        };
        if previous != device {
            return true;
        }
        let (w, h) = if mouse.usFlags & MOUSE_VIRTUAL_DESKTOP != 0 {
            (wm::SM_CXVIRTUALSCREEN, wm::SM_CYVIRTUALSCREEN)
        } else {
            (wm::SM_CXSCREEN, wm::SM_CYSCREEN)
        };
        // SAFETY: read-only desktop metrics.
        unsafe {
            (
                (x - px) as f32 * wm::GetSystemMetrics(w) as f32 / 65535.0,
                (y - py) as f32 * wm::GetSystemMetrics(h) as f32 / 65535.0,
            )
        }
    };
    state.motion.add(dx, dy, now, true);
    state.raw_delta.0 = state.raw_delta.0.saturating_add(dx.round() as i32);
    state.raw_delta.1 = state.raw_delta.1.saturating_add(dy.round() as i32);
    // Keep the hidden cursor away from client borders under XWayland/Hyprland so
    // relative motion never stalls against a screen edge.
    if let Some(clip) = state.clip {
        let center = POINT {
            x: (clip.left + clip.right) / 2,
            y: (clip.top + clip.bottom) / 2,
        };
        let mut pos = POINT::default();
        // SAFETY: query + recenter inside our focused clipped client area.
        if unsafe { wm::GetCursorPos(&mut pos) } != 0
            && ((pos.x - center.x).abs() > 48 || (pos.y - center.y).abs() > 48)
        {
            let actual = recenter(center);
            state.pending_warp = Some((actual.x - pos.x, actual.y - pos.y, Instant::now()));
            state.center = Some(actual);
        }
    }
    true
}

pub(in crate::modules) fn window_message(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> Option<LRESULT> {
    match msg {
        wm::WM_INPUT if raw_motion(hwnd, lp) => {
            // SAFETY: raw input handled above; Windows requires foreground input cleanup.
            return Some(unsafe { wm::DefWindowProcW(hwnd, msg, wp, lp) });
        }
        wm::WM_SETFOCUS => acquire(hwnd),
        wm::WM_ACTIVATE if (wp as u16) != wm::WA_INACTIVE as u16 => acquire(hwnd),
        wm::WM_ACTIVATEAPP if wp == 0 => release(hwnd),
        wm::WM_KILLFOCUS | wm::WM_ENTERSIZEMOVE => release(hwnd),
        wm::WM_LBUTTONDOWN | wm::WM_RBUTTONDOWN => {
            WANTED.store(true, Relaxed);
            let relock = {
                let state = lock(&CAPTURE);
                state.window == hwnd as usize && state.motion.last_raw.is_none()
            };
            if relock {
                release(hwnd);
            }
            acquire(hwnd);
            if relock {
                // A click that re-locks the capture muted itself: `acquire`
                // seeds `blocked` with the buttons held at that instant, which
                // on Xwayland (no raw motion arrives) is the click asking for
                // the re-lock. `read` and `read_native` then mask it out until
                // released, so the first press after every click did nothing —
                // the mouse dying at the start of a run (#383), and one trigger
                // reading dead while the other worked.
                let trigger = if msg == wm::WM_RBUTTONDOWN { 0b10 } else { 0b01 };
                lock(&CAPTURE).blocked &= !trigger;
            }
        }
        wm::WM_MOUSEMOVE => {
            if WANTED.load(Relaxed) && lock(&CAPTURE).window != hwnd as usize {
                acquire(hwnd);
            }
        }
        wm::WM_NCDESTROY => {
            release(hwnd);
            // SAFETY: remove the properties while the title window still exists.
            unsafe {
                wm::RemovePropW(hwnd, w!("victory.pc_controls"));
                wm::RemovePropW(hwnd, w!("victory.driving_keys"));
            }
        }
        wm::WM_EXITSIZEMOVE => acquire(hwnd),
        wm::WM_SIZE if wp == wm::SIZE_MINIMIZED as usize => release(hwnd),
        wm::WM_MOVE | wm::WM_SIZE => {
            let mut state = lock(&CAPTURE);
            if state.window == hwnd as usize {
                if let Some((clip, center)) = clip_to_client(hwnd) {
                    state.clip = Some(clip);
                    state.center = Some(recenter(center));
                }
            }
        }
        wm::WM_KEYDOWN if wp == 0x1B && lp & (1 << 30) == 0 => {
            if WANTED.swap(false, Relaxed) {
                release(hwnd);
                tracing::info!(captured = false, "mouse look capture released on Esc");
            }
        }
        wm::WM_KEYDOWN
            if wp == usize::from(VK_F6)
                || wp == usize::from(VK_F2)
                || wp == usize::from(VK_OEM_3) =>
        {
            if lp & (1 << 30) == 0 {
                toggle_capture(hwnd);
            }
            return Some(0);
        }
        wm::WM_SETCURSOR
            if (lp as u16) == wm::HTCLIENT as u16 && lock(&CAPTURE).window == hwnd as usize =>
        {
            hide_cursor();
            return Some(1);
        }
        _ => (),
    }
    None
}

fn mouse_pad(pressed: u8, right_x: f32, right_y: f32) -> PadState {
    PadState {
        right_x,
        right_y,
        // The console pad's own meaning, whatever the context: LMB is RT
        // (shoot, gas), RMB is LT (aim, brake-reverse), MMB is R3.
        right_trigger: f32::from(pressed & 1),
        left_trigger: f32::from((pressed >> 1) & 1),
        buttons: if pressed & 4 != 0 { RIGHT_STICK } else { 0 },
        ..PadState::default()
    }
}

/// The stand-in pad now: the keys' buttons and sticks, and the mouse's look,
/// buttons and triggers, from the capture's last state.
pub(super) fn read(keys: &[KeyState]) -> PadState {
    let keyboard = keyboard_pad(keys);
    let mut state = lock(&CAPTURE);
    let window = state.window as HWND;
    // SAFETY: only the focused title receives physical mouse inputs.
    if window.is_null() || unsafe { wm::GetForegroundWindow() } != window {
        return keyboard;
    }
    // The title sets its own cursor — the wait cursor while it loads, an
    // arrow when it believes the pointer is free — and `WM_SETCURSOR` only
    // fires when the pointer moves over the client area. A cursor the title
    // sets directly would therefore stay on screen until the next move, which
    // is what leaves a spinner on a captured window. Put ours back on every
    // frame the capture is held: cheap, and the only place that sees every
    // frame the title draws.
    // SAFETY: the thread that owns the window, which is the one that polls.
    if unsafe { wm::GetCursor() } != blank() {
        if !REASSERTED.swap(true, Relaxed) {
            tracing::info!(
                "the title put a cursor on a captured window; hiding it every frame from here"
            );
        }
        hide_cursor();
    }
    let now = Instant::now();
    // Fallback cursor-warp delta path if WM_INPUT hasn't fired recently (e.g.
    // Wayland/XWayland without relative-pointer raw input).
    let raw_quiet = state
        .motion
        .last_raw
        .is_none_or(|t| now.duration_since(t) > Duration::from_millis(250));
    if raw_quiet && let Some(clip) = state.clip {
        let center = POINT {
            x: (clip.left + clip.right) / 2,
            y: (clip.top + clip.bottom) / 2,
        };
        let mut pos = POINT::default();
        // SAFETY: query cursor position inside our focused window.
        if unsafe { wm::GetCursorPos(&mut pos) } != 0 {
            let anchor = state.center.unwrap_or(center);
            let (dx, dy) = ((pos.x - anchor.x) as f32, (pos.y - anchor.y) as f32);
            if dx != 0.0 || dy != 0.0 {
                state.motion.add(dx, dy, now, false);
                state.center = Some(recenter(center));
            }
        }
    }
    let held = mouse_buttons();
    state.blocked &= held;
    let pressed = held & !state.blocked;
    // Preserve last sampled right stick so 8 ms background polls never zero out
    // the camera stick between game frames.
    let [right_x, right_y] = state.motion.last_stick;
    merged(keyboard, mouse_pad(pressed, right_x, right_y))
}

pub(super) fn sample_for_frame(base: PadState) -> PadState {
    let mut state = lock(&CAPTURE);
    let window = state.window as HWND;
    // SAFETY: foreground window query.
    if window.is_null() || unsafe { wm::GetForegroundWindow() } != window {
        return base;
    }
    let [right_x, right_y] = state
        .motion
        .sample_frame(Instant::now(), sensitivity(), invert_y());
    // Replace only the right stick if the keys were not holding it, otherwise
    // keep whichever has larger magnitude.
    let mut pad = base;
    if right_x.abs() >= pad.right_x.abs() {
        pad.right_x = right_x;
    }
    if right_y.abs() >= pad.right_y.abs() {
        pad.right_y = right_y;
    }
    pad
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_sync_motion_integrates_and_coalesces_same_frame_reads() {
        let t0 = Instant::now();
        let mut m = Motion::default();
        m.add(10.0, -5.0, t0, true);
        m.add(14.0, -7.0, t0 + Duration::from_millis(10), true);
        let first = m.sample_frame(t0 + Duration::from_millis(33), 1.0, false);
        assert!(first[0] > 0.16 && first[1] > 0.16);
        // Same-frame query (< 4 ms later) sees identical stick deflection.
        let same_frame = m.sample_frame(t0 + Duration::from_millis(34), 1.0, false);
        assert_eq!(same_frame, first);
        // Stopping cleanly returns to zero after one decay bridge frame.
        let _bridge = m.sample_frame(t0 + Duration::from_millis(66), 1.0, false);
        let stopped = m.sample_frame(t0 + Duration::from_millis(100), 1.0, false);
        assert_eq!(stopped, [0.0, 0.0]);
    }
}
