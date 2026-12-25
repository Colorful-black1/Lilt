//! Full-window Listening Room entry point (R1 approved design lives in
//! `crate::ui::r1_room`; module kept so `dialogs::now_playing` callers and
//! external references stay stable).

pub fn now_playing(app: &mut crate::app::LiltApp, ctx: &eframe::egui::Context) {
    crate::ui::r1_room::room(app, ctx);
}
