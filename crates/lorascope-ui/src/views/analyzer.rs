use egui::{RichText, Ui};
use egui_extras::{Column, TableBuilder};
use lorascope_domain::prelude::*;

use crate::components::{Badge, BadgeKind, HexViewer, SignalMeter};
use crate::theme::Theme;

#[derive(Default)]
pub struct AnalyzerFilters {
    pub search_query: String,
    pub source_filter: Option<NodeId>,
    pub status_filter: Option<PacketStatus>,
}

pub struct AnalyzerView;

impl AnalyzerView {
    pub fn show(
        ui: &mut Ui,
        packets: &[Packet],
        filters: &mut AnalyzerFilters,
        selected_packet_id: &mut Option<PacketId>,
    ) {
        ui.vertical(|ui| {
            ui.add_space(4.0);

            // Header & Filter Bar
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Packet Stream & Protocol Analyzer")
                        .size(16.0)
                        .strong()
                        .color(Theme::TEXT_PRIMARY),
                );
                ui.label(
                    RichText::new(format!("({} packets total)", packets.len()))
                        .size(11.0)
                        .color(Theme::TEXT_MUTED),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Clear Filters").clicked() {
                        filters.search_query.clear();
                        filters.status_filter = None;
                        filters.source_filter = None;
                    }

                    // Filter Pills
                    for (label, status_opt) in &[
                        ("All", None),
                        ("Delivered", Some(PacketStatus::Delivered)),
                        ("Lost", Some(PacketStatus::Lost)),
                        ("In Flight", Some(PacketStatus::Transmitting)),
                    ] {
                        let is_sel = filters.status_filter == *status_opt;
                        let btn =
                            egui::Button::new(RichText::new(*label).size(11.0).color(if is_sel {
                                Theme::ACCENT_CYAN
                            } else {
                                Theme::TEXT_SECONDARY
                            }));
                        if ui.add(btn).clicked() {
                            filters.status_filter = *status_opt;
                        }
                    }

                    // Search field
                    ui.add(
                        egui::TextEdit::singleline(&mut filters.search_query)
                            .hint_text("🔍 Search payload, ID, seq...")
                            .desired_width(180.0),
                    );
                });
            });

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            // Filter packets
            let filtered_packets: Vec<&Packet> = packets
                .iter()
                .filter(|p| {
                    if let Some(status) = filters.status_filter {
                        if p.status != status {
                            return false;
                        }
                    }
                    if !filters.search_query.is_empty() {
                        let q = filters.search_query.to_lowercase();
                        let matches_payload = p.payload_preview.to_lowercase().contains(&q);
                        let matches_id = p.id.to_string().to_lowercase().contains(&q);
                        let matches_seq = format!("{}", p.header.sequence_number).contains(&q);
                        if !matches_payload && !matches_id && !matches_seq {
                            return false;
                        }
                    }
                    true
                })
                .collect();

            if filtered_packets.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.label(
                        RichText::new("No packet records match the filter criteria.")
                            .size(12.0)
                            .color(Theme::TEXT_MUTED),
                    );
                });
                return;
            }

            // Split view: Packet Table (Top) and Selected Packet Inspector (Bottom)
            let table_height = if selected_packet_id.is_some() {
                280.0
            } else {
                ui.available_height() - 10.0
            };

            ui.allocate_ui(egui::Vec2::new(ui.available_width(), table_height), |ui| {
                TableBuilder::new(ui)
                    .striped(true)
                    .resizable(true)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::exact(85.0)) // ID
                    .column(Column::exact(50.0)) // Seq
                    .column(Column::exact(75.0)) // Time
                    .column(Column::exact(80.0)) // Source
                    .column(Column::exact(80.0)) // Dest
                    .column(Column::exact(50.0)) // SF
                    .column(Column::exact(75.0)) // Airtime
                    .column(Column::exact(95.0)) // Status
                    .column(Column::exact(130.0)) // RSSI / SNR
                    .column(Column::remainder()) // Payload Preview
                    .header(22.0, |mut header| {
                        header.col(|ui| {
                            ui.label(RichText::new("Packet ID").strong().size(11.0));
                        });
                        header.col(|ui| {
                            ui.label(RichText::new("Seq").strong().size(11.0));
                        });
                        header.col(|ui| {
                            ui.label(RichText::new("Created").strong().size(11.0));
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
                            ui.label(RichText::new("Signal (RSSI/SNR)").strong().size(11.0));
                        });
                        header.col(|ui| {
                            ui.label(RichText::new("Payload Data").strong().size(11.0));
                        });
                    })
                    .body(|mut body| {
                        for p in filtered_packets.iter().rev() {
                            let is_sel = *selected_packet_id == Some(p.id);
                            body.row(20.0, |mut row| {
                                row.col(|ui| {
                                    if ui
                                        .selectable_label(
                                            is_sel,
                                            RichText::new(format!("{}", p.id))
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
                                    ui.label(format!("{} ms", p.created_at_ms));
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
                                    ui.label(format!("{:.1} ms", p.header.airtime_ms));
                                });
                                row.col(|ui| {
                                    let (badge_text, kind) = match p.status {
                                        PacketStatus::Delivered => {
                                            ("Delivered", BadgeKind::Success)
                                        }
                                        PacketStatus::Lost => ("Lost", BadgeKind::Error),
                                        PacketStatus::Transmitting => {
                                            ("In Flight", BadgeKind::Warning)
                                        }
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
                                            .color(Theme::TEXT_PRIMARY),
                                    );
                                });
                            });
                        }
                    });
            });

            // If a packet is selected, display its full Hex Viewer below the table
            if let Some(sel_id) = *selected_packet_id {
                if let Some(packet) = packets.iter().find(|p| p.id == sel_id) {
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(4.0);

                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("📦 Packet {} Payload Inspection", packet.id))
                                .strong()
                                .color(Theme::ACCENT_CYAN),
                        );
                        ui.label(
                            RichText::new(format!("({} bytes total)", packet.payload.len()))
                                .size(10.5)
                                .color(Theme::TEXT_MUTED),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Close Inspector").clicked() {
                                *selected_packet_id = None;
                            }
                        });
                    });

                    HexViewer::show(ui, &packet.payload);
                }
            }
        });
    }
}
