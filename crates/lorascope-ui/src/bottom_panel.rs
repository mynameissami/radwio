use egui::{RichText, ScrollArea, Ui};
use egui_extras::{Column, TableBuilder};
use lorascope_domain::prelude::*;

use crate::components::{Badge, BadgeKind, SignalMeter};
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
            // Tab Selector bar with badges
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
                ui.selectable_value(current_tab, BottomTab::Diagnostics, "🛠️ Diagnostics");

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    Badge::show(ui, "Provenance: Simulation", BadgeKind::Info);
                });
            });

            ui.add_space(2.0);
            ui.separator();
            ui.add_space(2.0);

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
                ui.add_space(24.0);
                ui.label(RichText::new("No packet transmissions captured yet. Run the simulation to view live traffic.").color(Theme::TEXT_MUTED));
            });
            return;
        }

        TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::exact(85.0)) // ID
            .column(Column::exact(50.0)) // Seq
            .column(Column::exact(70.0)) // Time
            .column(Column::exact(80.0)) // Source
            .column(Column::exact(80.0)) // Dest
            .column(Column::exact(50.0)) // SF
            .column(Column::exact(70.0)) // Airtime
            .column(Column::exact(95.0)) // Status
            .column(Column::exact(130.0)) // RSSI / SNR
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
                    ui.label(RichText::new("Signal").strong().size(11.0));
                });
                header.col(|ui| {
                    ui.label(RichText::new("Payload Preview").strong().size(11.0));
                });
            })
            .body(|mut body| {
                for p in packets.iter().rev().take(100) {
                    let is_selected = *selected_packet_id == Some(p.id);
                    body.row(19.0, |mut row| {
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
                            ui.label(format!("#{:03}", p.header.sequence_number));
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
                            let (badge_text, kind) = match p.status {
                                PacketStatus::Delivered => ("Delivered", BadgeKind::Success),
                                PacketStatus::Lost => ("Lost", BadgeKind::Error),
                                PacketStatus::Transmitting => ("In Flight", BadgeKind::Warning),
                                PacketStatus::Collided => ("Collided", BadgeKind::Neutral),
                                PacketStatus::Created => ("Created", BadgeKind::Neutral),
                            };
                            Badge::show(ui, badge_text, kind);
                        });
                        row.col(|ui| {
                            SignalMeter::show(ui, p.rssi_dbm, p.snr_db);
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

                    let (type_name, kind) = match &record.event {
                        SimulationEvent::PacketCreated { .. } => {
                            ("PacketCreated", BadgeKind::Neutral)
                        }
                        SimulationEvent::TransmissionStarted { .. } => {
                            ("TransmissionStarted", BadgeKind::Warning)
                        }
                        SimulationEvent::TransmissionCompleted { .. } => {
                            ("TransmissionCompleted", BadgeKind::Neutral)
                        }
                        SimulationEvent::PacketReceived { .. } => {
                            ("PacketReceived", BadgeKind::Success)
                        }
                        SimulationEvent::PacketLost { .. } => ("PacketLost", BadgeKind::Error),
                        SimulationEvent::CollisionDetected { .. } => {
                            ("CollisionDetected", BadgeKind::Error)
                        }
                        SimulationEvent::NodeStatusChanged { .. } => {
                            ("NodeStatusChanged", BadgeKind::Info)
                        }
                    };

                    Badge::show(ui, type_name, kind);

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
