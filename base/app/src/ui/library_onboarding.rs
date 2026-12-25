use crate::app::LiltApp;
use crate::icons::{self, Icon};
use crate::model::{Page, SettingsTab};
use crate::theme::Palette;
use crate::widgets;
use eframe::egui::{self, RichText, Ui};

pub fn scan_feedback(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    if app.songs.is_empty() || app.scan_feedback_dismissed {
        return;
    }
    // Startup and file-watch refreshes keep the existing library on screen
    // without turning the scan into a banner. Only a finish with an error
    // reaches the branch below; manual rescans keep their progress.
    if app.scanning && app.scan_silent {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        if app.scanning {
            ui.spinner();
            ui.label(
                RichText::new(format!(
                    "{} {}",
                    app.t("Checking audio files:", "正在检查音频文件："),
                    app.scan_seen,
                ))
                .color(palette.muted),
            )
            .on_hover_text(&app.scan_path);
        } else if let Some(error) = app.scan_error.clone() {
            ui.label(
                RichText::new(app.t(
                    "Scan failed. Your previous library is still available.",
                    "扫描未完成，仍可使用上次的曲库。",
                ))
                .color(palette.text),
            )
            .on_hover_text(error);
            if widgets::ghost_button(ui, app.t("Retry", "重试"), Some(Icon::Refresh), palette)
                .clicked()
            {
                app.start_scan();
            }
        } else {
            // A finished scan needs no banner: the library is already on
            // screen and the counts stay in Settings. Keeping it here made
            // every launch ask for a manual dismiss.
            return;
        }
        let label = if app.scanning {
            app.t("Hide progress", "隐藏进度")
        } else {
            app.t("Dismiss", "收起")
        };
        if ui.button(label).clicked() {
            app.scan_feedback_dismissed = true;
        }
    });
}

pub fn empty_library(app: &mut LiltApp, ui: &mut Ui, palette: &Palette) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(24.0);
        let (rect, _) = ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
        icons::paint(ui.painter(), rect, Icon::Folder, palette.accent, 1.5);
        ui.add_space(12.0);
        let (title, body) = if app.scanning {
            (app.t("Finding your music", "正在查找你的音乐"), app.t(
                "Scanning your library folders. You can keep browsing while the scan runs.",
                "正在扫描曲库文件夹。扫描在后台进行，你可以继续浏览其他页面。",
            ))
        } else if app.scan_error.is_some() {
            (app.t("The scan could not finish", "扫描未能完成"), app.t(
                "Check that your music drive is connected and its folders are readable, then retry. Your personal data has been kept.",
                "请确认音乐所在磁盘已连接、文件夹可读取，再重新扫描。你的个人数据已保留。",
            ))
        } else if app.last_scan.is_some() {
            (app.t("No playable music found", "未找到可播放的音乐"), app.t(
                "The selected folders may be empty or excluded by your scan rules. Add a music folder, or check the folder and minimum-duration rules.",
                "所选文件夹可能没有音频，或被扫描规则过滤。请添加音乐文件夹，或检查文件夹与最短时长规则。",
            ))
        } else {
            (app.t("Start with your music", "从你的音乐开始"), app.t(
                "Choose a folder with local audio files. Lilt reads it on this device; your music files stay where they are.",
                "选择存放本地音频的文件夹。Lilt 只在本机读取，音乐文件保留在原来的位置。",
            ))
        };
        ui.heading(RichText::new(title).color(palette.text));
        ui.add_space(8.0);
        ui.label(RichText::new(body).color(palette.muted));
        if app.scanning {
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(format!("{} {}", app.t("Audio files checked:", "已检查音频文件："), app.scan_seen));
            });
        }
        if let Some(error) = &app.scan_error {
            ui.collapsing(app.t("Show details", "查看详情"), |ui| { ui.label(error); });
        }
        ui.add_space(16.0);
        ui.add_enabled_ui(!app.scanning, |ui| {
            ui.horizontal_wrapped(|ui| {
                if widgets::primary_button(ui, app.t("Add music folder", "添加音乐文件夹"), Some(Icon::Plus), palette).clicked() {
                    app.add_library_folder();
                }
                if widgets::ghost_button(ui, app.t("Rescan", "重新扫描"), Some(Icon::Refresh), palette).clicked() {
                    app.start_scan();
                }
            });
        });
        if widgets::ghost_button(ui, app.t("Check scan rules", "检查扫描规则"), Some(Icon::Settings), palette).clicked() {
            app.navigate(Page::Settings);
            app.settings_tab = SettingsTab::LibraryScan;
        }
        if !app.state.library_roots.is_empty() {
            ui.add_space(16.0);
            ui.label(RichText::new(app.t("Library folders", "曲库文件夹")).strong().color(palette.text));
            for root in &app.state.library_roots {
                ui.label(RichText::new(root).color(palette.muted));
            }
        }
    });
}
