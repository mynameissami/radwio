// AnalyzerView — filter bar + packet table + hex viewer

use crate::components::{HexViewer, SignalMeter};
use crate::theme::Theme;
use crate::widgets::{secondary_button, status_pill, Status};
use egui::{RichText, Ui};
use egui_extras::{Column, TableBuilder};
use lorascope_domain::prelude::*;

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
        let p = Theme::p();
        ui.vertical(|ui| {
            // Page header
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Packet Analyzer")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                ui.label(
                    RichText::new(format!("{} packets", packets.len()))
                        .size(12.0)
                        .color(p.text_secondary),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if secondary_button(ui, "Clear Filters").clicked() {
                        filters.search_query.clear();
                        filters.status_filter = None;
                        filters.source_filter = None;
                    }
                    // Status filter chips
                    for (label, opt) in &[
                        ("All", None),
                        ("Delivered", Some(PacketStatus::Delivered)),
                        ("Lost", Some(PacketStatus::Lost)),
                        ("In Flight", Some(PacketStatus::Transmitting)),
                    ] {
                        let sel = filters.status_filter == *opt;
                        let color = if sel { p.accent } else { p.text_secondary };
                        let resp = ui.add(
                            egui::Label::new(
                                RichText::new(*label).size(13.0).color(color).strong(),
                            )
                            .sense(egui::Sense::click()),
                        );
                        if sel {
                            let r = resp.rect;
                            ui.painter().line_segment(
                                [r.left_bottom(), r.right_bottom()],
                                egui::Stroke::new(2.0, p.accent),
                            );
                        }
                        if resp.clicked() {
                            filters.status_filter = *opt;
                        }
                    }
                    // Search input
                    ui.add(
                        egui::TextEdit::singleline(&mut filters.search_query)
                            .hint_text("Search payload, ID, seq...")
                            .desired_width(180.0),
                    );
                });
            });

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            // Filter
            let filtered: Vec<&Packet> = packets
                .iter()
                .filter(|pk| {
                    if let Some(s) = filters.status_filter {
                        if pk.status != s {
                            return false;
                        }
                    }
                    if !filters.search_query.is_empty() {
                        let q = filters.search_query.to_lowercase();
                        let m = pk.payload_preview.to_lowercase().contains(&q)
                            || pk.id.to_string().to_lowercase().contains(&q)
                            || format!("{}", pk.header.sequence_number).contains(&q);
                        if !m {
                            return false;
                        }
                    }
                    true
                })
                .collect();

            if filtered.is_empty() {
                ui.vertical_centered(|ui| {
                    ui.add_space(40.0);
                    ui.label(
                        RichText::new("No packets match the current filters.")
                            .size(13.0)
                            .color(p.text_secondary),
                    );
                });
                return;
            }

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
                    .column(Column::exact(90.0))
                    .column(Column::exact(50.0))
                    .column(Column::exact(72.0))
                    .column(Column::exact(72.0))
                    .column(Column::exact(72.0))
                    .column(Column::exact(42.0))
                    .column(Column::exact(72.0))
                    .column(Column::exact(90.0))
                    .column(Column::exact(130.0))
                    .column(Column::remainder())
                    .header(24.0, |mut h| {
                        for label in &[
                            "ID", "Seq", "Time", "Source", "Dest", "SF", "Airtime", "Status",
                            "Signal", "Payload",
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
                        for pk in filtered.iter().rev() {
                            let is_sel = *selected_packet_id == Some(pk.id);
                            body.row(24.0, |mut row| {
                                row.col(|ui| {
                                    if ui
                                        .selectable_label(
                                            is_sel,
                                            RichText::new(format!("{}", pk.id))
                                                .family(egui::FontFamily::Monospace)
                                                .size(12.0),
                                        )
                                        .clicked()
                                    {
                                        *selected_packet_id = Some(pk.id);
                                    }
                                });
                                row.col(|ui| {
                                    ui.label(
                                        RichText::new(format!("#{:03}", pk.header.sequence_number))
                                            .family(egui::FontFamily::Monospace)
                                            .size(12.0),
                                    );
                                });
                                row.col(|ui| {
                                    ui.label(
                                        RichText::new(format!("{}", pk.created_at_ms))
                                            .family(egui::FontFamily::Monospace)
                                            .size(12.0),
                                    );
                                });
                                row.col(|ui| {
                                    ui.label(format!("{}", pk.header.source_id));
                                });
                                row.col(|ui| {
                                    ui.label(format!("{}", pk.header.destination_id));
                                });
                                row.col(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "SF{}",
                                            pk.header.spreading_factor.value()
                                        ))
                                        .family(egui::FontFamily::Monospace)
                                        .size(12.0),
                                    );
                                });
                                row.col(|ui| {
                                    ui.label(
                                        RichText::new(format!("{:.1}ms", pk.header.airtime_ms))
                                            .family(egui::FontFamily::Monospace)
                                            .size(12.0),
                                    );
                                });
                                row.col(|ui| {
                                    let (text, st) = match pk.status {
                                        PacketStatus::Delivered => ("Delivered", Status::Ok),
                                        PacketStatus::Lost => ("Lost", Status::Err),
                                        PacketStatus::Transmitting => ("In Flight", Status::Accent),
                                        PacketStatus::Collided => ("Collided", Status::Warn),
                                        PacketStatus::Created => ("Created", Status::Neutral),
                                    };
                                    status_pill(ui, text, st);
                                });
                                row.col(|ui| {
                                    SignalMeter::show(ui, pk.rssi_dbm, pk.snr_db);
                                });
                                row.col(|ui| {
                                    ui.label(
                                        RichText::new(&pk.payload_preview)
                                            .size(12.0)
                                            .color(p.text_secondary),
                                    );
                                });
                            });
                        }
                    });
            });

            // Selected packet hex viewer
            if let Some(sel_id) = *selected_packet_id {
                if let Some(pk) = packets.iter().find(|pk| pk.id == sel_id) {
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("Packet {} — Payload Inspection", pk.id))
                                .size(14.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.label(
                            RichText::new(format!("{} bytes", pk.payload.len()))
                                .size(12.0)
                                .color(p.text_secondary),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if secondary_button(ui, "Close").clicked() {
                                *selected_packet_id = None;
                            }
                        });
                    });
                    HexViewer::show(ui, &pk.payload);
                }
            }
        });
    }
}
