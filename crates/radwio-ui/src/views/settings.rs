// SettingsView — DB path, theme info, and update checking

use crate::theme::Theme;
use crate::widgets::{card, section_header, status_pill, Status};
use egui::{RichText, Ui};

pub struct SettingsView;

impl SettingsView {
    pub fn show(ui: &mut Ui, db_path: &mut String, update_info: &UpdateInfo) {
        let p = Theme::p();
        ui.vertical(|ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Settings")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                status_pill(ui, &update_info.current_version, Status::Neutral);
            });
            ui.add_space(24.0);

            card(ui, |ui| {
                section_header(ui, "", "Database & Storage", None);
                ui.label(
                    RichText::new("radwio persists all experiment data to a local SQLite database.")
                        .size(12.0)
                        .color(p.text_secondary),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("SQLite Path").size(13.0).color(p.text_secondary));
                    ui.add(egui::TextEdit::singleline(db_path).desired_width(260.0));
                });
            });

            ui.add_space(8.0);

            card(ui, |ui| {
                section_header(ui, "", "Visual Theme", None);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Active Theme").size(13.0).color(p.text_secondary));
                    status_pill(ui, "Dark Instrument", Status::Accent);
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Single-accent engineering palette. Status colors only on status elements. No emoji icons.")
                        .size(12.0)
                        .color(p.text_secondary),
                );
            });

            // Update checking section
            ui.add_space(8.0);
            card(ui, |ui| {
                section_header(ui, "", "Update", None);
                ui.label(
                    RichText::new("Check for newer releases on GitHub")
                        .size(12.0)
                        .color(p.text_secondary),
                );
                ui.add_space(6.0);
                if ui.button("Check for updates").clicked() {
                    // The update logic is handled in the app; this is just a placeholder
                    // for the UI state.
                };
                ui.add_space(6.0);
                if !update_info.latest_version.is_empty() {
                    let status = if update_info.latest_version == update_info.current_version {
                        Status::Neutral
                    } else {
                        Status::Accent
                    };
                    status_pill(ui, &format!("Available: {}", update_info.latest_version), status);
                }
                if let Some(ref error) = update_info.error {
                    ui.label(RichText::new(format!("Error: {error}")).color(p.text_secondary));
                }
            });
        });
    }
}

pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub error: Option<String>,
}
