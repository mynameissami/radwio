use egui::{RichText, Ui};
use egui_extras::{Column, TableBuilder};
use lorascope_domain::prelude::*;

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
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Packet Analyzer")
                        .size(16.0)
                        .strong()
                        .color(Theme::TEXT_PRIMARY),
                );
                ui.label(
                    RichText::new(format!("({} packets captured)", packets.len()))
                        .size(11.0)
                        .color(Theme::TEXT_MUTED),
                );
            });
            ui.separator();
            ui.add_space(4.0);

            // Filter Bar
            ui.horizontal(|ui| {
                ui.label("Search:");
                ui.add(
                    egui::TextEdit::singleline(&mut filters.search_query)
                        .hint_text("Filter by payload text, ID, or seq...")
                        .desired_width(200.0),
                );

                ui.label("Status:");
                egui::ComboBox::from_id_salt("status_filter_cb")
                    .selected_text(match filters.status_filter {
                        Some(s) => format!("{:?}", s),
                        None => "All Statuses".to_string(),
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut filters.status_filter, None, "All Statuses");
                        ui.selectable_value(
                            &mut filters.status_filter,
                            Some(PacketStatus::Delivered),
                            "Delivered",
                        );
                        ui.selectable_value(
                            &mut filters.status_filter,
                            Some(PacketStatus::Lost),
                            "Lost",
                        );
                        ui.selectable_value(
                            &mut filters.status_filter,
                            Some(PacketStatus::Transmitting),
                            "Transmitting",
                        );
                        ui.selectable_value(
                            &mut filters.status_filter,
                            Some(PacketStatus::Collided),
                            "Collided",
                        );
                    });

                if ui.button("Clear Filters").clicked() {
                    filters.search_query.clear();
                    filters.status_filter = None;
                    filters.source_filter = None;
                }
            });

            ui.add_space(6.0);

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
                    ui.add_space(30.0);
                    ui.label(
                        RichText::new("No packets match current filter criteria.")
                            .color(Theme::TEXT_MUTED),
                    );
                });
                return;
            }

            TableBuilder::new(ui)
                .striped(true)
                .resizable(true)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(Column::exact(85.0))
                .column(Column::exact(50.0))
                .column(Column::exact(75.0))
                .column(Column::exact(80.0))
                .column(Column::exact(80.0))
                .column(Column::exact(50.0))
                .column(Column::exact(75.0))
                .column(Column::exact(95.0))
                .column(Column::exact(80.0))
                .column(Column::remainder())
                .header(20.0, |mut header| {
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
                        ui.label(RichText::new("RSSI/SNR").strong().size(11.0));
                    });
                    header.col(|ui| {
                        ui.label(RichText::new("Payload").strong().size(11.0));
                    });
                })
                .body(|mut body| {
                    for p in filtered_packets.iter().rev() {
                        let is_sel = *selected_packet_id == Some(p.id);
                        body.row(19.0, |mut row| {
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
                                let (badge, color) = match p.status {
                                    PacketStatus::Delivered => ("Delivered", Theme::ACCENT_GREEN),
                                    PacketStatus::Lost => ("Lost", Theme::ACCENT_RED),
                                    PacketStatus::Transmitting => {
                                        ("In Flight", Theme::ACCENT_AMBER)
                                    }
                                    PacketStatus::Collided => ("Collided", Theme::ACCENT_PURPLE),
                                    PacketStatus::Created => ("Created", Theme::TEXT_SECONDARY),
                                };
                                ui.label(RichText::new(badge).size(11.0).color(color).strong());
                            });
                            row.col(|ui| {
                                if let (Some(rssi), Some(snr)) = (p.rssi_dbm, p.snr_db) {
                                    ui.label(format!("{:.0} / {:.1}", rssi, snr));
                                } else {
                                    ui.label("-");
                                }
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
    }
}
