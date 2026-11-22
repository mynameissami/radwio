// DashboardView — stat_tile row + device cards

use crate::theme::Theme;
use crate::widgets::{card, kv_row, section_header, stat_tile, status_pill, Status};
use egui::{Grid, RichText, Ui};
use lorascope_analytics::PacketStats;
use lorascope_domain::prelude::*;

use crate::navigation::NavigationSection;

pub struct DashboardView;

impl DashboardView {
    pub fn show(
        ui: &mut Ui,
        topology: &NetworkTopology,
        stats: &PacketStats,
        virtual_time_str: &str,
        nav_target: &mut NavigationSection,
    ) {
        let p = Theme::p();
        ui.vertical(|ui| {
            // Page header
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Dashboard")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                status_pill(ui, "Simulation", Status::Accent);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::widgets::secondary_button(ui, "Topology").clicked() {
                        *nav_target = NavigationSection::Topology;
                    }
                    if crate::widgets::secondary_button(ui, "Simulator").clicked() {
                        *nav_target = NavigationSection::Simulator;
                    }
                });
            });
            ui.label(
                RichText::new(format!("Virtual Clock: {}  ·  Star Topology", virtual_time_str))
                    .size(12.0)
                    .color(p.text_secondary),
            );

            ui.add_space(24.0);

            // Stat tile row
            ui.columns(4, |cols| {
                stat_tile(
                    &mut cols[0],
                    "Nodes",
                    &format!("{}", topology.nodes.len()),
                    Some("1 Gateway · Star"),
                );
                stat_tile(
                    &mut cols[1],
                    "Packets Sent",
                    &format!("{}", stats.total_transmitted),
                    Some(&format!("{} delivered · {} lost", stats.total_received, stats.total_lost)),
                );
                let pdr_pct = format!("{:.1}%", stats.delivery_ratio * 100.0);
                stat_tile(
                    &mut cols[2],
                    "PDR",
                    &pdr_pct,
                    if stats.total_transmitted > 0 { Some("Packet Delivery Ratio") } else { Some("Awaiting traffic") },
                );
                stat_tile(
                    &mut cols[3],
                    "Avg Latency",
                    &format!("{:.1}ms", stats.average_latency_ms),
                    Some(&format!("Airtime: {:.1}ms total", stats.total_airtime_ms)),
                );
            });

            ui.add_space(16.0);

            // Two-column detail cards
            ui.columns(2, |cols| {
                // Network summary card
                card(&mut cols[0], |ui| {
                    section_header(ui, "", "Network Summary", Some("Device overview"));

                    // Gateway
                    if let Some(gw) = topology.coordinator() {
                        ui.horizontal(|ui| {
                            status_pill(ui, "Gateway", Status::Accent);
                            ui.label(RichText::new(&gw.name).size(13.0).strong().color(p.text_primary));
                        });
                        ui.label(
                            RichText::new(format!(
                                "Freq {:.1} MHz · BW {} kHz · SF{} · {} dBm",
                                gw.radio_config.frequency_hz as f64 / 1_000_000.0,
                                gw.radio_config.bandwidth.in_khz(),
                                gw.radio_config.spreading_factor.value(),
                                gw.tx_power_dbm,
                            ))
                            .size(12.0)
                            .color(p.text_secondary),
                        );
                    }

                    ui.add_space(12.0);
                    ui.label(
                        RichText::new("END NODES")
                            .size(11.0)
                            .strong()
                            .color(p.text_disabled),
                    );
                    ui.add_space(4.0);

                    for end_node in topology.end_nodes() {
                        ui.horizontal(|ui| {
                            let (st_text, st) = match end_node.status {
                                NodeStatus::Active  => ("Active",   Status::Ok),
                                NodeStatus::Sleeping=> ("Sleeping", Status::Warn),
                                NodeStatus::Offline => ("Offline",  Status::Err),
                            };
                            status_pill(ui, st_text, st);
                            ui.label(RichText::new(&end_node.name).size(13.0).strong());
                            ui.label(
                                RichText::new(format!(
                                    "Tx {:.1}s ± {:.1}s · Loss {:.0}%",
                                    end_node.tx_interval_secs,
                                    end_node.tx_jitter_secs,
                                    end_node.packet_loss_rate * 100.0,
                                ))
                                .size(12.0)
                                .color(p.text_secondary),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("{} tx", end_node.packets_sent))
                                        .size(12.0)
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.accent),
                                );
                            });
                        });
                        ui.add_space(4.0);
                    }
                });

                // LoRa physical layer card
                card(&mut cols[1], |ui| {
                    section_header(ui, "", "LoRa Physical Layer", Some("SX126x/SX127x parameters"));

                    Grid::new("lora_telemetry_grid")
                        .num_columns(2)
                        .spacing([16.0, 8.0])
                        .show(ui, |ui| {
                            kv_row(ui, "Airtime Model",     "Deterministic formula");
                            kv_row(ui, "Spreading",         "SF7–SF12 quasi-orthogonal");
                            kv_row(ui, "Channel Propagation","Log-distance + fading");
                            kv_row(ui, "Hardware Safety",   "Wio-E5 sandboxed");
                        });

                    ui.add_space(12.0);
                    ui.label(
                        RichText::new("Open the Topology Canvas for live animated transmissions and node dragging.")
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                });
            });
        });
    }
}
