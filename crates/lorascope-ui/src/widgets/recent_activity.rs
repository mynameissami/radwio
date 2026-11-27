use crate::icons::Icons;
use crate::theme::Theme;
use egui::{Frame, Margin, RichText, Stroke, Ui};
use lorascope_domain::prelude::*;
use lorascope_hardware::HardwareLogEntry;

pub struct RecentActivityWidget;

impl RecentActivityWidget {
    pub fn show(
        ui: &mut Ui,
        is_simulation_mode: bool,
        events: &[SimulationEventRecord],
        hardware_logs: &[HardwareLogEntry],
    ) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Recent Activity")
                        .size(14.0)
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(6.0);

                if is_simulation_mode {
                    if events.is_empty() {
                        ui.label(
                            RichText::new("No simulation events recorded yet.")
                                .size(11.5)
                                .color(p.text_disabled),
                        );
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
                            SimulationEvent::TransmissionCompleted { .. } => {
                                ("TX Completed", p.accent)
                            }
                            SimulationEvent::AckScheduled { .. } => {
                                ("ACK Scheduled", p.accent_blue)
                            }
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
                            ui.add_space(2.0);
                            ui.label(RichText::new(title).size(11.0).color(p.text_primary));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(time_str)
                                            .size(10.5)
                                            .family(egui::FontFamily::Monospace)
                                            .color(p.text_disabled),
                                    );
                                },
                            );
                        });
                        ui.add_space(3.0);
                    }
                } else if hardware_logs.is_empty() {
                    ui.label(
                        RichText::new("No hardware activity recorded yet.")
                            .size(11.5)
                            .color(p.text_disabled),
                    );
                } else {
                    for entry in hardware_logs.iter().rev().take(4) {
                        let dot_col = match entry.direction.as_str() {
                            "RX" => p.accent_green,
                            "TX" => p.accent,
                            "ERR" => p.accent_red,
                            _ => p.accent_blue,
                        };
                        let summary: String = entry.text.trim().chars().take(22).collect();
                        ui.horizontal(|ui| {
                            Icons::status_dot(ui, dot_col);
                            ui.add_space(2.0);
                            ui.label(RichText::new(summary).size(11.0).color(p.text_primary));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(
                                            entry.timestamp.format("%H:%M:%S").to_string(),
                                        )
                                        .size(10.5)
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.text_disabled),
                                    );
                                },
                            );
                        });
                        ui.add_space(3.0);
                    }
                }
            });
    }
}
