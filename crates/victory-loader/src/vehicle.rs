//! In a vehicle or on foot, from the title's own action table.
//!
//! The keyboard needs one bit of context to be a pad the way a player expects:
//! on foot W and S move, in a car they are the throttle and the brake (RT/LT),
//! as the console's pad has them. The title's table says which: its
//! `INPUT_VEH_ACCELERATE` action is active while the player is in a vehicle.
//! Nothing else is read and no key is translated here; this only answers
//! [`in_vehicle`], which the stand-in pad uses to shape W/S.
//!
//! Every offset below was verified against the title's own code — the count,
//! the array, the `0x160` stride, the hash at `+0x128` and the active flag at
//! `+0x158` — and the instructions that prove them are in
//! `docs/RE-INPUT-ACTIONS.md`. A different executable build moves them;
//! `tools/xref.c` re-finds each in about a second.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

/// The title's action table header, as offsets in the image: capacity, count,
/// pointer to `count` entries of `0x160` bytes. The array moves as it grows.
const ACTION_COUNT: usize = 0xab7_7bd4;
const ACTION_ARRAY: usize = 0xab7_7bd8;
/// The action whose activity means "in a vehicle": the joaat of
/// `INPUT_VEH_ACCELERATE`, the dword the title's `.rdata` name table holds for it.
const VEH_ACCELERATE: u32 = 0x5b9f_d4e2;

static IN_VEHICLE: AtomicBool = AtomicBool::new(false);

/// Whether the player is in a vehicle, as of the last look (50 ms).
pub fn in_vehicle() -> bool {
    IN_VEHICLE.load(Ordering::Relaxed)
}

/// Starts the look; `base` is the image the title was loaded at.
pub fn start(base: usize) {
    if base == 0 {
        return;
    }
    let _ = std::thread::Builder::new()
        .name("vehicle watch".into())
        .spawn(move || {
            let read32 = |at: usize| unsafe { std::ptr::read_volatile(at as *const u32) };
            let read = |at: usize| unsafe { std::ptr::read_volatile(at as *const usize) };
            loop {
                std::thread::sleep(Duration::from_millis(50));
                let count = read32(base + ACTION_COUNT) as usize;
                let array = read(base + ACTION_ARRAY);
                if count == 0 || array == 0 {
                    continue;
                }
                let driving = (0..count).any(|i| {
                    let action = array + i * 0x160;
                    read32(action + 0x128) == VEH_ACCELERATE && read32(action + 0x158) & 2 != 0
                });
                if IN_VEHICLE.swap(driving, Ordering::Relaxed) != driving {
                    tracing::debug!(driving, "vehicle: in a vehicle" );
                }
            }
        });
}
