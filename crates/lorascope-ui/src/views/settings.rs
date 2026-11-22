use crate::theme::Theme;
use egui::{RichText, Ui};

pub struct SettingsView;

impl SettingsView {
    pub fn show(ui: &mut Ui, db_path: &mut String) {
        ui.vertical(|ui| {
            ui.label(
                RichText::new("Application Settings")
                    .size(16.0)
                    .strong()
                    .color(Theme::TEXT_PRIMARY),
            );
            ui.separator();
            ui.add_space(8.0);

            egui::Frame::new()
                .fill(Theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(6)
                .inner_margin(14)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("Data Storage & Persistence")
                            .strong()
                            .size(13.0)
                            .color(Theme::ACCENT_CYAN),
                    );
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.label("SQLite Database Path:");
                        ui.add(egui::TextEdit::singleline(db_path).desired_width(280.0));
                    });

                    ui.add_space(10.0);
                    ui.label(
                        RichText::new("Visual Appearance")
                            .strong()
                            .size(13.0)
                            .color(Theme::ACCENT_CYAN),
                    );
                    ui.label("Theme: Dark Engineering Analyzer (Active)");
                });
        });
    }
}
