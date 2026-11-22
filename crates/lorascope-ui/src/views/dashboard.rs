use egui::{RichText, Ui};
use lorascope_analytics::PacketStats;
use lorascope_domain::prelude::*;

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
            ui.horizontal(|ui| {
                ui.label(RichText::new("Laboratory Overview").size(18.0).strong().color(Theme::TEXT_PRIMARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(RichText::new("Open Simulator ⚡").color(Theme::ACCENT_CYAN)).clicked() {
                        *nav_target = NavigationSection::Simulator;
                    }
                    if ui.button(RichText::new("Topology Canvas 🕸️").color(Theme::TEXT_PRIMARY)).clicked() {
                        *nav_target = NavigationSection::Topology;
                    }
                });
            });
            ui.separator();
            ui.add_space(8.0);

            // Metrics Cards Grid
            ui.columns(4, |cols| {
                // Card 1: Network Nodes
                egui::Frame::new()
                    .fill(Theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                    .corner_radius(8)
                    .inner_margin(12)
                    .show(&mut cols[0], |ui| {
                        ui.label(RichText::new("NETWORK NODES").size(10.0).strong().color(Theme::TEXT_MUTED));
                        ui.label(RichText::new(format!("{}", topology.nodes.len())).size(24.0).strong().color(Theme::ACCENT_CYAN));
                        ui.label(RichText::new("1 Gateway • 4 End Nodes").size(11.0).color(Theme::TEXT_SECONDARY));
                    });

                // Card 2: Packets Transmitted
                egui::Frame::new()
                    .fill(Theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                    .corner_radius(8)
                    .inner_margin(12)
                    .show(&mut cols[1], |ui| {
                        ui.label(RichText::new("TOTAL PACKETS").size(10.0).strong().color(Theme::TEXT_MUTED));
                        ui.label(RichText::new(format!("{}", stats.total_transmitted)).size(24.0).strong().color(Theme::TEXT_PRIMARY));
                        ui.label(RichText::new(format!("{} Received • {} Lost", stats.total_received, stats.total_lost)).size(11.0).color(Theme::TEXT_SECONDARY));
                    });

                // Card 3: Delivery Ratio (PDR)
                let pdr_pct = (stats.delivery_ratio * 100.0).round();
                let pdr_color = if pdr_pct >= 90.0 {
                    Theme::ACCENT_GREEN
                } else if pdr_pct >= 70.0 {
                    Theme::ACCENT_AMBER
                } else {
                    Theme::ACCENT_RED
                };

                egui::Frame::new()
                    .fill(Theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                    .corner_radius(8)
                    .inner_margin(12)
                    .show(&mut cols[2], |ui| {
                        ui.label(RichText::new("DELIVERY RATIO (PDR)").size(10.0).strong().color(Theme::TEXT_MUTED));
                        ui.label(RichText::new(format!("{:.1}%", pdr_pct)).size(24.0).strong().color(pdr_color));
                        ui.label(RichText::new("Provenance: Simulation").size(11.0).color(Theme::TEXT_SECONDARY));
                    });

                // Card 4: Virtual Time & Avg Latency
                egui::Frame::new()
                    .fill(Theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                    .corner_radius(8)
                    .inner_margin(12)
                    .show(&mut cols[3], |ui| {
                        ui.label(RichText::new("AVG LATENCY / TIME").size(10.0).strong().color(Theme::TEXT_MUTED));
                        ui.label(RichText::new(format!("{:.1} ms", stats.average_latency_ms)).size(24.0).strong().color(Theme::ACCENT_PURPLE));
                        ui.label(RichText::new(format!("Virtual: {}", virtual_time_str)).size(11.0).color(Theme::TEXT_SECONDARY));
                    });
            });

            ui.add_space(14.0);

            // Two-column layout: Active Topology Summary and Quick Experiment Guide
            ui.columns(2, |cols| {
                egui::Frame::new()
                    .fill(Theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                    .corner_radius(8)
                    .inner_margin(14)
                    .show(&mut cols[0], |ui| {
                        ui.label(RichText::new("Active Star Topology").strong().size(13.0).color(Theme::ACCENT_CYAN));
                        ui.separator();
                        ui.add_space(4.0);

                        if let Some(gw) = topology.coordinator() {
                            ui.label(RichText::new(format!("Coordinator: {} (ID: {})", gw.name, gw.id.0)).strong());
                            ui.label(format!("Frequency: {:.1} MHz • BW: {} kHz • SF{}", 
                                gw.radio_config.frequency_hz as f64 / 1_000_000.0,
                                gw.radio_config.bandwidth.in_khz(),
                                gw.radio_config.spreading_factor.value()
                            ));
                        }

                        ui.add_space(6.0);
                        ui.label(RichText::new("Connected End Nodes:").size(11.0).color(Theme::TEXT_MUTED));
                        for end_node in topology.end_nodes() {
                            ui.horizontal(|ui| {
                                let (status_dot, color) = match end_node.status {
                                    NodeStatus::Active => ("●", Theme::ACCENT_GREEN),
                                    NodeStatus::Sleeping => ("○", Theme::ACCENT_AMBER),
                                    NodeStatus::Offline => ("×", Theme::ACCENT_RED),
                                };
                                ui.label(RichText::new(status_dot).color(color));
                                ui.label(format!("{} (Node-{})", end_node.name, end_node.id.0));
                                ui.label(RichText::new(format!("Interval: {:.1}s • Loss: {:.0}%", end_node.tx_interval_secs, end_node.packet_loss_rate * 100.0)).size(11.0).color(Theme::TEXT_MUTED));
                            });
                        }
                    });

                egui::Frame::new()
                    .fill(Theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                    .corner_radius(8)
                    .inner_margin(14)
                    .show(&mut cols[1], |ui| {
                        ui.label(RichText::new("Engineering Principles & Guidelines").strong().size(13.0).color(Theme::ACCENT_AMBER));
                        ui.separator();
                        ui.add_space(4.0);

                        ui.label("1. Discrete-Event Scheduling: Virtual time advances per scheduled transmission and reception event.");
                        ui.label("2. Data Provenance: All metrics are explicitly tagged with Simulation, Hardware, or Imported measurement.");
                        ui.label("3. Reproducible Research: Fixed random seed produces identical packet trajectories.");
                        ui.label("4. Hardware Safety: Physical Wio-E5 interaction requires explicit user authorization.");
                    });
            });
        });
    }
}
