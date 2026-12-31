// SimulatorView — seed config, speed multiplier, channel/ACK/mesh physics, batch run, injection

use crate::theme::Theme;
use crate::toolbar::PlaybackState;
use crate::widgets::{
    card, primary_button, secondary_button, section_header, segmented, status_pill,
    toggle_checkbox, Status,
};
use egui::{RichText, ScrollArea, Ui};
use radwio_domain::prelude::*;
use radwio_simulation::SimulationConfig;

pub struct SimulatorView;

impl SimulatorView {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        seed: &mut u64,
        speed_factor: &mut f64,
        sim_config: &mut SimulationConfig,
        playback: &mut PlaybackState,
        total_events: usize,
        total_packets: usize,
        on_reset: &mut bool,
        on_config_changed: &mut bool,
        on_step_once: &mut bool,
        on_reseed: &mut bool,
        on_batch_run: &mut bool,
        batch_event_count: &mut usize,
        topology: &mut NetworkTopology,
        on_switch_topology_preset: &mut Option<bool>, // Some(true) => Mesh, Some(false) => Star
        selected_inject_node: &mut Option<NodeId>,
        inject_payload: &mut String,
        on_inject_packet: &mut Option<(NodeId, String)>,
    ) {
        let p = Theme::p();
        ui.vertical(|ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Simulator")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                status_pill(ui, "Deterministic", Status::Ok);
                if topology.is_mesh {
                    status_pill(ui, "Multi-Hop Mesh", Status::Accent);
                } else {
                    status_pill(ui, "Star Topology", Status::Neutral);
                }
                status_pill(
                    ui,
                    &format!("{} Events · {} Packets", total_events, total_packets),
                    Status::Neutral,
                );
            });
            ui.label(
                RichText::new(
                    "Discrete-event scheduler, collision capture, ACKs/retransmissions, and Star/Mesh routing",
                )
                .size(12.0)
                .color(p.text_secondary),
            );
            ui.add_space(12.0);

            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // 1. Seed & Topology Preset
                    card(ui, |ui| {
                        section_header(
                            ui,
                            "",
                            "Random Seed & Topology Preset",
                            Some("ChaCha8 PRNG — bit-identical replay"),
                        );

                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Seed").size(13.0).color(p.text_secondary));
                            ui.add(egui::DragValue::new(seed).range(1..=u64::MAX));
                            if secondary_button(ui, "Randomize").clicked() {
                                *seed = rand::random();
                                *on_reseed = true;
                            }
                            if primary_button(ui, "Apply & Reset").clicked() {
                                *on_reseed = true;
                            }
                            ui.add_space(12.0);
                            if secondary_button(ui, "Load Default Star").clicked() {
                                *on_switch_topology_preset = Some(false);
                            }
                            if secondary_button(ui, "Load Multi-Hop Mesh").clicked() {
                                *on_switch_topology_preset = Some(true);
                            }
                        });
                    });

                    ui.add_space(8.0);

                    // 2. Speed Multiplier & Discrete-Event Stepping
                    card(ui, |ui| {
                        section_header(
                            ui,
                            "",
                            "Playback Speed & Stepping",
                            Some("Virtual time scaling & single-event / batch execution"),
                        );

                        ui.horizontal_wrapped(|ui| {
                            if *playback == PlaybackState::Running {
                                if secondary_button(ui, "Pause").clicked() {
                                    *playback = PlaybackState::Paused;
                                }
                            } else if primary_button(ui, "Run").clicked() {
                                *playback = PlaybackState::Running;
                            }
                            if secondary_button(ui, "Reset").clicked() {
                                *on_reset = true;
                            }
                            ui.add_space(8.0);
                            ui.label(RichText::new("Speed").size(12.5).color(p.text_secondary));
                            segmented(
                                ui,
                                speed_factor,
                                &[
                                    (1.0_f64, "1x".to_string()),
                                    (2.0_f64, "2x".to_string()),
                                    (5.0_f64, "5x".to_string()),
                                    (10.0_f64, "10x".to_string()),
                                ],
                            );

                            ui.add_space(8.0);
                            if secondary_button(ui, "Step 1 Event").clicked() {
                                *on_step_once = true;
                            }
                            for &cnt in &[100_usize, 500, 1000] {
                                if secondary_button(ui, format!("Run {cnt} events")).clicked() {
                                    *batch_event_count = cnt;
                                    *on_batch_run = true;
                                }
                            }
                        });
                    });

                    ui.add_space(8.0);

                    // 3. Advanced Channel Physics, Collisions, ACKs & Mesh Routing
                    card(ui, |ui| {
                        section_header(
                            ui,
                            "",
                            "Channel Physics, Collisions & Protocol Rules",
                            Some("Simplified explicit propagation & protocol model — changes propagate immediately"),
                        );

                        // Two-column responsive layout: Toggles on the left, Parameters on the right.
                        ui.columns(2, |cols| {
                            cols[0].spacing_mut().item_spacing.y = 8.0;
                            cols[0].label(
                                RichText::new("MODEL TOGGLES")
                                    .size(11.0)
                                    .strong()
                                    .color(p.text_muted),
                            );
                            if toggle_checkbox(
                                &mut cols[0],
                                &mut sim_config.collision_modeling,
                                "Co-SF Collision Modeling",
                            )
                            .changed()
                            {
                                *on_config_changed = true;
                            }
                            cols[0].horizontal(|ui| {
                                if toggle_checkbox(
                                    ui,
                                    &mut sim_config.capture_effect,
                                    "Capture Effect",
                                )
                                .changed()
                                {
                                    *on_config_changed = true;
                                }
                                ui.add_enabled_ui(sim_config.capture_effect, |ui| {
                                    if ui
                                        .add(
                                            egui::DragValue::new(
                                                &mut sim_config.capture_threshold_db,
                                            )
                                            .speed(0.5)
                                            .range(1.0..=15.0)
                                            .suffix(" dB"),
                                        )
                                        .changed()
                                    {
                                        *on_config_changed = true;
                                    }
                                });
                            });
                            if toggle_checkbox(
                                &mut cols[0],
                                &mut sim_config.acks_enabled,
                                "Confirmed ACKs & Retries",
                            )
                            .changed()
                            {
                                *on_config_changed = true;
                            }
                            if toggle_checkbox(
                                &mut cols[0],
                                &mut sim_config.mesh_routing_enabled,
                                "Mesh Multi-Hop Forwarding",
                            )
                            .changed()
                            {
                                topology.is_mesh = sim_config.mesh_routing_enabled;
                                topology.rebuild_links();
                                *on_config_changed = true;
                            }
                            if toggle_checkbox(
                                &mut cols[0],
                                &mut sim_config.enforce_duty_cycle,
                                "Enforce Duty Cycle",
                            )
                            .changed()
                            {
                                *on_config_changed = true;
                            }

                            cols[1].spacing_mut().item_spacing.y = 8.0;
                            cols[1].label(
                                RichText::new("PARAMETERS")
                                    .size(11.0)
                                    .strong()
                                    .color(p.text_muted),
                            );
                            egui::Grid::new("sim_params_grid")
                                .num_columns(2)
                                .spacing([16.0, 8.0])
                                .show(&mut cols[1], |ui| {
                                    ui.label(
                                        RichText::new("Regional Band")
                                            .size(12.5)
                                            .color(p.text_secondary),
                                    );
                                    egui::ComboBox::from_id_salt("sim_band_cb")
                                        .selected_text(sim_config.regional_band.label())
                                        .show_ui(ui, |ui| {
                                            for &band in RegionalBand::all() {
                                                if ui
                                                    .selectable_value(
                                                        &mut sim_config.regional_band,
                                                        band,
                                                        band.label(),
                                                    )
                                                    .changed()
                                                {
                                                    *on_config_changed = true;
                                                }
                                            }
                                        });
                                    ui.end_row();

                                    ui.label(
                                        RichText::new("Path-Loss Exponent")
                                            .size(12.5)
                                            .color(p.text_secondary),
                                    );
                                    if ui
                                        .add(
                                            egui::DragValue::new(
                                                &mut sim_config.path_loss_exponent,
                                            )
                                            .speed(0.1)
                                            .range(1.5..=4.5),
                                        )
                                        .changed()
                                    {
                                        *on_config_changed = true;
                                    }
                                    ui.end_row();

                                    ui.label(
                                        RichText::new("Fading Std Dev")
                                            .size(12.5)
                                            .color(p.text_secondary),
                                    );
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut sim_config.fading_std_db)
                                                .speed(0.2)
                                                .range(0.0..=12.0)
                                                .suffix(" dB"),
                                        )
                                        .changed()
                                    {
                                        *on_config_changed = true;
                                    }
                                    ui.end_row();

                                    ui.label(
                                        RichText::new("Max Retries")
                                            .size(12.5)
                                            .color(p.text_secondary),
                                    );
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut sim_config.max_retries)
                                                .range(0..=5),
                                        )
                                        .changed()
                                    {
                                        *on_config_changed = true;
                                    }
                                    ui.end_row();

                                    ui.label(
                                        RichText::new("ACK Timeout")
                                            .size(12.5)
                                            .color(p.text_secondary),
                                    );
                                    if ui
                                        .add(
                                            egui::DragValue::new(&mut sim_config.ack_timeout_ms)
                                                .speed(100.0)
                                                .range(200..=10000)
                                                .suffix(" ms"),
                                        )
                                        .changed()
                                    {
                                        *on_config_changed = true;
                                    }
                                    ui.end_row();

                                    let mut has_limit = sim_config.sim_duration_limit_ms.is_some();
                                    if toggle_checkbox(ui, &mut has_limit, "Duration Limit")
                                        .changed()
                                    {
                                        sim_config.sim_duration_limit_ms =
                                            if has_limit { Some(60_000) } else { None };
                                        *on_config_changed = true;
                                    }
                                    if let Some(limit_ms) = sim_config.sim_duration_limit_ms {
                                        let mut secs = (limit_ms / 1000).max(5);
                                        if ui
                                            .add(
                                                egui::DragValue::new(&mut secs)
                                                    .range(5..=86_400)
                                                    .suffix(" s"),
                                            )
                                            .changed()
                                        {
                                            sim_config.sim_duration_limit_ms = Some(secs * 1000);
                                            *on_config_changed = true;
                                        }
                                    } else {
                                        ui.label(
                                            RichText::new("Unlimited")
                                                .size(12.0)
                                                .color(p.text_muted),
                                        );
                                    }
                                    ui.end_row();
                                });
                        });
                    });

                    ui.add_space(8.0);

                    // 4. Manual Packet Injection
                    card(ui, |ui| {
                        section_header(
                            ui,
                            "",
                            "Manual Packet Injection",
                            Some("Inject uplink from a virtual end node"),
                        );

                        let end_node_ids: Vec<NodeId> =
                            topology.end_nodes().into_iter().map(|n| n.id).collect();
                        if let Some(&first_id) = end_node_ids.first() {
                            let current = selected_inject_node
                                .filter(|id| end_node_ids.contains(id))
                                .unwrap_or(first_id);
                            *selected_inject_node = Some(current);

                            if let Some(sel) = selected_inject_node.as_mut() {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new("Source")
                                            .size(13.0)
                                            .color(p.text_secondary),
                                    );
                                    egui::ComboBox::from_id_salt("inj_node_cb")
                                        .selected_text(format!("Node-{}", sel.0))
                                        .show_ui(ui, |ui| {
                                            for id in &end_node_ids {
                                                ui.selectable_value(
                                                    sel,
                                                    *id,
                                                    format!("Node-{}", id.0),
                                                );
                                            }
                                        });
                                    ui.label(
                                        RichText::new("Payload")
                                            .size(13.0)
                                            .color(p.text_secondary),
                                    );
                                    ui.add(
                                        egui::TextEdit::singleline(inject_payload)
                                            .desired_width(200.0),
                                    );
                                    if primary_button(ui, "Transmit Now").clicked() {
                                        let payload = if inject_payload.trim().is_empty() {
                                            format!("CMD:ALERT,node={},t=manual", sel.0)
                                        } else {
                                            inject_payload.clone()
                                        };
                                        *on_inject_packet = Some((*sel, payload));
                                    }
                                });
                            }
                        } else {
                            ui.label(
                                RichText::new("No end nodes in topology.")
                                    .size(12.0)
                                    .color(p.text_disabled),
                            );
                        }
                    });
                });
        });
    }
}
