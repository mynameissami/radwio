// SimulatorView — seed config, batch run, manual packet injection

use crate::theme::Theme;
use crate::widgets::{card, primary_button, secondary_button, section_header, status_pill, Status};
use egui::{RichText, Ui};
use lorascope_domain::prelude::*;

pub struct SimulatorView;

impl SimulatorView {
    pub fn show(
        ui: &mut Ui,
        seed: &mut u64,
        on_reseed: &mut bool,
        on_batch_run: &mut bool,
        batch_event_count: &mut usize,
        topology: &mut NetworkTopology,
        on_inject_packet: &mut Option<(NodeId, String)>,
    ) {
        let p = Theme::p();
        ui.vertical(|ui| {
            // Page header
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Simulator")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                status_pill(ui, "Deterministic", Status::Ok);
            });
            ui.label(
                RichText::new("Configuration & control engine")
                    .size(12.0)
                    .color(p.text_secondary),
            );
            ui.add_space(24.0);

            // 1. Seed
            card(ui, |ui| {
                section_header(
                    ui,
                    "",
                    "Random Seed",
                    Some("ChaCha8 PRNG — bit-identical replay"),
                );

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Seed").size(13.0).color(p.text_secondary));
                    ui.add(egui::DragValue::new(seed).range(1..=u64::MAX));
                    if secondary_button(ui, "Randomize").clicked() {
                        *seed = rand::random();
                        *on_reseed = true;
                    }
                    if primary_button(ui, "Apply & Reset").clicked() {
                        *on_reseed = true;
                    }
                });
            });

            ui.add_space(8.0);

            // 2. Batch Run
            card(ui, |ui| {
                section_header(ui, "", "Batch Execution", Some("Fast-forward virtual time"));

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Run batch:")
                            .size(13.0)
                            .color(p.text_secondary),
                    );
                    for &cnt in &[100_usize, 500, 1000] {
                        if secondary_button(ui, format!("{} events", cnt)).clicked() {
                            *batch_event_count = cnt;
                            *on_batch_run = true;
                        }
                    }
                });
            });

            ui.add_space(8.0);

            // 3. Manual Packet Injection
            card(ui, |ui| {
                section_header(
                    ui,
                    "",
                    "Manual Packet Injection",
                    Some("Inject uplink from a virtual node"),
                );

                let end_node_ids: Vec<NodeId> =
                    topology.end_nodes().into_iter().map(|n| n.id).collect();
                if let Some(&first_id) = end_node_ids.first() {
                    let mut selected_id = first_id;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Source").size(13.0).color(p.text_secondary));
                        egui::ComboBox::from_id_salt("inj_node_cb")
                            .selected_text(format!("Node-{}", selected_id.0))
                            .show_ui(ui, |ui| {
                                for id in &end_node_ids {
                                    ui.selectable_value(
                                        &mut selected_id,
                                        *id,
                                        format!("Node-{}", id.0),
                                    );
                                }
                            });
                        if primary_button(ui, "Transmit Now").clicked() {
                            let payload = format!("CMD:ALERT,node={},t=manual", selected_id.0);
                            *on_inject_packet = Some((selected_id, payload));
                        }
                    });
                }
            });
        });
    }
}
