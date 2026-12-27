use crate::theme::Theme;
use crate::widgets::card::{dashboard_card, SP_12, SP_8};
use crate::widgets::secondary_button;
use egui::{RichText, Ui};
use radwio_domain::prelude::*;
use radwio_hardware::HardwareLogEntry;

pub struct LivePacketStreamWidget;

impl LivePacketStreamWidget {
    pub fn show(
        ui: &mut Ui,
        is_simulation_mode: bool,
        packets: &[Packet],
        hardware_logs: &[HardwareLogEntry],
        card_height: f32,
        on_view_all: &mut bool,
    ) {
        let p = Theme::p();
        let title = if is_simulation_mode {
            "Live Packet Stream"
        } else {
            "Hardware Serial Stream"
        };

        let mut view_all_btn = |ui: &mut Ui| {
            if secondary_button(ui, "View All →").clicked() {
                *on_view_all = true;
            }
        };

        dashboard_card(ui, title, card_height, Some(&mut view_all_btn), |ui| {
            if is_simulation_mode {
                if packets.is_empty() {
                    ui.add_space(SP_12);
                    ui.vertical_centered(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    "No packets transmitted yet. Click Run in the top bar.",
                                )
                                .size(12.0)
                                .color(p.text_muted),
                            )
                            .wrap(),
                        );
                    });
                    ui.add_space(SP_8);
                    return;
                }

                // Single unified Grid so headers and rows always align strictly, wrapped in horizontal scroll for responsiveness
                egui::ScrollArea::horizontal().show(ui, |ui| {
                    egui::Grid::new("live_stream_sim_unified_grid")
                        .num_columns(5)
                        .striped(true)
                        .spacing([14.0, 5.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("Time").size(11.0).color(p.text_disabled));
                            ui.label(RichText::new("Route").size(11.0).color(p.text_disabled));
                            ui.label(RichText::new("SF").size(11.0).color(p.text_disabled));
                            ui.label(RichText::new("Status").size(11.0).color(p.text_disabled));
                            ui.label(RichText::new("RSSI").size(11.0).color(p.text_disabled));
                            ui.end_row();

                            for pkt in packets.iter().rev().take(5) {
                                let time_str = format!("{:>6} ms", pkt.created_at_ms);
                                let route = format!(
                                    "Node {:02} -> Node {:02}",
                                    pkt.header.source_id.0, pkt.header.destination_id.0
                                );
                                let sf_str = format!("SF{}", pkt.header.spreading_factor.value());

                                ui.label(
                                    RichText::new(time_str)
                                        .size(11.0)
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.text_secondary),
                                );
                                ui.label(RichText::new(route).size(11.0).color(p.text_primary));
                                ui.label(
                                    RichText::new(sf_str)
                                        .size(11.0)
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.text_secondary),
                                );

                                let (st_text, st_col) = match pkt.status {
                                    PacketStatus::Delivered => ("DELIVERED", p.accent_green),
                                    PacketStatus::Lost => ("LOST", p.accent_red),
                                    PacketStatus::Transmitting => ("TX...", p.accent_blue),
                                    PacketStatus::Collided => ("COLLIDED", p.accent_orange),
                                    PacketStatus::Created => ("QUEUED", p.text_disabled),
                                };
                                ui.label(RichText::new(st_text).size(10.5).strong().color(st_col));

                                let rssi_str = pkt
                                    .rssi_dbm
                                    .map(|r| format!("{:.0} dBm", r))
                                    .unwrap_or_else(|| "—".to_string());
                                ui.label(
                                    RichText::new(rssi_str)
                                        .size(11.0)
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.text_secondary),
                                );
                                ui.end_row();
                            }
                        });
                });
            } else {
                // Hardware Mode: ONLY real hardware UART events/responses
                if hardware_logs.is_empty() {
                    ui.add_space(SP_12);
                    ui.vertical_centered(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    "No hardware events captured yet. Connect a physical Wio-E5 device.",
                                )
                                .size(12.0)
                                .color(p.text_muted),
                            )
                            .wrap(),
                        );
                    });
                    ui.add_space(SP_8);
                    return;
                }

                egui::ScrollArea::horizontal().show(ui, |ui| {
                    egui::Grid::new("live_stream_hw_unified_grid")
                        .num_columns(4)
                        .striped(true)
                        .spacing([14.0, 5.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("Time").size(11.0).color(p.text_disabled));
                            ui.label(RichText::new("Dir").size(11.0).color(p.text_disabled));
                            ui.label(RichText::new("Safety").size(11.0).color(p.text_disabled));
                            ui.label(
                                RichText::new("Frame / Response")
                                    .size(11.0)
                                    .color(p.text_disabled),
                            );
                            ui.end_row();

                            for entry in hardware_logs.iter().rev().take(5) {
                                ui.label(
                                    RichText::new(entry.timestamp.format("%H:%M:%S").to_string())
                                        .size(11.0)
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.text_secondary),
                                );
                                let dir_col = match entry.direction.as_str() {
                                    "TX" => p.accent,
                                    "RX" => p.accent_green,
                                    "ERR" => p.accent_red,
                                    _ => p.text_secondary,
                                };
                                ui.label(
                                    RichText::new(&entry.direction)
                                        .size(10.5)
                                        .strong()
                                        .color(dir_col),
                                );
                                ui.label(
                                    RichText::new(
                                        entry.safety.map(|s| s.label()).unwrap_or("System"),
                                    )
                                    .size(10.5)
                                    .color(p.text_secondary),
                                );
                                let compact = entry.text.replace(['\r', '\n'], " ");
                                ui.label(
                                    RichText::new(compact)
                                        .size(11.0)
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.text_primary),
                                );
                                ui.end_row();
                            }
                        });
                });
            }
        });
    }
}
