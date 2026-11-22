use egui::{RichText, Ui};
use lorascope_domain::prelude::*;

use crate::theme::Theme;

pub struct RightInspector;

impl RightInspector {
    pub fn show(ui: &mut Ui, selected_node: Option<&mut Node>, selected_packet: Option<&Packet>) {
        ui.vertical(|ui| {
            ui.add_space(6.0);
            ui.label(RichText::new("PROPERTIES INSPECTOR").size(11.0).strong().color(Theme::TEXT_MUTED));
            ui.separator();
            ui.add_space(4.0);

            if let Some(node) = selected_node {
                Self::show_node_inspector(ui, node);
            } else if let Some(packet) = selected_packet {
                Self::show_packet_inspector(ui, packet);
            } else {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.label(RichText::new("🔍").size(28.0));
                    ui.add_space(8.0);
                    ui.label(RichText::new("No element selected").size(12.0).color(Theme::TEXT_MUTED));
                    ui.label(
                        RichText::new("Click a node in the 2D topology or select a packet in the table to inspect properties.")
                            .size(11.0)
                            .color(Theme::TEXT_MUTED),
                    );
                });
            }
        });
    }

    fn show_node_inspector(ui: &mut Ui, node: &mut Node) {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("📡 {}", node.name))
                    .size(15.0)
                    .strong()
                    .color(Theme::ACCENT_CYAN),
            );
        });
        ui.label(
            RichText::new(format!("ID: Node-{} • Role: {:?}", node.id.0, node.role))
                .size(11.0)
                .color(Theme::TEXT_SECONDARY),
        );
        ui.add_space(8.0);

        egui::Grid::new("node_status_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label("Status:");
                egui::ComboBox::from_id_salt("node_status_cb")
                    .selected_text(format!("{:?}", node.status))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut node.status, NodeStatus::Active, "Active");
                        ui.selectable_value(&mut node.status, NodeStatus::Sleeping, "Sleeping");
                        ui.selectable_value(&mut node.status, NodeStatus::Offline, "Offline");
                    });
                ui.end_row();

                ui.label("Packets Sent:");
                ui.label(RichText::new(format!("{}", node.packets_sent)).strong());
                ui.end_row();

                ui.label("Packets Received:");
                ui.label(RichText::new(format!("{}", node.packets_received)).strong());
                ui.end_row();
            });

        if node.role == NodeRole::EndNode {
            ui.add_space(10.0);
            ui.label(
                RichText::new("Traffic Profile")
                    .size(12.0)
                    .strong()
                    .color(Theme::ACCENT_AMBER),
            );
            ui.separator();

            egui::Grid::new("node_traffic_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label("Interval (s):");
                    ui.add(
                        egui::DragValue::new(&mut node.tx_interval_secs)
                            .speed(0.1)
                            .range(0.5..=60.0),
                    );
                    ui.end_row();

                    ui.label("Jitter (s):");
                    ui.add(
                        egui::DragValue::new(&mut node.tx_jitter_secs)
                            .speed(0.05)
                            .range(0.0..=5.0),
                    );
                    ui.end_row();

                    ui.label("Loss Rate:");
                    let mut loss_pct = (node.packet_loss_rate * 100.0).round() as u32;
                    if ui
                        .add(egui::Slider::new(&mut loss_pct, 0..=100).suffix("%"))
                        .changed()
                    {
                        node.packet_loss_rate = (loss_pct as f64) / 100.0;
                    }
                    ui.end_row();
                });
        }

        ui.add_space(10.0);
        ui.label(
            RichText::new("Radio Parameters")
                .size(12.0)
                .strong()
                .color(Theme::ACCENT_GREEN),
        );
        ui.separator();

        egui::Grid::new("node_radio_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label("Spreading Factor:");
                egui::ComboBox::from_id_salt("node_sf_cb")
                    .selected_text(format!("SF{}", node.radio_config.spreading_factor.value()))
                    .show_ui(ui, |ui| {
                        for &sf in SpreadingFactor::all() {
                            ui.selectable_value(
                                &mut node.radio_config.spreading_factor,
                                sf,
                                format!("SF{}", sf.value()),
                            );
                        }
                    });
                ui.end_row();

                ui.label("Bandwidth:");
                egui::ComboBox::from_id_salt("node_bw_cb")
                    .selected_text(format!("{} kHz", node.radio_config.bandwidth.in_khz()))
                    .show_ui(ui, |ui| {
                        for &bw in Bandwidth::all() {
                            ui.selectable_value(
                                &mut node.radio_config.bandwidth,
                                bw,
                                format!("{} kHz", bw.in_khz()),
                            );
                        }
                    });
                ui.end_row();

                ui.label("Coding Rate:");
                egui::ComboBox::from_id_salt("node_cr_cb")
                    .selected_text(format!("4/{}", node.radio_config.coding_rate.denominator()))
                    .show_ui(ui, |ui| {
                        for &cr in CodingRate::all() {
                            ui.selectable_value(
                                &mut node.radio_config.coding_rate,
                                cr,
                                format!("4/{}", cr.denominator()),
                            );
                        }
                    });
                ui.end_row();

                ui.label("Tx Power (dBm):");
                ui.add(egui::DragValue::new(&mut node.tx_power_dbm).range(2..=22));
                ui.end_row();

                ui.label("Time on Air (20B):");
                let toa = node.radio_config.calculate_time_on_air_ms(20);
                ui.label(
                    RichText::new(format!("{:.1} ms", toa))
                        .strong()
                        .color(Theme::ACCENT_CYAN),
                );
                ui.end_row();
            });
    }

    fn show_packet_inspector(ui: &mut Ui, packet: &Packet) {
        ui.label(
            RichText::new(format!("📦 Packet {}", packet.id))
                .size(15.0)
                .strong()
                .color(Theme::ACCENT_CYAN),
        );
        ui.label(
            RichText::new(format!("Status: {:?}", packet.status))
                .size(12.0)
                .color(match packet.status {
                    PacketStatus::Delivered => Theme::ACCENT_GREEN,
                    PacketStatus::Lost => Theme::ACCENT_RED,
                    PacketStatus::Transmitting => Theme::ACCENT_AMBER,
                    PacketStatus::Collided => Theme::ACCENT_PURPLE,
                    PacketStatus::Created => Theme::TEXT_SECONDARY,
                }),
        );
        ui.add_space(8.0);

        egui::Grid::new("packet_props_grid")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.label("Source:");
                ui.label(RichText::new(format!("{}", packet.header.source_id)).strong());
                ui.end_row();

                ui.label("Destination:");
                ui.label(RichText::new(format!("{}", packet.header.destination_id)).strong());
                ui.end_row();

                ui.label("Seq Number:");
                ui.label(RichText::new(format!("#{}", packet.header.sequence_number)).strong());
                ui.end_row();

                ui.label("Spreading Factor:");
                ui.label(format!("SF{}", packet.header.spreading_factor.value()));
                ui.end_row();

                ui.label("Time on Air:");
                ui.label(format!("{:.2} ms", packet.header.airtime_ms));
                ui.end_row();

                ui.label("Created At:");
                ui.label(format!("{} ms", packet.created_at_ms));
                ui.end_row();

                if let Some(comp) = packet.completed_at_ms {
                    ui.label("Completed At:");
                    ui.label(format!("{} ms", comp));
                    ui.end_row();

                    if let Some(start) = packet.transmission_start_ms {
                        ui.label("Total Latency:");
                        ui.label(format!("{} ms", comp.saturating_sub(start)));
                        ui.end_row();
                    }
                }

                if let Some(rssi) = packet.rssi_dbm {
                    ui.label("RSSI:");
                    ui.label(RichText::new(format!("{:.1} dBm", rssi)).color(Theme::ACCENT_CYAN));
                    ui.end_row();
                }

                if let Some(snr) = packet.snr_db {
                    ui.label("SNR:");
                    ui.label(RichText::new(format!("{:.1} dB", snr)).color(Theme::ACCENT_CYAN));
                    ui.end_row();
                }
            });

        ui.add_space(10.0);
        ui.label(
            RichText::new("Payload Data")
                .size(12.0)
                .strong()
                .color(Theme::TEXT_PRIMARY),
        );
        ui.separator();

        ui.label(
            RichText::new("String View:")
                .size(10.0)
                .color(Theme::TEXT_MUTED),
        );
        egui::Frame::new()
            .fill(Theme::BG_DARK)
            .corner_radius(4)
            .inner_margin(6)
            .show(ui, |ui| {
                ui.label(
                    RichText::new(&packet.payload_preview)
                        .family(egui::FontFamily::Monospace)
                        .size(11.0)
                        .color(Theme::TEXT_PRIMARY),
                );
            });

        ui.add_space(4.0);
        ui.label(
            RichText::new("Hex Dump:")
                .size(10.0)
                .color(Theme::TEXT_MUTED),
        );
        let hex_view: String = packet
            .payload
            .iter()
            .map(|b| format!("{:02X} ", b))
            .collect();
        egui::Frame::new()
            .fill(Theme::BG_DARK)
            .corner_radius(4)
            .inner_margin(6)
            .show(ui, |ui| {
                ui.label(
                    RichText::new(hex_view)
                        .family(egui::FontFamily::Monospace)
                        .size(10.0)
                        .color(Theme::ACCENT_CYAN),
                );
            });
    }
}
