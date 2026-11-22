// ExperimentsView — save/load experiments to/from SQLite

use crate::theme::Theme;
use crate::widgets::{card, primary_button, secondary_button, section_header, status_pill, Status};
use egui::{RichText, Ui};
use lorascope_domain::prelude::*;
use uuid::Uuid;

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
        let p = Theme::p();
        ui.vertical(|ui| {
            // Page header
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Experiments")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                status_pill(ui, "SQLite", Status::Ok);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, "Save Current").clicked() {
                        *on_save_new = true;
                    }
                });
            });
            ui.add_space(24.0);

            // Save dialog
            if *on_save_new {
                card(ui, |ui| {
                    section_header(
                        ui,
                        "",
                        "Save Active Run",
                        Some("Persist topology + packet logs"),
                    );
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Name").size(13.0).color(p.text_secondary));
                        ui.add(egui::TextEdit::singleline(current_exp_name).desired_width(180.0));
                        ui.label(
                            RichText::new("Description")
                                .size(13.0)
                                .color(p.text_secondary),
                        );
                        ui.add(egui::TextEdit::singleline(current_exp_desc).desired_width(240.0));
                        if primary_button(ui, "Commit").clicked() {
                            *on_save_new = false;
                        }
                        if secondary_button(ui, "Cancel").clicked() {
                            *on_save_new = false;
                        }
                    });
                });
                ui.add_space(12.0);
            }

            // Experiment list
            ui.label(
                RichText::new(format!("SAVED EXPERIMENTS  {}", experiments.len()))
                    .size(11.0)
                    .strong()
                    .color(p.text_disabled),
            );
            ui.add_space(8.0);

            if experiments.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.label(
                        RichText::new("No experiments saved yet. Run a simulation and save it.")
                            .size(13.0)
                            .color(p.text_secondary),
                    );
                });
            } else {
                for exp in experiments {
                    card(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(&exp.name)
                                        .size(14.0)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                ui.label(
                                    RichText::new(&exp.description)
                                        .size(12.0)
                                        .color(p.text_secondary),
                                );
                                ui.horizontal(|ui| {
                                    status_pill(
                                        ui,
                                        &format!("{:?}", exp.source_type),
                                        Status::Accent,
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "Seed: {} · Packets: {} · PDR: {:.1}%",
                                            exp.seed,
                                            exp.total_packets,
                                            exp.packet_delivery_ratio() * 100.0,
                                        ))
                                        .size(12.0)
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.text_secondary),
                                    );
                                });
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if primary_button(ui, "Load").clicked() {
                                        *on_load_experiment = Some(exp.id);
                                    }
                                },
                            );
                        });
                    });
                    ui.add_space(4.0);
                }
            }
        });
    }
}
