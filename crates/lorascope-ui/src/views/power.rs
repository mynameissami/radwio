use crate::components::{Badge, BadgeKind, Card};
use crate::theme::Theme;
use egui::{RichText, Ui};

pub struct PowerView;

impl PowerView {
    pub fn show(ui: &mut Ui) {
        ui.vertical(|ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Power Analysis (Nordic PPK2)").size(16.0).strong().color(Theme::TEXT_PRIMARY));
                Badge::show(ui, "Phase 7 Foundation", BadgeKind::Info);
            });
            ui.separator();
            ui.add_space(8.0);

            Card::show(ui, "PPK2 CSV Dataset Importer", "🔋", Some(Theme::ACCENT_GREEN), |ui| {
                ui.label(
                    RichText::new("Import high-frequency current profiles exported from the Nordic Power Profiler Kit II to evaluate transmit, receive, and sleep energy consumption.")
                        .size(10.5)
                        .color(Theme::TEXT_MUTED),
                );
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    if ui.button(RichText::new("📁 Import PPK2 CSV...").color(Theme::ACCENT_GREEN).strong()).clicked() {
                        // File picker hook
                    }
                    ui.label(RichText::new("Columns: Time (seconds), Current (mA)").size(10.5).color(Theme::TEXT_SECONDARY));
                });
            });

            ui.add_space(14.0);

            Card::show(ui, "Current Profile Waveform", "📈", Some(Theme::BORDER_COLOR), |ui| {
                egui::Frame::new()
                    .fill(Theme::BG_VOID)
                    .stroke(egui::Stroke::new(1.0, Theme::BORDER_SUBTLE))
                    .corner_radius(6)
                    .inner_margin(40)
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new("📊 Waveform Canvas").strong().size(13.5).color(Theme::TEXT_MUTED));
                            ui.add_space(4.0);
                            ui.label(RichText::new("Time-series current waveforms and charge integration (Coulombs / mAh) will be plotted here.").size(10.5).color(Theme::TEXT_MUTED));
                        });
                    });
            });
        });
    }
}
