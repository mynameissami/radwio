use crate::components::{Badge, BadgeKind, Card};
use crate::theme::Theme;
use egui::{RichText, Ui};

pub struct SettingsView;

impl SettingsView {
    pub fn show(ui: &mut Ui, db_path: &mut String) {
        ui.vertical(|ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Application Settings & Configuration").size(16.0).strong().color(Theme::TEXT_PRIMARY));
                Badge::show(ui, "v0.1.0", BadgeKind::Neutral);
            });
            ui.separator();
            ui.add_space(8.0);

            Card::show(ui, "Database & Storage", "🗄️", Some(Theme::ACCENT_CYAN), |ui| {
                ui.label(
                    RichText::new("LoRaScope persists all topologies, experiment records, and packet streams to a local SQLite database.")
                        .size(10.5)
                        .color(Theme::TEXT_MUTED),
                );
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new("SQLite Path:").strong());
                    ui.add(egui::TextEdit::singleline(db_path).desired_width(260.0));
                });
            });

            ui.add_space(10.0);

            Card::show(ui, "Visual Theme & Appearance", "🎨", Some(Theme::ACCENT_PURPLE), |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Active Theme:").strong());
                    Badge::show(ui, "Dark Engineering Cyber Space", BadgeKind::Info);
                });
                ui.add_space(4.0);
                ui.label(RichText::new("High-contrast engineering palette with neon status indicators, radar canvas, and monospace telemetry tables.").size(10.5).color(Theme::TEXT_MUTED));
            });
        });
    }
}
