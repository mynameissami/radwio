use egui::{RichText, Ui};
use lorascope_domain::prelude::*;

use crate::theme::Theme;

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
        ui.vertical(|ui| {
            ui.label(RichText::new("Simulation Configuration & Control").size(16.0).strong().color(Theme::TEXT_PRIMARY));
            ui.separator();
            ui.add_space(8.0);

            // Deterministic Seed Section
            egui::Frame::new()
                .fill(Theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(6)
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.label(RichText::new("Deterministic Simulation Seed").strong().size(13.0).color(Theme::ACCENT_CYAN));
                    ui.label(RichText::new("LoRaScope ensures byte-for-byte reproducibility across runs under the same seed.").size(11.0).color(Theme::TEXT_MUTED));
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.label("Random Seed:");
                        ui.add(egui::DragValue::new(seed).range(1..=u64::MAX));
                        if ui.button("🎲 Randomize Seed").clicked() {
                            *seed = rand::random();
                            *on_reseed = true;
                        }
                        if ui.button("Apply Seed & Reset Engine").clicked() {
                            *on_reseed = true;
                        }
                    });
                });

            ui.add_space(10.0);

            // Instant Batch Execution Section
            egui::Frame::new()
                .fill(Theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(6)
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.label(RichText::new("Instant Batch Execution").strong().size(13.0).color(Theme::ACCENT_PURPLE));
                    ui.label(RichText::new("Fast-forwards discrete virtual time to process bulk traffic instantly in the worker thread.").size(11.0).color(Theme::TEXT_MUTED));
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.label("Batch Size:");
                        for &cnt in &[100, 500, 1000] {
                            if ui.button(format!("{} Events", cnt)).clicked() {
                                *batch_event_count = cnt;
                                *on_batch_run = true;
                            }
                        }
                    });
                });

            ui.add_space(10.0);

            // Manual Packet Injection Form
            egui::Frame::new()
                .fill(Theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(6)
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.label(RichText::new("Manual Packet Injection").strong().size(13.0).color(Theme::ACCENT_GREEN));
                    ui.label(RichText::new("Transmit a single telemetry payload on-demand from any active end node.").size(11.0).color(Theme::TEXT_MUTED));
                    ui.add_space(6.0);

                    let end_node_ids: Vec<NodeId> = topology.end_nodes().into_iter().map(|n| n.id).collect();
                    if let Some(&first_id) = end_node_ids.first() {
                        let mut selected_id = first_id;
                        ui.horizontal(|ui| {
                            ui.label("Sender Node:");
                            egui::ComboBox::from_id_salt("inj_node_cb")
                                .selected_text(format!("Node-{}", selected_id.0))
                                .show_ui(ui, |ui| {
                                    for id in &end_node_ids {
                                        ui.selectable_value(&mut selected_id, *id, format!("Node-{}", id.0));
                                    }
                                });

                            if ui.button(RichText::new("🚀 Inject Packet Now").color(Theme::ACCENT_GREEN)).clicked() {
                                let payload = format!("CMD:ALERT,node={},t=now", selected_id.0);
                                *on_inject_packet = Some((selected_id, payload));
                            }
                        });
                    }
                });
        });
    }
}
