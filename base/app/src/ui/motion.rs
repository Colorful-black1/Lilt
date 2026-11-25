//! Shared motion vocabulary for the egui desktop UI.
//!
//! All continuous motion is opt-out. Windows' "Show animations in Windows"
//! setting disables the breathing cover and drifting background, while the
//! short state transitions remain quick enough to read as immediate feedback.

use eframe::egui::{Color32, Context, Id};
use std::sync::OnceLock;

pub const PRESS_SECONDS: f32 = 0.13;
pub const FAST_SECONDS: f32 = 0.17;
pub const STANDARD_SECONDS: f32 = 0.23;
pub const EMPHASIZED_SECONDS: f32 = 0.32;
pub const BACKDROP_SECONDS: f32 = 0.90;

pub fn reduce_motion() -> bool {
    static REDUCE: OnceLock<bool> = OnceLock::new();
    *REDUCE.get_or_init(|| !animations_enabled())
}

#[cfg(windows)]
fn animations_enabled() -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn SystemParametersInfoW(
            action: u32,
            param: u32,
            data: *mut std::ffi::c_void,
            flags: u32,
        ) -> i32;
    }
    // SPI_GETCLIENTAREAANIMATION = 0x1042. The BOOL stays 1 if the query fails.
    let mut enabled: i32 = 1;
    // SAFETY: the pointer is valid for the duration of the call and the action
    // writes one BOOL into it.
    unsafe {
        SystemParametersInfoW(
            0x1042,
            0,
            &mut enabled as *mut i32 as *mut std::ffi::c_void,
            0,
        );
    }
    enabled != 0
}

#[cfg(not(windows))]
fn animations_enabled() -> bool {
    true
}

/// Animates the four colour channels separately so egui can retarget an
/// in-flight album change without a custom interpolation loop.
pub fn animated_color(ctx: &Context, id: &str, target: Color32, seconds: f32) -> Color32 {
    if reduce_motion() {
        return target;
    }
    let channel = |suffix: &str, value: u8| {
        ctx.animate_value_with_time(Id::new((id, suffix)), value as f32, seconds)
            .clamp(0.0, 255.0)
            .round() as u8
    };
    Color32::from_rgba_unmultiplied(
        channel("r", target.r()),
        channel("g", target.g()),
        channel("b", target.b()),
        channel("a", target.a()),
    )
}
