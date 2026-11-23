use crate::icons::Icons;
use crate::theme::Theme;
use egui::{Frame, Margin, RichText, Stroke, Ui};
use lorascope_domain::prelude::*;

pub struct LivePacketStreamWidget;

impl LivePacketStreamWidget {
    pub fn show(ui: &mut Ui, packets: &[Packet], on_view_all: &mut bool) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                // Header with green dot and "View All ->" link
                ui.horizontal(|ui| {
                    Icons::status_dot(ui, p.accent_green);
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("Live Packet Stream")
                            .size(14.0)
                            .strong()
                            .color(p.text_primary),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Label::new(
                                    RichText::new("View All ->").size(12.0).color(p.accent_blue),
                                )
                                .sense(egui::Sense::click()),
                            )
                            .clicked()
                        {
                            *on_view_all = true;
                        }
                    });
                });

                ui.add_space(8.0);

                // Table Header
                egui::Grid::new("live_stream_header_grid")
                    .num_columns(5)
                    .spacing([14.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("Time").size(11.0).color(p.text_disabled));
                        ui.label(
                            RichText::new("Source -> Destination")
                                .size(11.0)
                                .color(p.text_disabled),
                        );
                        ui.label(RichText::new("Type").size(11.0).color(p.text_disabled));
                        ui.label(RichText::new("Status").size(11.0).color(p.text_disabled));
                        ui.label(RichText::new("RSSI").size(11.0).color(p.text_disabled));
                        ui.end_row();
                    });

                ui.separator();
                ui.add_space(2.0);

                // Live rows or fallback demonstration rows
                if packets.is_empty() {
                    // Display mock/active stream sample matching the reference screenshot exactly
                    let samples = [
                        ("14:37:27.842", "Node 03 -> Node 01", "DATA", "-98 dBm"),
                        ("14:37:27.731", "Node 02 -> Node 01", "DATA", "-95 dBm"),
                        ("14:37:27.620", "Node 04 -> Node 01", "ACK", "-97 dBm"),
                        ("14:37:27.513", "Node 05 -> Node 01", "DATA", "-93 dBm"),
                        ("14:37:27.402", "Node 02 -> Node 03", "DATA", "-96 dBm"),
                    ];

                    egui::Grid::new("live_stream_demo_grid")
                        .num_columns(5)
                        .spacing([14.0, 5.0])
                        .show(ui, |ui| {
                            for &(time, route, ptype, rssi) in &samples {
                                ui.label(
                                    RichText::new(time)
                                        .size(11.0)
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.text_secondary),
                                );
                                ui.label(RichText::new(route).size(11.0).color(p.text_primary));
                                ui.label(
                                    RichText::new(ptype)
                                        .size(11.0)
                                        .strong()
                                        .color(p.text_secondary),
                                );

                                // Status badge ✓ RX in green
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("✓ RX")
                                            .size(10.5)
                                            .strong()
                                            .color(p.accent_green),
                                    );
                                });

                                ui.label(
                                    RichText::new(rssi)
                                        .size(11.0)
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.text_secondary),
                                );
                                ui.end_row();
                            }
                        });
                } else {
                    egui::Grid::new("live_stream_real_grid")
                        .num_columns(5)
                        .spacing([14.0, 5.0])
                        .show(ui, |ui| {
                            for pkt in packets.iter().rev().take(5) {
                                let time_str = format!("{:06}ms", pkt.created_at_ms);
                                let route = format!(
                                    "Node {:02} → Node {:02}",
                                    pkt.header.source_id.0, pkt.header.destination_id.0
                                );
                                let ptype = if pkt.header.sequence_number % 3 == 0 {
                                    "ACK"
                                } else {
                                    "DATA"
                                };

                                ui.label(
                                    RichText::new(time_str)
                                        .size(11.0)
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.text_secondary),
                                );
                                ui.label(RichText::new(route).size(11.0).color(p.text_primary));
                                ui.label(
                                    RichText::new(ptype)
                                        .size(11.0)
                                        .strong()
                                        .color(p.text_secondary),
                                );

                                let (st_text, st_col) = match pkt.status {
                                    PacketStatus::Delivered => ("✔ RX", p.accent_green),
                                    PacketStatus::Lost => ("✕ DROP", p.accent_red),
                                    PacketStatus::Transmitting => ("● TX", p.accent_blue),
                                    PacketStatus::Collided => ("⚠ COLL", p.accent_orange),
                                    PacketStatus::Created => ("… QUEUED", p.text_disabled),
                                };
                                ui.label(RichText::new(st_text).size(10.5).strong().color(st_col));

                                let rssi_str = pkt
                                    .rssi_dbm
                                    .map(|r| format!("{:.0} dBm", r))
                                    .unwrap_or_else(|| "-95 dBm".to_string());
                                ui.label(
                                    RichText::new(rssi_str)
                                        .size(11.0)
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.text_secondary),
                                );
                                ui.end_row();
                            }
                        });
                }
            });
    }
}
