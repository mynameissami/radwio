// SettingsView — DB path, theme info

use crate::theme::Theme;
use crate::widgets::{card, section_header, status_pill, Status};
use egui::{RichText, Ui};

pub struct SettingsView;

impl SettingsView {
    pub fn show(ui: &mut Ui, db_path: &mut String) {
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
                status_pill(ui, "v0.1.0", Status::Neutral);
            });
            ui.add_space(24.0);

            card(ui, |ui| {
                section_header(ui, "", "Database & Storage", None);
                ui.label(
                    RichText::new("LoRaScope persists all experiment data to a local SQLite database.")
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
        });
    }
}
