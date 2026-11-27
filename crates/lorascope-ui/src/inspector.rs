// RightInspector — node and packet inspector using kv_row

use crate::theme::Theme;
use crate::widgets::{card, kv_row, section_header, status_pill, Status};
use egui::{Grid, RichText, Ui};
use lorascope_domain::prelude::*;

use crate::components::{HexViewer, SignalMeter};

pub struct RightInspector;

impl RightInspector {
    pub fn show(
        ui: &mut Ui,
        selected_node: Option<&mut Node>,
        selected_packet: Option<&Packet>,
    ) -> bool {
        let mut node_mutated = false;
        let p = Theme::p();
        ui.vertical(|ui| {
            ui.add_space(8.0);

            // Header row
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("INSPECTOR")
                        .size(11.0)
                        .strong()
                        .color(p.text_disabled),
                );
                if selected_node.is_some() {
                    status_pill(ui, "Node", Status::Accent);
                } else if selected_packet.is_some() {
                    status_pill(ui, "Packet", Status::Neutral);
                }
            });
            ui.separator();
            ui.add_space(8.0);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if let Some(node) = selected_node {
                        node_mutated = Self::show_node(ui, node);
                    } else if let Some(packet) = selected_packet {
                        Self::show_packet(ui, packet);
                    } else {
                        // Empty state
                        ui.vertical_centered(|ui| {
                            ui.add_space(60.0);
                            ui.label(RichText::new("—").size(32.0).color(p.text_disabled));
                            ui.add_space(12.0);
                            ui.label(
                                RichText::new("Nothing selected")
                                    .size(14.0)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(
                                    "Click a node on the topology canvas or a packet row to inspect.",
                                )
                                .size(12.0)
                                .color(p.text_secondary),
                            );
                        });
                    }
                });
        });
        node_mutated
    }

    fn show_node(ui: &mut Ui, node: &mut Node) -> bool {
        let mut changed = false;
        let p = Theme::p();

        // Node name + status pill
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(&node.name)
                    .size(16.0)
                    .strong()
                    .color(p.text_primary),
            );
            let (text, st) = match node.status {
                NodeStatus::Active => ("Active", Status::Ok),
                NodeStatus::Sleeping => ("Sleeping", Status::Warn),
                NodeStatus::Offline => ("Offline", Status::Err),
            };
            status_pill(ui, text, st);
        });
        ui.label(
            RichText::new(format!("ID: Node-{}  •  Role: {:?}", node.id.0, node.role))
                .size(12.0)
                .color(p.text_secondary),
        );
        ui.add_space(12.0);

        // Status / stats section
        card(ui, |ui| {
            section_header(ui, "", "Status", None);
            Grid::new("ni_status_grid")
                .num_columns(2)
                .spacing([8.0, 6.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("State").size(13.0).color(p.text_secondary));
                    egui::ComboBox::from_id_salt("node_status_cb")
                        .selected_text(format!("{:?}", node.status))
                        .show_ui(ui, |ui| {
                            changed |= ui
                                .selectable_value(&mut node.status, NodeStatus::Active, "Active")
                                .changed();
                            changed |= ui
                                .selectable_value(
                                    &mut node.status,
                                    NodeStatus::Sleeping,
                                    "Sleeping",
                                )
                                .changed();
                            changed |= ui
                                .selectable_value(&mut node.status, NodeStatus::Offline, "Offline")
                                .changed();
                        });
                    ui.end_row();
                    kv_row(ui, "Packets Sent", &format!("{}", node.packets_sent));
                    kv_row(
                        ui,
                        "Packets Received",
                        &format!("{}", node.packets_received),
                    );
                });
        });

        ui.add_space(8.0);

        if node.role == NodeRole::EndNode {
            card(ui, |ui| {
                section_header(ui, "", "Traffic Profile", None);
                Grid::new("ni_traffic_grid")
                    .num_columns(2)
                    .spacing([8.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("Interval (s)")
                                .size(13.0)
                                .color(p.text_secondary),
                        );
                        changed |= ui
                            .add(
                                egui::DragValue::new(&mut node.tx_interval_secs)
                                    .speed(0.1)
                                    .range(0.5..=60.0),
                            )
                            .changed();
                        ui.end_row();
                        ui.label(
                            RichText::new("Jitter (s)")
                                .size(13.0)
                                .color(p.text_secondary),
                        );
                        changed |= ui
                            .add(
                                egui::DragValue::new(&mut node.tx_jitter_secs)
                                    .speed(0.05)
                                    .range(0.0..=5.0),
                            )
                            .changed();
                        ui.end_row();
                        ui.label(
                            RichText::new("Packet Loss")
                                .size(13.0)
                                .color(p.text_secondary),
                        );
                        let mut loss_pct = (node.packet_loss_rate * 100.0).round() as u32;
                        if ui
                            .add(egui::Slider::new(&mut loss_pct, 0..=100).suffix("%"))
                            .changed()
                        {
                            node.packet_loss_rate = (loss_pct as f64) / 100.0;
                            changed = true;
                        }
                        ui.end_row();
                    });
            });
            ui.add_space(8.0);
        }

        card(ui, |ui| {
            section_header(ui, "", "Radio Parameters", None);
            Grid::new("ni_radio_grid")
                .num_columns(2)
                .spacing([8.0, 6.0])
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("Spreading Factor")
                            .size(13.0)
                            .color(p.text_secondary),
                    );
                    egui::ComboBox::from_id_salt("node_sf_cb")
                        .selected_text(format!("SF{}", node.radio_config.spreading_factor.value()))
                        .show_ui(ui, |ui| {
                            for &sf in SpreadingFactor::all() {
                                changed |= ui
                                    .selectable_value(
                                        &mut node.radio_config.spreading_factor,
                                        sf,
                                        format!("SF{}", sf.value()),
                                    )
                                    .changed();
                            }
                        });
                    ui.end_row();
                    ui.label(
                        RichText::new("Bandwidth")
                            .size(13.0)
                            .color(p.text_secondary),
                    );
                    egui::ComboBox::from_id_salt("node_bw_cb")
                        .selected_text(format!("{} kHz", node.radio_config.bandwidth.in_khz()))
                        .show_ui(ui, |ui| {
                            for &bw in Bandwidth::all() {
                                changed |= ui
                                    .selectable_value(
                                        &mut node.radio_config.bandwidth,
                                        bw,
                                        format!("{} kHz", bw.in_khz()),
                                    )
                                    .changed();
                            }
                        });
                    ui.end_row();
                    ui.label(
                        RichText::new("Coding Rate")
                            .size(13.0)
                            .color(p.text_secondary),
                    );
                    egui::ComboBox::from_id_salt("node_cr_cb")
                        .selected_text(format!("4/{}", node.radio_config.coding_rate.denominator()))
                        .show_ui(ui, |ui| {
                            for &cr in CodingRate::all() {
                                changed |= ui
                                    .selectable_value(
                                        &mut node.radio_config.coding_rate,
                                        cr,
                                        format!("4/{}", cr.denominator()),
                                    )
                                    .changed();
                            }
                        });
                    ui.end_row();
                    ui.label(RichText::new("Tx Power").size(13.0).color(p.text_secondary));
                    changed |= ui
                        .add(
                            egui::DragValue::new(&mut node.tx_power_dbm)
                                .range(2..=22)
                                .suffix(" dBm"),
                        )
                        .changed();
                    ui.end_row();
                    kv_row(
                        ui,
                        "ToA (20 B)",
                        &format!("{:.1} ms", node.radio_config.calculate_time_on_air_ms(20)),
                    );
                });
        });
        changed
    }

    fn show_packet(ui: &mut Ui, packet: &Packet) {
        let p = Theme::p();

        // Packet header
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Packet {}", packet.id))
                    .size(15.0)
                    .strong()
                    .color(p.text_primary)
                    .family(egui::FontFamily::Monospace),
            );
            let (text, st) = match packet.status {
                PacketStatus::Delivered => ("Delivered", Status::Ok),
                PacketStatus::Lost => ("Lost", Status::Err),
                PacketStatus::Transmitting => ("In Flight", Status::Accent),
                PacketStatus::Collided => ("Collided", Status::Warn),
                PacketStatus::Created => ("Created", Status::Neutral),
            };
            status_pill(ui, text, st);
        });
        ui.add_space(12.0);

        card(ui, |ui| {
            section_header(ui, "", "Packet Details", None);
            Grid::new("pkt_props_grid")
                .num_columns(2)
                .spacing([8.0, 6.0])
                .show(ui, |ui| {
                    kv_row(ui, "Source", &format!("{}", packet.header.source_id));
                    kv_row(ui, "Dest", &format!("{}", packet.header.destination_id));
                    kv_row(ui, "Seq", &format!("#{:03}", packet.header.sequence_number));
                    kv_row(
                        ui,
                        "SF",
                        &format!("SF{}", packet.header.spreading_factor.value()),
                    );
                    kv_row(ui, "ToA", &format!("{:.2} ms", packet.header.airtime_ms));
                    kv_row(ui, "Created", &format!("{} ms", packet.created_at_ms));
                    if let Some(comp) = packet.completed_at_ms {
                        kv_row(ui, "Completed", &format!("{} ms", comp));
                        if let Some(start) = packet.transmission_start_ms {
                            kv_row(ui, "Latency", &format!("{} ms", comp.saturating_sub(start)));
                        }
                    }
                    ui.label(RichText::new("Signal").size(13.0).color(p.text_secondary));
                    SignalMeter::show(ui, packet.rssi_dbm, packet.snr_db);
                    ui.end_row();
                });
        });

        ui.add_space(8.0);
        card(ui, |ui| {
            section_header(ui, "", "Payload", None);
            HexViewer::show(ui, &packet.payload);
        });
    }
}
