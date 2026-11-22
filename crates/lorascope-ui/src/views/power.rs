use crate::theme::Theme;
use egui::{RichText, Ui};

pub struct PowerView;

impl PowerView {
    pub fn show(ui: &mut Ui) {
        ui.vertical(|ui| {
            ui.label(RichText::new("Power Analysis (Nordic PPK2)").size(16.0).strong().color(Theme::TEXT_PRIMARY));
            ui.label(RichText::new("Import and analyze physical power-profiling measurements (Phase 7 Foundation)").size(11.0).color(Theme::TEXT_MUTED));
            ui.separator();
            ui.add_space(8.0);

            egui::Frame::new()
                .fill(Theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(6)
                .inner_margin(14)
                .show(ui, |ui| {
                    ui.label(RichText::new("PPK2 CSV Measurement Import").strong().size(13.0).color(Theme::ACCENT_GREEN));
                    ui.label(RichText::new("Import timestamped current consumption (mA) exported from the Nordic Power Profiler Kit II.").size(11.0).color(Theme::TEXT_MUTED));
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        if ui.button("📁 Select PPK2 CSV File...").clicked() {
                            // File dialog placeholder
                        }
                        ui.label(RichText::new("Supported format: timestamp (s), current (mA)").size(11.0).color(Theme::TEXT_SECONDARY));
                    });
                });

            ui.add_space(14.0);

            egui::Frame::new()
                .fill(Theme::BG_DARK)
                .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(6)
                .inner_margin(40)
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("📈 Waveform Visualization Workspace").strong().size(14.0).color(Theme::TEXT_MUTED));
                        ui.add_space(6.0);
                        ui.label(RichText::new("Current profile waveforms and energy/charge statistics will be plotted here once a dataset is loaded.").size(11.0).color(Theme::TEXT_MUTED));
                    });
                });
        });
    }
}
