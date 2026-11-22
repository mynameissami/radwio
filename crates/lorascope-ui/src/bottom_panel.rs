use egui::{RichText, ScrollArea, Ui};
use egui_extras::{Column, TableBuilder};
use lorascope_domain::prelude::*;

use crate::theme::Theme;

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
        selected_packet_id: &mut Option<PacketId>,
    ) {
        ui.vertical(|ui| {
            // Tab Selector bar
            ui.horizontal(|ui| {
                ui.selectable_value(
                    current_tab,
                    BottomTab::PacketLog,
                    format!("📦 Packet Stream ({})", packets.len()),
                );
                ui.selectable_value(
                    current_tab,
                    BottomTab::EventLog,
                    format!("📋 Discrete Events ({})", events.len()),
                );
                ui.selectable_value(current_tab, BottomTab::Diagnostics, "🛠️ System Diagnostics");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new("Provenance: Simulation")
                            .size(10.0)
                            .color(Theme::ACCENT_CYAN),
                    );
                });
            });

            ui.separator();

            match current_tab {
                BottomTab::PacketLog => Self::show_packet_table(ui, packets, selected_packet_id),
                BottomTab::EventLog => Self::show_event_table(ui, events),
                BottomTab::Diagnostics => Self::show_diagnostics(ui),
            }
        });
    }

    fn show_packet_table(
        ui: &mut Ui,
        packets: &[Packet],
        selected_packet_id: &mut Option<PacketId>,
    ) {
        if packets.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                ui.label(RichText::new("No packet transmissions recorded yet. Start simulation to generate traffic.").color(Theme::TEXT_MUTED));
            });
            return;
        }

        TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::exact(80.0)) // ID
            .column(Column::exact(50.0)) // Seq
            .column(Column::exact(70.0)) // Time
            .column(Column::exact(80.0)) // Source
            .column(Column::exact(80.0)) // Dest
            .column(Column::exact(50.0)) // SF
            .column(Column::exact(70.0)) // Airtime
            .column(Column::exact(90.0)) // Status
            .column(Column::exact(75.0)) // RSSI
            .column(Column::remainder()) // Payload
            .header(20.0, |mut header| {
                header.col(|ui| {
                    ui.label(RichText::new("Packet ID").strong().size(11.0));
                });
                header.col(|ui| {
                    ui.label(RichText::new("Seq").strong().size(11.0));
                });
                header.col(|ui| {
                    ui.label(RichText::new("Time").strong().size(11.0));
                });
                header.col(|ui| {
                    ui.label(RichText::new("Source").strong().size(11.0));
                });
                header.col(|ui| {
                    ui.label(RichText::new("Dest").strong().size(11.0));
                });
                header.col(|ui| {
                    ui.label(RichText::new("SF").strong().size(11.0));
                });
                header.col(|ui| {
                    ui.label(RichText::new("Airtime").strong().size(11.0));
                });
                header.col(|ui| {
                    ui.label(RichText::new("Status").strong().size(11.0));
                });
                header.col(|ui| {
                    ui.label(RichText::new("RSSI").strong().size(11.0));
                });
                header.col(|ui| {
                    ui.label(RichText::new("Payload Preview").strong().size(11.0));
                });
            })
            .body(|mut body| {
                // Show latest packets first
                for p in packets.iter().rev().take(100) {
                    let is_selected = *selected_packet_id == Some(p.id);
                    body.row(18.0, |mut row| {
                        row.col(|ui| {
                            let text = format!("{}", p.id);
                            if ui
                                .selectable_label(
                                    is_selected,
                                    RichText::new(text)
                                        .family(egui::FontFamily::Monospace)
                                        .size(11.0),
                                )
                                .clicked()
                            {
                                *selected_packet_id = Some(p.id);
                            }
                        });
                        row.col(|ui| {
                            ui.label(format!("#{}", p.header.sequence_number));
                        });
                        row.col(|ui| {
                            ui.label(format!("{}ms", p.created_at_ms));
                        });
                        row.col(|ui| {
                            ui.label(format!("{}", p.header.source_id));
                        });
                        row.col(|ui| {
                            ui.label(format!("{}", p.header.destination_id));
                        });
                        row.col(|ui| {
                            ui.label(format!("SF{}", p.header.spreading_factor.value()));
                        });
                        row.col(|ui| {
                            ui.label(format!("{:.1}ms", p.header.airtime_ms));
                        });
                        row.col(|ui| {
                            let (badge_text, badge_color) = match p.status {
                                PacketStatus::Delivered => ("Delivered", Theme::ACCENT_GREEN),
                                PacketStatus::Lost => ("Lost", Theme::ACCENT_RED),
                                PacketStatus::Transmitting => ("In Flight", Theme::ACCENT_AMBER),
                                PacketStatus::Collided => ("Collided", Theme::ACCENT_PURPLE),
                                PacketStatus::Created => ("Created", Theme::TEXT_SECONDARY),
                            };
                            ui.label(
                                RichText::new(badge_text)
                                    .size(11.0)
                                    .color(badge_color)
                                    .strong(),
                            );
                        });
                        row.col(|ui| {
                            if let Some(rssi) = p.rssi_dbm {
                                ui.label(format!("{:.0}dBm", rssi));
                            } else {
                                ui.label("-");
                            }
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(&p.payload_preview)
                                    .size(11.0)
                                    .color(Theme::TEXT_SECONDARY),
                            );
                        });
                    });
                }
            });
    }

    fn show_event_table(ui: &mut Ui, events: &[SimulationEventRecord]) {
        if events.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                ui.label(RichText::new("No discrete events in history.").color(Theme::TEXT_MUTED));
            });
            return;
        }

        ScrollArea::vertical().show(ui, |ui| {
            for record in events.iter().rev().take(150) {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("[#{:04}]", record.seq_id))
                            .family(egui::FontFamily::Monospace)
                            .size(10.0)
                            .color(Theme::TEXT_MUTED),
                    );
                    ui.label(
                        RichText::new(format!("@{:06}ms", record.event.timestamp_ms()))
                            .family(egui::FontFamily::Monospace)
                            .size(11.0)
                            .color(Theme::ACCENT_CYAN),
                    );

                    let (type_name, color) = match &record.event {
                        SimulationEvent::PacketCreated { .. } => {
                            ("PacketCreated", Theme::TEXT_PRIMARY)
                        }
                        SimulationEvent::TransmissionStarted { .. } => {
                            ("TransmissionStarted", Theme::ACCENT_AMBER)
                        }
                        SimulationEvent::TransmissionCompleted { .. } => {
                            ("TransmissionCompleted", Theme::TEXT_SECONDARY)
                        }
                        SimulationEvent::PacketReceived { .. } => {
                            ("PacketReceived", Theme::ACCENT_GREEN)
                        }
                        SimulationEvent::PacketLost { .. } => ("PacketLost", Theme::ACCENT_RED),
                        SimulationEvent::CollisionDetected { .. } => {
                            ("CollisionDetected", Theme::ACCENT_PURPLE)
                        }
                        SimulationEvent::NodeStatusChanged { .. } => {
                            ("NodeStatusChanged", Theme::ACCENT_BLUE)
                        }
                    };

                    ui.label(RichText::new(type_name).strong().size(11.0).color(color));

                    match &record.event {
                        SimulationEvent::PacketCreated { node_id, seq, .. } => {
                            ui.label(format!("by {} (seq #{})", node_id, seq));
                        }
                        SimulationEvent::TransmissionStarted {
                            source_id,
                            destination_id,
                            airtime_ms,
                            ..
                        } => {
                            ui.label(format!(
                                "from {} -> {} (TOA: {:.1} ms)",
                                source_id, destination_id, airtime_ms
                            ));
                        }
                        SimulationEvent::PacketReceived {
                            source_id,
                            destination_id,
                            rssi_dbm,
                            snr_db,
                            ..
                        } => {
                            ui.label(format!(
                                "by {} from {} [RSSI: {:.1} dBm, SNR: {:.1} dB]",
                                destination_id, source_id, rssi_dbm, snr_db
                            ));
                        }
                        SimulationEvent::PacketLost {
                            source_id,
                            destination_id,
                            reason,
                            ..
                        } => {
                            ui.label(format!("{} -> {}: {}", source_id, destination_id, reason));
                        }
                        _ => {}
                    }
                });
            }
        });
    }

    fn show_diagnostics(ui: &mut Ui) {
        ui.label(RichText::new("System Health & Subsystem Status").strong());
        ui.add_space(6.0);
        egui::Grid::new("diag_grid")
            .num_columns(2)
            .spacing([15.0, 6.0])
            .show(ui, |ui| {
                ui.label("Domain Model Version:");
                ui.label(RichText::new("v1.0 (Refined Star)").strong());
                ui.end_row();

                ui.label("Simulation Engine:");
                ui.label(
                    RichText::new("Discrete-Event Scheduler (BinaryHeap)")
                        .color(Theme::ACCENT_GREEN)
                        .strong(),
                );
                ui.end_row();

                ui.label("SQLite Local Storage:");
                ui.label(
                    RichText::new("Embedded WAL Mode • Versioned Migrations")
                        .color(Theme::ACCENT_GREEN)
                        .strong(),
                );
                ui.end_row();

                ui.label("Desktop UI Shell:");
                ui.label(
                    RichText::new("egui / eframe • Responsive Frame Loop")
                        .color(Theme::ACCENT_CYAN)
                        .strong(),
                );
                ui.end_row();
            });
    }
}
