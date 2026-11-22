use egui::{RichText, Ui};
use lorascope_domain::prelude::*;

use crate::components::{Badge, BadgeKind, Card};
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
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Simulation Configuration & Control Engine").size(16.0).strong().color(Theme::TEXT_PRIMARY));
                Badge::show(ui, "Deterministic", BadgeKind::Success);
            });
            ui.separator();
            ui.add_space(6.0);

            // 1. Seed & Replay Configuration Card
            Card::show(ui, "Reproducible Random Seed", "🎲", Some(Theme::ACCENT_CYAN), |ui| {
                ui.label(
                    RichText::new("LoRaScope uses a cryptographically secure ChaCha8 pseudo-random generator with a fixed seed to guarantee bit-identical event generation.")
                        .size(10.5)
                        .color(Theme::TEXT_MUTED),
                );
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Random Seed:").strong());
                    ui.add(egui::DragValue::new(seed).range(1..=u64::MAX));

                    if ui.button("🎲 Randomize").clicked() {
                        *seed = rand::random();
                        *on_reseed = true;
                    }
                    if ui.button(RichText::new("Apply & Reset Virtual Clock").color(Theme::ACCENT_CYAN).strong()).clicked() {
                        *on_reseed = true;
                    }
                });
            });

            ui.add_space(10.0);

            // 2. Batch Execution Card
            Card::show(ui, "High-Speed Batch Simulation", "⚡", Some(Theme::ACCENT_PURPLE), |ui| {
                ui.label(
                    RichText::new("Fast-forward virtual time to calculate large-scale network traffic and packet delivery statistics in the background thread.")
                        .size(10.5)
                        .color(Theme::TEXT_MUTED),
                );
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Run Event Batch:").strong());
                    for &cnt in &[100, 500, 1000] {
                        if ui.button(RichText::new(format!("⚡ {} Events", cnt)).color(Theme::ACCENT_PURPLE).strong()).clicked() {
                            *batch_event_count = cnt;
                            *on_batch_run = true;
                        }
                    }
                });
            });

            ui.add_space(10.0);

            // 3. Manual Packet Injection Card
            Card::show(ui, "Manual Packet Injection", "🚀", Some(Theme::ACCENT_GREEN), |ui| {
                ui.label(
                    RichText::new("Inject an arbitrary uplink telemetry or alert packet immediately from a selected virtual node to test gateway handling.")
                        .size(10.5)
                        .color(Theme::TEXT_MUTED),
                );
                ui.add_space(8.0);

                let end_node_ids: Vec<NodeId> = topology.end_nodes().into_iter().map(|n| n.id).collect();
                if let Some(&first_id) = end_node_ids.first() {
                    let mut selected_id = first_id;
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Sender Node:").strong());
                        egui::ComboBox::from_id_salt("inj_node_cb")
                            .selected_text(format!("Node-{}", selected_id.0))
                            .show_ui(ui, |ui| {
                                for id in &end_node_ids {
                                    ui.selectable_value(&mut selected_id, *id, format!("Node-{}", id.0));
                                }
                            });

                        if ui.button(RichText::new("🚀 Transmit Packet Now").color(Theme::ACCENT_GREEN).strong()).clicked() {
                            let payload = format!("CMD:ALERT,node={},t=manual", selected_id.0);
                            *on_inject_packet = Some((selected_id, payload));
                        }
                    });
                }
            });
        });
    }
}
