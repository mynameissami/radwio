// BottomPanel — underlined text tabs, striped packet table, event log.

use crate::theme::Theme;
use crate::widgets::{status_pill, Status};
use egui::{Color32, Frame, RichText, ScrollArea, Stroke, Ui};
use egui_extras::{Column, TableBuilder};
use radwio_domain::prelude::*;

use crate::components::SignalMeter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BottomTab {
    #[default]
    PacketLog,
    EventLog,
    Diagnostics,
}

pub struct BottomPanel;

impl BottomPanel {
    pub fn show(
        ui: &mut Ui,
        current_tab: &mut BottomTab,
        packets: &[Packet],
        events: &[SimulationEventRecord],
        is_simulation_mode: bool,
        selected_packet_id: &mut Option<PacketId>,
    ) {
        let p = Theme::p();
        ui.vertical(|ui| {
            // Tab bar — underlined text tabs with count badge
            ui.horizontal(|ui| {
                Self::tab_btn(
                    ui,
                    current_tab,
                    BottomTab::PacketLog,
                    &format!("Packet Stream  {}", packets.len()),
                );
                Self::tab_btn(
                    ui,
                    current_tab,
                    BottomTab::EventLog,
                    &format!("Events  {}", events.len()),
                );
                Self::tab_btn(ui, current_tab, BottomTab::Diagnostics, "Diagnostics");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    status_pill(
                        ui,
                        if is_simulation_mode {
                            "Simulation"
                        } else {
                            "Hardware"
                        },
                        Status::Neutral,
                    );
                });
            });

            // Thin accent underline on selected tab drawn via separator color
            ui.separator();

            match current_tab {
                BottomTab::PacketLog => {
                    Self::packet_table(ui, p, packets, is_simulation_mode, selected_packet_id)
                }
                BottomTab::EventLog => Self::event_log(ui, p, events),
                BottomTab::Diagnostics => Self::diagnostics(ui, p),
            }
        });
    }

    fn tab_btn(ui: &mut Ui, current: &mut BottomTab, tab: BottomTab, label: &str) {
        let p = Theme::p();
        let selected = *current == tab;
        let color = if selected {
            p.text_primary
        } else {
            p.text_secondary
        };
        let resp = ui.add(
            egui::Label::new(RichText::new(label).size(13.0).color(color).strong())
                .sense(egui::Sense::click()),
        );
        if selected {
            // Monochrome theme underline
            let r = resp.rect;
            ui.painter().line_segment(
                [r.left_bottom(), r.right_bottom()],
                Stroke::new(2.0, p.text_primary),
            );
        }
        if resp.clicked() {
            *current = tab;
        }
        ui.add_space(8.0);
    }

    fn packet_table(
        ui: &mut Ui,
        p: crate::theme::Palette,
        packets: &[Packet],
        is_simulation_mode: bool,
        selected_packet_id: &mut Option<PacketId>,
    ) {
        if packets.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                let message = if is_simulation_mode {
                    "No packets yet. Run the simulation to see live traffic."
                } else {
                    "No hardware RX packets yet. Connect a device and capture traffic."
                };
                ui.label(RichText::new(message).size(13.0).color(p.text_secondary));
            });
            return;
        }

        TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::exact(90.0)) // ID
            .column(Column::exact(50.0)) // Seq
            .column(Column::exact(72.0)) // Time
            .column(Column::exact(72.0)) // Source
            .column(Column::exact(72.0)) // Dest
            .column(Column::exact(42.0)) // SF
            .column(Column::exact(72.0)) // Airtime
            .column(Column::exact(90.0)) // Status
            .column(Column::exact(130.0)) // Signal
            .column(Column::remainder()) // Payload
            .header(24.0, |mut h| {
                for label in &[
                    "ID",
                    "Seq",
                    "Time (ms)",
                    "Source",
                    "Dest",
                    "SF",
                    "Airtime",
                    "Status",
                    "Signal",
                    "Payload",
                ] {
                    h.col(|ui| {
                        ui.label(
                            RichText::new(*label)
                                .size(12.0)
                                .strong()
                                .color(p.text_secondary),
                        );
                    });
                }
            })
            .body(|mut body| {
                for pkt in packets.iter().rev().take(200) {
                    let is_sel = *selected_packet_id == Some(pkt.id);
                    body.row(24.0, |mut row| {
                        row.col(|ui| {
                            if ui
                                .selectable_label(
                                    is_sel,
                                    RichText::new(format!("{}", pkt.id))
                                        .family(egui::FontFamily::Monospace)
                                        .size(12.0),
                                )
                                .clicked()
                            {
                                *selected_packet_id = Some(pkt.id);
                            }
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(format!("#{:03}", pkt.header.sequence_number))
                                    .family(egui::FontFamily::Monospace)
                                    .size(12.0),
                            );
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(format!("{}", pkt.created_at_ms))
                                    .family(egui::FontFamily::Monospace)
                                    .size(12.0),
                            );
                        });
                        row.col(|ui| {
                            ui.label(RichText::new(format!("{}", pkt.header.source_id)).size(12.0));
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(format!("{}", pkt.header.destination_id)).size(12.0),
                            );
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(format!("SF{}", pkt.header.spreading_factor.value()))
                                    .family(egui::FontFamily::Monospace)
                                    .size(12.0),
                            );
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(format!("{:.1}ms", pkt.header.airtime_ms))
                                    .family(egui::FontFamily::Monospace)
                                    .size(12.0),
                            );
                        });
                        row.col(|ui| {
                            let (text, st) = match pkt.status {
                                PacketStatus::Delivered => ("Delivered", Status::Ok),
                                PacketStatus::Lost => ("Lost", Status::Err),
                                PacketStatus::Transmitting => ("In Flight", Status::Accent),
                                PacketStatus::Collided => ("Collided", Status::Warn),
                                PacketStatus::Created => ("Created", Status::Neutral),
                            };
                            status_pill(ui, text, st);
                        });
                        row.col(|ui| {
                            SignalMeter::show(ui, pkt.rssi_dbm, pkt.snr_db);
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(&pkt.payload_preview)
                                    .size(12.0)
                                    .color(p.text_secondary),
                            );
                        });
                    });
                }
            });
    }

    fn event_log(ui: &mut Ui, p: crate::theme::Palette, events: &[SimulationEventRecord]) {
        if events.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(16.0);
                ui.label(RichText::new("No discrete events yet.").color(p.text_secondary));
            });
            return;
        }

        ScrollArea::vertical().show(ui, |ui| {
            for record in events.iter().rev().take(150) {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("#{:04}", record.seq_id))
                            .family(egui::FontFamily::Monospace)
                            .size(12.0)
                            .color(p.text_disabled),
                    );
                    ui.label(
                        RichText::new(format!("@{:06}ms", record.event.timestamp_ms()))
                            .family(egui::FontFamily::Monospace)
                            .size(12.0)
                            .color(p.accent),
                    );

                    let (kind_name, kind_st) = match &record.event {
                        SimulationEvent::PacketCreated { .. } => ("PacketCreated", Status::Neutral),
                        SimulationEvent::TransmissionStarted { .. } => {
                            ("TransmissionStarted", Status::Accent)
                        }
                        SimulationEvent::TransmissionCompleted { .. } => {
                            ("TransmissionCompleted", Status::Neutral)
                        }
                        SimulationEvent::PacketReceived { .. } => ("PacketReceived", Status::Ok),
                        SimulationEvent::PacketLost { .. } => ("PacketLost", Status::Err),
                        SimulationEvent::CollisionDetected { .. } => ("Collision", Status::Err),
                        SimulationEvent::AckScheduled { .. } => ("AckScheduled", Status::Accent),
                        SimulationEvent::AckReceived { .. } => ("AckReceived", Status::Ok),
                        SimulationEvent::TimeoutTriggered { .. } => ("Timeout", Status::Warn),
                        SimulationEvent::RetransmissionScheduled { .. } => {
                            ("RetryScheduled", Status::Warn)
                        }
                        SimulationEvent::DuplicateDetected { .. } => ("Duplicate", Status::Neutral),
                        SimulationEvent::PacketForwarded { .. } => ("Forwarded", Status::Accent),
                        SimulationEvent::NodeStatusChanged { .. } => {
                            ("NodeStatusChanged", Status::Warn)
                        }
                    };
                    // Outlined chip for event kind
                    let chip_color = match kind_st {
                        Status::Ok => p.ok,
                        Status::Err => p.err,
                        Status::Accent => p.accent,
                        Status::Warn => p.warn,
                        Status::Neutral => p.text_disabled,
                    };
                    Frame::new()
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::new(1.0, chip_color))
                        .corner_radius(4)
                        .inner_margin(egui::Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.label(RichText::new(kind_name).size(11.0).color(chip_color));
                        });

                    // Event detail text
                    let detail = match &record.event {
                        SimulationEvent::PacketCreated { node_id, seq, .. } => {
                            format!("by {} (seq #{})", node_id, seq)
                        }
                        SimulationEvent::TransmissionStarted {
                            source_id,
                            destination_id,
                            airtime_ms,
                            ..
                        } => format!(
                            "{} -> {} TOA {:.1}ms",
                            source_id, destination_id, airtime_ms
                        ),
                        SimulationEvent::PacketReceived {
                            source_id,
                            destination_id,
                            rssi_dbm,
                            snr_db,
                            ..
                        } => format!(
                            "{} -> {} RSSI {:.0}dBm SNR {:.1}dB",
                            source_id, destination_id, rssi_dbm, snr_db
                        ),
                        SimulationEvent::PacketLost {
                            source_id,
                            destination_id,
                            reason,
                            ..
                        } => format!("{} -> {}: {}", source_id, destination_id, reason),
                        _ => String::new(),
                    };
                    if !detail.is_empty() {
                        ui.label(RichText::new(detail).size(12.0).color(p.text_secondary));
                    }
                });
            }
        });
    }

    fn diagnostics(ui: &mut Ui, p: crate::theme::Palette) {
        ui.add_space(8.0);
        egui::Grid::new("diag_grid")
            .num_columns(2)
            .spacing([16.0, 8.0])
            .show(ui, |ui| {
                crate::widgets::kv_row(ui, "Domain Model", "v1.0 Refined Star");
                crate::widgets::kv_row(ui, "Sim Engine", "Discrete-Event BinaryHeap");
                crate::widgets::kv_row(ui, "SQLite Storage", "WAL Mode · Versioned Migrations");
                crate::widgets::kv_row(ui, "UI Shell", "egui 0.36 / eframe");
            });
        let _ = p;
    }
}
