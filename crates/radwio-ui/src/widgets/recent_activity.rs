use crate::icons::Icons;
use crate::theme::Theme;
use crate::widgets::card::{dashboard_card, SP_12, SP_4};
use egui::{RichText, Ui};
use radwio_domain::prelude::*;
use radwio_hardware::HardwareLogEntry;

pub struct RecentActivityWidget;

impl RecentActivityWidget {
    pub fn show(
        ui: &mut Ui,
        is_simulation_mode: bool,
        events: &[SimulationEventRecord],
        hardware_logs: &[HardwareLogEntry],
        card_height: f32,
    ) {
        let p = Theme::p();

        dashboard_card(ui, "Recent Activity", card_height, None, |ui| {
            if is_simulation_mode {
                if events.is_empty() {
                    ui.add_space(SP_12);
                    ui.vertical_centered(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new("No simulation events recorded yet.")
                                    .size(12.0)
                                    .color(p.text_muted),
                            )
                            .wrap(),
                        );
                    });
                    return;
                }

                for rec in events.iter().rev().take(4) {
                    let (title, dot_col) = match &rec.event {
                        SimulationEvent::PacketReceived { .. } => {
                            ("Packet Received", p.accent_green)
                        }
                        SimulationEvent::TransmissionStarted { .. } => {
                            ("Transmission Started", p.accent_blue)
                        }
                        SimulationEvent::PacketLost { .. } => ("Packet Lost", p.accent_red),
                        SimulationEvent::CollisionDetected { .. } => {
                            ("Collision Detected", p.accent_orange)
                        }
                        SimulationEvent::PacketCreated { .. } => {
                            ("Packet Created", p.text_secondary)
                        }
                        SimulationEvent::TransmissionCompleted { .. } => ("TX Completed", p.accent),
                        SimulationEvent::AckScheduled { .. } => ("ACK Scheduled", p.accent_blue),
                        SimulationEvent::AckReceived { .. } => ("ACK Received", p.accent_green),
                        SimulationEvent::TimeoutTriggered { .. } => {
                            ("ACK Timeout", p.accent_orange)
                        }
                        SimulationEvent::RetransmissionScheduled { .. } => {
                            ("Retry Scheduled", p.warn)
                        }
                        SimulationEvent::DuplicateDetected { .. } => {
                            ("Duplicate Packet", p.text_secondary)
                        }
                        SimulationEvent::PacketForwarded { .. } => ("Mesh Forwarded", p.accent),
                        SimulationEvent::NodeStatusChanged { .. } => {
                            ("Node Status Changed", p.warn)
                        }
                    };
                    let time_str = format!("{:.1}s", rec.event.timestamp_ms() as f64 / 1000.0);

                    ui.horizontal(|ui| {
                        Icons::status_dot(ui, dot_col);
                        ui.add_space(SP_4);
                        ui.add(
                            egui::Label::new(RichText::new(title).size(12.0).color(p.text_primary))
                                .truncate(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(time_str)
                                    .size(11.0)
                                    .family(egui::FontFamily::Monospace)
                                    .color(p.text_disabled),
                            );
                        });
                    });
                    ui.add_space(SP_4);
                }
            } else {
                // Show only non-serial system/error events so we don't duplicate Hardware Serial Stream.
                let sys_events: Vec<&HardwareLogEntry> = hardware_logs
                    .iter()
                    .rev()
                    .filter(|e| e.direction == "SYS" || e.direction == "ERR")
                    .take(4)
                    .collect();
                if sys_events.is_empty() {
                    ui.add_space(SP_12);
                    ui.vertical_centered(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new("No system or error events yet.")
                                    .size(12.0)
                                    .color(p.text_muted),
                            )
                            .wrap(),
                        );
                    });
                } else {
                    for entry in sys_events {
                        let dot_col = if entry.direction == "ERR" {
                            p.danger
                        } else {
                            p.accent
                        };
                        let full_text = entry.text.trim();
                        ui.horizontal(|ui| {
                            Icons::status_dot(ui, dot_col);
                            ui.add_space(SP_4);
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(
                                            entry.timestamp.format("%H:%M:%S").to_string(),
                                        )
                                        .size(11.0)
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.text_disabled),
                                    );
                                    ui.with_layout(
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(full_text)
                                                        .size(12.0)
                                                        .color(p.text_primary),
                                                )
                                                .truncate(),
                                            )
                                            .on_hover_text(full_text);
                                        },
                                    );
                                },
                            );
                        });
                        ui.add_space(SP_4);
                    }
                }
            }
        });
    }
}
