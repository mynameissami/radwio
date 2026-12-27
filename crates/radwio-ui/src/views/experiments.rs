// ExperimentsView — save/load experiments, edit persisted notes, and compare runs side-by-side

use crate::theme::Theme;
use crate::widgets::{
    card, primary_button, provenance_badge, secondary_button, section_header, status_pill,
    Provenance, Status,
};
use egui::{RichText, ScrollArea, Ui};
use radwio_domain::prelude::*;
use uuid::Uuid;

pub struct ExperimentsView;

impl ExperimentsView {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        experiments: &[Experiment],
        on_load_experiment: &mut Option<Uuid>,
        save_dialog_open: &mut bool,
        on_commit_save: &mut bool,
        current_exp_name: &mut String,
        current_exp_desc: &mut String,
        editing_notes_id: &mut Option<Uuid>,
        editing_notes_buf: &mut String,
        on_save_notes: &mut Option<(Uuid, String)>,
        compare_a: &mut Option<Uuid>,
        compare_b: &mut Option<Uuid>,
        experiment_topologies: &std::collections::HashMap<Uuid, NetworkTopology>,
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
                        *save_dialog_open = true;
                    }
                });
            });
            ui.add_space(12.0);

            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Save dialog
                    if *save_dialog_open {
                        card(ui, |ui| {
                            section_header(
                                ui,
                                "",
                                "Save Active Run",
                                Some("Persist topology, seed & packet logs"),
                            );
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Name").size(13.0).color(p.text_secondary));
                                ui.add(
                                    egui::TextEdit::singleline(current_exp_name).desired_width(180.0),
                                );
                                ui.label(
                                    RichText::new("Description")
                                        .size(13.0)
                                        .color(p.text_secondary),
                                );
                                ui.add(
                                    egui::TextEdit::singleline(current_exp_desc).desired_width(240.0),
                                );
                                ui.add_enabled_ui(!current_exp_name.trim().is_empty(), |ui| {
                                    if primary_button(ui, "Commit").clicked() {
                                        *on_commit_save = true;
                                        *save_dialog_open = false;
                                    }
                                });
                                if secondary_button(ui, "Cancel").clicked() {
                                    *save_dialog_open = false;
                                }
                            });
                        });
                        ui.add_space(10.0);
                    }

                    // Side-by-Side Comparison Card (when at least one run selected)
                    let run_a = compare_a.and_then(|id| experiments.iter().find(|e| e.id == id));
                    let run_b = compare_b.and_then(|id| experiments.iter().find(|e| e.id == id));
                    if run_a.is_some() || run_b.is_some() {
                        card(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("Compare Experiments")
                                            .size(14.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(
                                            "Side-by-side comparison preserving provenance separation",
                                        )
                                        .size(12.0)
                                        .color(p.text_secondary),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if secondary_button(ui, "Clear Compare").clicked() {
                                            *compare_a = None;
                                            *compare_b = None;
                                        }
                                    },
                                );
                            });
                            ui.add_space(6.0);
                            ui.separator();
                            ui.add_space(6.0);

                            egui::Grid::new("exp_compare_grid")
                                .num_columns(3)
                                .striped(true)
                                .spacing([24.0, 6.0])
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Metric")
                                            .size(12.0)
                                            .strong()
                                            .color(p.text_secondary),
                                    );
                                    ui.label(
                                        RichText::new(
                                            run_a.map(|e| e.name.as_str()).unwrap_or("Select Run A"),
                                        )
                                        .size(12.0)
                                        .strong()
                                        .color(p.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(
                                            run_b.map(|e| e.name.as_str()).unwrap_or("Select Run B"),
                                        )
                                        .size(12.0)
                                        .strong()
                                        .color(p.text_primary),
                                    );
                                    ui.end_row();

                                    // Provenance
                                    ui.label(
                                        RichText::new("Provenance")
                                            .size(12.0)
                                            .color(p.text_secondary),
                                    );
                                    for run_opt in [run_a, run_b] {
                                        if let Some(exp) = run_opt {
                                            let prov = match exp.source_type {
                                                DataSource::Simulation => Provenance::Simulation,
                                                DataSource::Hardware => Provenance::Hardware,
                                                DataSource::ImportedMeasurement => {
                                                    Provenance::ImportedMeasurement
                                                }
                                                DataSource::Inferred => Provenance::Inferred,
                                            };
                                            provenance_badge(ui, prov);
                                        } else {
                                            ui.label(RichText::new("—").color(p.text_disabled));
                                        }
                                    }
                                    ui.end_row();

                                    // Seed
                                    ui.label(
                                        RichText::new("RNG Seed")
                                            .size(12.0)
                                            .color(p.text_secondary),
                                    );
                                    for run_opt in [run_a, run_b] {
                                        let v = run_opt
                                            .map(|e| format!("{}", e.seed))
                                            .unwrap_or_else(|| "—".to_string());
                                        ui.label(
                                            RichText::new(v)
                                                .family(egui::FontFamily::Monospace)
                                                .size(12.0),
                                        );
                                    }
                                    ui.end_row();

                                    // Total / Delivered / Lost / PDR
                                    for (metric, extract) in [
                                        (
                                            "Total Packets",
                                            (|e: &Experiment| format!("{}", e.total_packets))
                                                as fn(&Experiment) -> String,
                                        ),
                                        (
                                            "Delivered",
                                            (|e: &Experiment| format!("{}", e.delivered_packets))
                                                as fn(&Experiment) -> String,
                                        ),
                                        (
                                            "Lost / Dropped",
                                            (|e: &Experiment| format!("{}", e.lost_packets))
                                                as fn(&Experiment) -> String,
                                        ),
                                        (
                                            "PDR",
                                            (|e: &Experiment| {
                                                format!("{:.1}%", e.packet_delivery_ratio() * 100.0)
                                            })
                                                as fn(&Experiment) -> String,
                                        ),
                                    ] {
                                        ui.label(
                                            RichText::new(metric)
                                                .size(12.0)
                                                .color(p.text_secondary),
                                        );
                                        for run_opt in [run_a, run_b] {
                                            let v = run_opt
                                                .map(extract)
                                                .unwrap_or_else(|| "—".to_string());
                                            ui.label(
                                                RichText::new(v)
                                                    .family(egui::FontFamily::Monospace)
                                                    .size(12.0)
                                                    .color(p.text_primary),
                                            );
                                        }
                                        ui.end_row();
                                    }

                                    // Topology Snapshot comparison (Phase 8.3)
                                    ui.label(
                                        RichText::new("Topology Snapshot")
                                            .size(12.0)
                                            .color(p.text_secondary),
                                    );
                                    for run_opt in [run_a, run_b] {
                                        let v = run_opt
                                            .and_then(|e| experiment_topologies.get(&e.id))
                                            .map(|t| {
                                                let kind = if t.is_mesh { "Mesh" } else { "Star" };
                                                format!(
                                                    "{kind} · {} nodes · {} links",
                                                    t.nodes.len(),
                                                    t.links.len()
                                                )
                                            })
                                            .unwrap_or_else(|| "Not recorded".to_string());
                                        ui.label(
                                            RichText::new(v)
                                                .family(egui::FontFamily::Monospace)
                                                .size(12.0)
                                                .color(p.text_primary),
                                        );
                                    }
                                    ui.end_row();
                                });
                        });
                        ui.add_space(10.0);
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
                                RichText::new(
                                    "No experiments saved yet. Run a simulation and click Save Current.",
                                )
                                .size(13.0)
                                .color(p.text_secondary),
                            );
                        });
                    } else {
                        for exp in experiments {
                            let is_a = *compare_a == Some(exp.id);
                            let is_b = *compare_b == Some(exp.id);
                            let is_editing = *editing_notes_id == Some(exp.id);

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
                                        if !exp.notes.trim().is_empty() && !is_editing {
                                            ui.label(
                                                RichText::new(format!("Notes: {}", exp.notes))
                                                    .size(11.5)
                                                    .color(p.text_disabled),
                                            );
                                        }
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if primary_button(ui, "Load").clicked() {
                                                *on_load_experiment = Some(exp.id);
                                            }
                                            if secondary_button(
                                                ui,
                                                if is_b { "Run B [x]" } else { "Run B" },
                                            )
                                            .clicked()
                                            {
                                                *compare_b = if is_b { None } else { Some(exp.id) };
                                            }
                                            if secondary_button(
                                                ui,
                                                if is_a { "Run A [x]" } else { "Run A" },
                                            )
                                            .clicked()
                                            {
                                                *compare_a = if is_a { None } else { Some(exp.id) };
                                            }
                                            if secondary_button(
                                                ui,
                                                if is_editing { "Close Notes" } else { "Edit Notes" },
                                            )
                                            .clicked()
                                            {
                                                if is_editing {
                                                    *editing_notes_id = None;
                                                } else {
                                                    *editing_notes_id = Some(exp.id);
                                                    *editing_notes_buf = exp.notes.clone();
                                                }
                                            }
                                        },
                                    );
                                });

                                if is_editing {
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        ui.add(
                                            egui::TextEdit::multiline(editing_notes_buf)
                                                .desired_rows(2)
                                                .desired_width(420.0)
                                                .hint_text("Experiment observations, TX power, antenna/band notes..."),
                                        );
                                        ui.vertical(|ui| {
                                            if primary_button(ui, "Save Notes").clicked() {
                                                *on_save_notes =
                                                    Some((exp.id, editing_notes_buf.clone()));
                                                *editing_notes_id = None;
                                            }
                                        });
                                    });
                                }
                            });
                            ui.add_space(4.0);
                        }
                    }
                });
        });
    }
}
