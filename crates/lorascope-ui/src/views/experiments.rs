use egui::{RichText, Ui};
use lorascope_domain::prelude::*;
use uuid::Uuid;

use crate::theme::Theme;

pub struct ExperimentsView;

impl ExperimentsView {
    pub fn show(
        ui: &mut Ui,
        experiments: &[Experiment],
        on_load_experiment: &mut Option<Uuid>,
        on_save_new: &mut bool,
        current_exp_name: &mut String,
        current_exp_desc: &mut String,
    ) {
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Experiment Management (SQLite)").size(16.0).strong().color(Theme::TEXT_PRIMARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(RichText::new("💾 Save Current Experiment").color(Theme::ACCENT_CYAN).strong()).clicked() {
                        *on_save_new = true;
                    }
                });
            });
            ui.separator();
            ui.add_space(8.0);

            // Save experiment dialog/form if requested
            if *on_save_new {
                egui::Frame::new()
                    .fill(Theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, Theme::ACCENT_CYAN))
                    .corner_radius(6)
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.label(RichText::new("Save New Experiment Record").strong().color(Theme::ACCENT_CYAN));
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label("Name:");
                            ui.add(egui::TextEdit::singleline(current_exp_name).desired_width(200.0));
                            ui.label("Description:");
                            ui.add(egui::TextEdit::singleline(current_exp_desc).desired_width(300.0));
                            if ui.button("Commit Save").clicked() {
                                *on_save_new = false;
                            }
                            if ui.button("Cancel").clicked() {
                                *on_save_new = false;
                            }
                        });
                    });
                ui.add_space(10.0);
            }

            ui.label(RichText::new("Persisted Experiments Database").strong().size(13.0).color(Theme::TEXT_PRIMARY));
            ui.add_space(4.0);

            if experiments.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(30.0);
                    ui.label(RichText::new("No saved experiments found in SQLite database.").color(Theme::TEXT_MUTED));
                    ui.label(RichText::new("Run a simulation and click 'Save Current Experiment' to persist results.").size(11.0).color(Theme::TEXT_MUTED));
                });
            } else {
                for exp in experiments {
                    egui::Frame::new()
                        .fill(Theme::BG_CARD)
                        .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                        .corner_radius(6)
                        .inner_margin(10)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&exp.name).strong().size(13.0).color(Theme::ACCENT_CYAN));
                                    ui.label(RichText::new(&exp.description).size(11.0).color(Theme::TEXT_SECONDARY));
                                    ui.label(RichText::new(format!("Source: {:?} • Seed: {} • Packets: {} • Delivery: {:.1}%",
                                        exp.source_type, exp.seed, exp.total_packets, exp.packet_delivery_ratio() * 100.0
                                    )).size(10.0).color(Theme::TEXT_MUTED));
                                });

                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("📂 Load Experiment").clicked() {
                                        *on_load_experiment = Some(exp.id);
                                    }
                                });
                            });
                        });
                    ui.add_space(6.0);
                }
            }
        });
    }
}
