//! Shared motion vocabulary for the egui desktop UI.
//!
//! All continuous motion is opt-out. Windows' "Show animations in Windows"
//! setting disables the breathing cover and drifting background, while the
//! short state transitions remain quick enough to read as immediate feedback.

use eframe::egui::{Color32, Context, Id};
use std::sync::OnceLock;

pub const PRESS_SECONDS: f32 = 0.09;
pub const FAST_SECONDS: f32 = 0.16;
pub const STANDARD_SECONDS: f32 = 0.22;
pub const EMPHASIZED_SECONDS: f32 = 0.32;
pub const BACKDROP_SECONDS: f32 = 0.70;
/// Page content eases in after navigation. No full-screen scrim is painted,
/// so a light theme cannot flash white between pages.
pub const PAGE_FADE_SECONDS: f32 = 0.20;
/// The now-playing overlay fades in and lifts a few pixels.
pub const PLAYER_ENTER_SECONDS: f32 = 0.32;
/// Native window tween when the mini player expands into the full window.
pub const MINI_EXPAND_SECONDS: f32 = 0.26;
/// Right-side drawers slide in and back out at this duration. Keeping it close
/// to the prototype's 340 ms makes the panel feel attached to the button.
pub const DRAWER_SECONDS: f32 = 0.34;
/// Toast entrance and exit. The hold time lives in the caller.
pub const TOAST_SECONDS: f32 = 0.16;

/// Cubic ease-out for one-shot entrances.
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

/// Zero-to-one drawer progress. The value keeps moving after `open` turns
/// false, which lets the caller paint the slide-out before removing the panel.
/// Reduced motion snaps to the target so no transient layer is shown.
pub fn drawer_progress(ctx: &Context, id: &str, open: bool) -> f32 {
    if reduce_motion() {
        return if open { 1.0 } else { 0.0 };
    }
    ctx.animate_bool_with_time(Id::new(id), open, DRAWER_SECONDS)
}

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

/// Animates the three colour channels separately so egui can retarget an
/// in-flight album change without a custom interpolation loop. Alpha is kept at
/// the target value: the palette colours are opaque, and animating alpha would
/// make a freshly opened player start transparent over the page below.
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
        target.a(),
    )
}
