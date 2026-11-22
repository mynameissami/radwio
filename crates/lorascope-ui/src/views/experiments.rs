use egui::{RichText, Ui};
use lorascope_domain::prelude::*;
use uuid::Uuid;

use crate::components::{Badge, BadgeKind, Card};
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
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Experiment Management & History").size(16.0).strong().color(Theme::TEXT_PRIMARY));
                Badge::show(ui, "SQLite Persistence", BadgeKind::Success);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(RichText::new("💾 Save Current Experiment").color(Theme::ACCENT_CYAN).strong()).clicked() {
                        *on_save_new = true;
                    }
                });
            });
            ui.separator();
            ui.add_space(8.0);

            // Save experiment dialog/form
            if *on_save_new {
                Card::show(ui, "Save Active Experiment Run", "💾", Some(Theme::ACCENT_CYAN), |ui| {
                    ui.label(
                        RichText::new("Snapshots the current topology, network configuration, and captured packet logs to SQLite.")
                            .size(10.5)
                            .color(Theme::TEXT_MUTED),
                    );
                    ui.add_space(8.0);

                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Name:").strong());
                        ui.add(egui::TextEdit::singleline(current_exp_name).desired_width(180.0));
                        ui.label(RichText::new("Description:").strong());
                        ui.add(egui::TextEdit::singleline(current_exp_desc).desired_width(260.0));

                        if ui.button(RichText::new("Commit to SQLite").color(Theme::ACCENT_CYAN).strong()).clicked() {
                            *on_save_new = false;
                        }
                        if ui.button("Cancel").clicked() {
                            *on_save_new = false;
                        }
                    });
                });
                ui.add_space(10.0);
            }

            ui.horizontal(|ui| {
                ui.label(RichText::new("PERSISTED EXPERIMENTS").size(10.5).strong().color(Theme::TEXT_MUTED));
                ui.label(RichText::new(format!("({} records)", experiments.len())).size(10.0).color(Theme::TEXT_MUTED));
            });
            ui.add_space(4.0);

            if experiments.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.label(RichText::new("No saved experiments found in SQLite database.").color(Theme::TEXT_MUTED));
                    ui.label(
                        RichText::new("Run a simulation and click 'Save Current Experiment' above to record results.")
                            .size(11.0)
                            .color(Theme::TEXT_MUTED),
                    );
                });
            } else {
                for exp in experiments {
                    Card::show(ui, &exp.name, "🧪", Some(Theme::BORDER_COLOR), |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&exp.description).size(11.5).color(Theme::TEXT_SECONDARY));
                                ui.add_space(2.0);
                                ui.horizontal(|ui| {
                                    Badge::dot(ui, format!("{:?}", exp.source_type), BadgeKind::Info);
                                    ui.label(
                                        RichText::new(format!(
                                            "Seed: {} • Total Packets: {} • Delivery Ratio: {:.1}%",
                                            exp.seed,
                                            exp.total_packets,
                                            exp.packet_delivery_ratio() * 100.0
                                        ))
                                        .size(10.5)
                                        .color(Theme::TEXT_MUTED),
                                    );
                                });
                            });

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button(RichText::new("📂 Load Experiment").color(Theme::ACCENT_CYAN).strong()).clicked() {
                                    *on_load_experiment = Some(exp.id);
                                }
                            });
                        });
                    });
                    ui.add_space(4.0);
                }
            }
        });
    }
}
