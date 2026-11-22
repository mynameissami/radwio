// PowerView — current profile placeholder

use crate::theme::Theme;
use crate::widgets::{card, section_header, status_pill, Status};
use egui::{Frame, Margin, RichText, Stroke, Ui};

pub struct PowerView;

impl PowerView {
    pub fn show(ui: &mut Ui) {
        let p = Theme::p();
        ui.vertical(|ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Power Analysis")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                status_pill(ui, "Phase 7", Status::Neutral);
            });
            ui.label(
                RichText::new("PPK2 current profiling & battery estimation")
                    .size(12.0)
                    .color(p.text_secondary),
            );
            ui.add_space(24.0);

            card(ui, |ui| {
                section_header(ui, "", "Current Profile Waveform", Some("Time-series & charge integration"));

                Frame::new()
                    .fill(p.bg_base)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(6)
                    .inner_margin(Margin::same(40))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("Waveform Canvas")
                                    .size(14.0)
                                    .strong()
                                    .color(p.text_secondary),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new("Current waveforms and charge integration (Coulombs / mAh) will be plotted here.")
                                    .size(12.0)
                                    .color(p.text_disabled),
                            );
                        });
                    });
            });
        });
    }
}
