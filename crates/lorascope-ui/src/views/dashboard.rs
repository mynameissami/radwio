use egui::{RichText, Ui};
use lorascope_analytics::PacketStats;
use lorascope_domain::prelude::*;

use crate::components::{Badge, BadgeKind, Card, MetricTile};
use crate::navigation::NavigationSection;
use crate::theme::Theme;

pub struct DashboardView;

impl DashboardView {
    pub fn show(
        ui: &mut Ui,
        topology: &NetworkTopology,
        stats: &PacketStats,
        virtual_time_str: &str,
        nav_target: &mut NavigationSection,
    ) {
        ui.vertical(|ui| {
            ui.add_space(8.0);

            // Dashboard Header
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Laboratory Overview").size(18.0).strong().color(Theme::TEXT_PRIMARY));
                        Badge::show(ui, "Simulation Mode", BadgeKind::Info);
                    });
                    ui.label(
                        RichText::new(format!("Virtual Clock: {} • Project: LoRa Lab Alpha", virtual_time_str))
                            .size(11.0)
                            .color(Theme::TEXT_MUTED),
                    );
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(RichText::new("⚡ Simulator Controls").strong().color(Theme::ACCENT_CYAN)).clicked() {
                        *nav_target = NavigationSection::Simulator;
                    }
                    if ui.button(RichText::new("🕸️ Topology Canvas").color(Theme::TEXT_PRIMARY)).clicked() {
                        *nav_target = NavigationSection::Topology;
                    }
                });
            });

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(10.0);

            // Hero Metric Tiles (4-column responsive grid)
            ui.columns(4, |cols| {
                // Metric 1: Nodes
                MetricTile::show(
                    &mut cols[0],
                    "Network Nodes",
                    &format!("{}", topology.nodes.len()),
                    "1 Gateway • Star Topology",
                    Theme::ACCENT_CYAN,
                    None,
                );

                // Metric 2: Transmissions
                MetricTile::show(
                    &mut cols[1],
                    "Captured Packets",
                    &format!("{}", stats.total_transmitted),
                    &format!("{} Delivered • {} Lost", stats.total_received, stats.total_lost),
                    Theme::TEXT_PRIMARY,
                    None,
                );

                // Metric 3: Packet Delivery Ratio (PDR)
                let pdr = stats.delivery_ratio;
                let pdr_color = if pdr >= 0.9 {
                    Theme::ACCENT_GREEN
                } else if pdr >= 0.7 {
                    Theme::ACCENT_AMBER
                } else {
                    Theme::ACCENT_RED
                };

                MetricTile::show(
                    &mut cols[2],
                    "Delivery Ratio (PDR)",
                    &format!("{:.1}%", pdr * 100.0),
                    if stats.total_transmitted > 0 { "Channel QoS: Optimal" } else { "Awaiting traffic..." },
                    pdr_color,
                    Some(pdr as f32),
                );

                // Metric 4: Latency & Airtime
                MetricTile::show(
                    &mut cols[3],
                    "Average Latency",
                    &format!("{:.1} ms", stats.average_latency_ms),
                    &format!("Airtime Used: {:.1} ms", stats.total_airtime_ms),
                    Theme::ACCENT_PURPLE,
                    None,
                );
            });

            ui.add_space(14.0);

            // Two-column section: Active Star Network Nodes & Operational Status
            ui.columns(2, |cols| {
                Card::show(&mut cols[0], "Star Network Devices", "📡", Some(Theme::ACCENT_CYAN), |ui| {
                    if let Some(gw) = topology.coordinator() {
                        ui.horizontal(|ui| {
                            Badge::dot(ui, "Coordinator", BadgeKind::Info);
                            ui.label(RichText::new(&gw.name).strong().color(Theme::TEXT_PRIMARY));
                            ui.label(RichText::new(format!("(ID: {})", gw.id.0)).color(Theme::TEXT_MUTED));
                        });
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(format!(
                                "Freq: {:.1} MHz • Bandwidth: {} kHz • Spreading Factor: SF{} • Power: {} dBm",
                                gw.radio_config.frequency_hz as f64 / 1_000_000.0,
                                gw.radio_config.bandwidth.in_khz(),
                                gw.radio_config.spreading_factor.value(),
                                gw.tx_power_dbm
                            ))
                            .size(10.5)
                            .color(Theme::TEXT_SECONDARY),
                        );
                    }

                    ui.add_space(8.0);
                    ui.label(RichText::new("CONNECTED END NODES:").size(10.0).strong().color(Theme::TEXT_MUTED));
                    ui.add_space(4.0);

                    for end_node in topology.end_nodes() {
                        ui.horizontal(|ui| {
                            let (badge_text, kind) = match end_node.status {
                                NodeStatus::Active => ("Active", BadgeKind::Success),
                                NodeStatus::Sleeping => ("Sleeping", BadgeKind::Warning),
                                NodeStatus::Offline => ("Offline", BadgeKind::Error),
                            };
                            Badge::dot(ui, badge_text, kind);

                            ui.label(RichText::new(&end_node.name).strong().size(11.5));
                            ui.label(RichText::new(format!("Tx: {:.1}s (±{:.1}s)", end_node.tx_interval_secs, end_node.tx_jitter_secs)).size(10.5).color(Theme::TEXT_MUTED));
                            ui.label(RichText::new(format!("Loss: {:.0}%", end_node.packet_loss_rate * 100.0)).size(10.5).color(Theme::TEXT_SECONDARY));

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(RichText::new(format!("Sent: {}", end_node.packets_sent)).size(10.5).color(Theme::ACCENT_CYAN));
                            });
                        });
                        ui.add_space(2.0);
                    }
                });

                Card::show(&mut cols[1], "LoRa Physical Layer Telemetry", "⚡", Some(Theme::ACCENT_AMBER), |ui| {
                    ui.label(
                        RichText::new("Semtech SX126x/SX127x Modulation Parameters:")
                            .size(11.0)
                            .strong()
                            .color(Theme::TEXT_SECONDARY),
                    );
                    ui.add_space(6.0);

                    egui::Grid::new("lora_telemetry_grid").num_columns(2).spacing([18.0, 6.0]).show(ui, |ui| {
                        ui.label("Airtime Calculation:");
                        ui.label(RichText::new("Deterministic formula (Preamble + Payload symbols)").color(Theme::ACCENT_GREEN));
                        ui.end_row();

                        ui.label("Orthogonal Spreading:");
                        ui.label(RichText::new("SF7 to SF12 quasi-orthogonality enabled").color(Theme::TEXT_PRIMARY));
                        ui.end_row();

                        ui.label("Channel Propagation:");
                        ui.label(RichText::new("Log-distance path loss + randomized Rayleigh/shadow fading").color(Theme::TEXT_PRIMARY));
                        ui.end_row();

                        ui.label("Hardware Safety:");
                        ui.label(RichText::new("Wio-E5 serial commands sandboxed under Safety Policy").color(Theme::ACCENT_CYAN));
                        ui.end_row();
                    });

                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Tip: Click 'Topology Canvas' above to inspect live animated transmissions or drag nodes around.")
                            .size(10.5)
                            .color(Theme::TEXT_MUTED),
                    );
                });
            });
        });
    }
}
