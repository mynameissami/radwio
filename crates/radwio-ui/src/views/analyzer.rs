// AnalyzerView — filter bar + analytics strip + packet/event tables + hex viewer

use crate::components::{HexViewer, SignalMeter};
use crate::theme::Theme;
use crate::widgets::{card, primary_button, secondary_button, section_header, status_pill, Status};
use egui::{CursorIcon, RichText, Ui};
use egui_extras::{Column, TableBuilder};
use radwio_analytics::{CommunicationStats, NetworkAnalytics, PingSample, RttStats};
use radwio_domain::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WioRadioRole {
    TxOnly,
    RxOnly,
    #[default]
    TxAndRx,
}

impl WioRadioRole {
    pub fn all() -> &'static [WioRadioRole] {
        &[
            WioRadioRole::TxOnly,
            WioRadioRole::RxOnly,
            WioRadioRole::TxAndRx,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::TxOnly => "TX (Sending)",
            Self::RxOnly => "RX (Receiving)",
            Self::TxAndRx => "Both (TX + RX)",
        }
    }

    pub fn can_tx(&self) -> bool {
        matches!(self, Self::TxOnly | Self::TxAndRx)
    }

    pub fn can_rx(&self) -> bool {
        matches!(self, Self::RxOnly | Self::TxAndRx)
    }
}

#[derive(Debug, Clone)]
pub struct TxHistoryEntry {
    pub seq: u32,
    pub payload_preview: String,
    pub status: String,
    pub timestamp_label: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CommTestState {
    pub is_hex: bool,
    pub payload_input: String,
    pub packet_count: u32,
    pub interval_ms: u64,
    pub next_seq: u32,
    pub burst_remaining: u32,
    pub tx_history: Vec<TxHistoryEntry>,
    pub ping_count: u32,
    pub ping_timeout_ms: u64,
    pub ping_samples: Vec<PingSample>,
    pub ping_in_flight: bool,
    pub expected_packets_override: Option<u64>,
    pub continuous_rx_enabled: bool,
    pub node1_role: WioRadioRole,
    pub node2_role: WioRadioRole,
    // Action signals consumed by RadwioApp
    pub trigger_send_once: bool,
    pub trigger_start_burst: bool,
    pub trigger_stop_burst: bool,
    pub trigger_run_ping: bool,
    pub trigger_clear_history: bool,
    pub apply_node1_role: bool,
    pub apply_node2_role: bool,
}

impl Default for CommTestState {
    fn default() -> Self {
        Self {
            is_hex: false,
            payload_input: "CMD:PING".to_string(),
            packet_count: 5,
            interval_ms: 1000,
            next_seq: 1,
            burst_remaining: 0,
            tx_history: Vec::new(),
            ping_count: 5,
            ping_timeout_ms: 2000,
            ping_samples: Vec::new(),
            ping_in_flight: false,
            expected_packets_override: None,
            continuous_rx_enabled: true,
            node1_role: WioRadioRole::TxAndRx,
            node2_role: WioRadioRole::TxAndRx,
            trigger_send_once: false,
            trigger_start_burst: false,
            trigger_stop_burst: false,
            trigger_run_ping: false,
            trigger_clear_history: false,
            apply_node1_role: false,
            apply_node2_role: false,
        }
    }
}

impl CommTestState {
    /// Decode user input (Text or Hex) into raw payload bytes.
    pub fn decoded_payload(&self) -> Result<Vec<u8>, String> {
        if !self.is_hex {
            return Ok(self.payload_input.as_bytes().to_vec());
        }
        let cleaned: String = self
            .payload_input
            .chars()
            .filter(|c| !c.is_whitespace() && *c != ':' && *c != '-')
            .collect();
        if cleaned.is_empty() {
            return Ok(Vec::new());
        }
        if !cleaned.len().is_multiple_of(2) {
            return Err("Hex payload must have an even number of nibbles".to_string());
        }
        let mut out = Vec::with_capacity(cleaned.len() / 2);
        for i in (0..cleaned.len()).step_by(2) {
            let byte = u8::from_str_radix(&cleaned[i..i + 2], 16)
                .map_err(|_| format!("Invalid hex byte '{}'", &cleaned[i..i + 2]))?;
            out.push(byte);
        }
        Ok(out)
    }
}

#[derive(Default)]
pub struct AnalyzerFilters {
    pub search_query: String,
    pub source_filter: Option<NodeId>,
    pub status_filter: Option<PacketStatus>,
    pub show_events_timeline: bool,
    pub show_comm_test: bool,
}

pub struct AnalyzerView;

impl AnalyzerView {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        packets: &[Packet],
        events: &[SimulationEventRecord],
        topology: &NetworkTopology,
        virtual_time_ms: u64,
        data_source: DataSource,
        filters: &mut AnalyzerFilters,
        selected_packet_id: &mut Option<PacketId>,
        comm_test: &mut CommTestState,
    ) {
        let p = Theme::p();
        let analytics =
            NetworkAnalytics::compute(topology, packets, events, virtual_time_ms, data_source);

        ui.vertical(|ui| {
            // Page header Row 1: Title, counts, Packets / Event Timeline switch, Clear Filters
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Packet Analyzer")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(format!(
                        "{} packets · {} events",
                        packets.len(),
                        events.len()
                    ))
                    .size(12.0)
                    .color(p.text_secondary),
                );
                ui.add_space(10.0);

                let mut current_tab = if filters.show_comm_test {
                    2u8
                } else if filters.show_events_timeline {
                    1u8
                } else {
                    0u8
                };
                crate::widgets::tabs(
                    ui,
                    &mut current_tab,
                    &[
                        (0u8, "Packets"),
                        (1u8, "Event Timeline"),
                        (2u8, "Comm Test & Ping"),
                    ],
                );
                filters.show_events_timeline = current_tab == 1;
                filters.show_comm_test = current_tab == 2;

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let has_filter = !filters.search_query.is_empty()
                        || filters.status_filter.is_some()
                        || filters.source_filter.is_some();
                    ui.add_enabled_ui(has_filter, |ui| {
                        if secondary_button(ui, "Clear Filters").clicked() {
                            filters.search_query.clear();
                            filters.status_filter = None;
                            filters.source_filter = None;
                        }
                    });
                });
            });

            // Page header Row 2: non-overlapping wrapped filter bar
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut filters.search_query)
                        .hint_text("Search payload, ID, seq…")
                        .desired_width(240.0),
                );

                let mut sorted_nodes: Vec<&Node> = topology.nodes.values().collect();
                sorted_nodes.sort_by_key(|n| n.id.0);
                let src_label = filters
                    .source_filter
                    .map(|id| format!("Src: {}", id))
                    .unwrap_or_else(|| "All Nodes".to_string());
                egui::ComboBox::from_id_salt("analyzer_source_filter")
                    .selected_text(RichText::new(src_label).size(12.0))
                    .width(115.0)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut filters.source_filter, None, "All Nodes");
                        for n in sorted_nodes {
                            ui.selectable_value(
                                &mut filters.source_filter,
                                Some(n.id),
                                format!("{} ({})", n.id, n.name),
                            );
                        }
                    });

                if !filters.show_events_timeline {
                    let cnt_all = packets.len();
                    let cnt_deliv = packets
                        .iter()
                        .filter(|pk| pk.status == PacketStatus::Delivered)
                        .count();
                    let cnt_lost = packets
                        .iter()
                        .filter(|pk| pk.status == PacketStatus::Lost)
                        .count();
                    let cnt_col = packets
                        .iter()
                        .filter(|pk| pk.status == PacketStatus::Collided)
                        .count();
                    let cnt_tx = packets
                        .iter()
                        .filter(|pk| pk.status == PacketStatus::Transmitting)
                        .count();
                    ui.add_space(6.0);
                    crate::widgets::segmented(
                        ui,
                        &mut filters.status_filter,
                        &[
                            (None, format!("All {cnt_all}")),
                            (
                                Some(PacketStatus::Delivered),
                                format!("Delivered {cnt_deliv}"),
                            ),
                            (Some(PacketStatus::Lost), format!("Lost {cnt_lost}")),
                            (Some(PacketStatus::Collided), format!("Collided {cnt_col}")),
                            (
                                Some(PacketStatus::Transmitting),
                                format!("In Flight {cnt_tx}"),
                            ),
                        ],
                    );
                }
            });

            // Analytics Breakdown Strip (non-empty only)
            if !packets.is_empty() || !events.is_empty() {
                ui.add_space(6.0);
                egui::Frame::new()
                    .fill(p.bg_card)
                    .stroke(egui::Stroke::new(1.0, p.border))
                    .corner_radius(6.0)
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            let prov = match analytics.source {
                                DataSource::Simulation => "Simulation",
                                DataSource::Hardware => "Hardware",
                                DataSource::ImportedMeasurement => "Imported",
                                DataSource::Inferred => "Inferred",
                            };
                            // Plain subtle source label (not styled like a button)
                            ui.label(
                                RichText::new(prov)
                                    .size(11.5)
                                    .strong()
                                    .color(p.text_secondary),
                            );
                            ui.label(RichText::new("│").size(11.5).color(p.border));
                            let pdr_pct = analytics.packet_stats.delivery_ratio * 100.0;
                            let pdr_col = if packets.is_empty() {
                                p.text_secondary
                            } else if pdr_pct >= 90.0 {
                                p.ok
                            } else if pdr_pct >= 75.0 {
                                p.warn
                            } else {
                                p.danger
                            };
                            Self::metric_chip(ui, "PDR", &format!("{:.1}%", pdr_pct), pdr_col);
                            Self::metric_chip(
                                ui,
                                "Collisions",
                                &format!("{}", analytics.loss_breakdown.collision),
                                if analytics.loss_breakdown.collision > 0 {
                                    p.warn
                                } else {
                                    p.text_secondary
                                },
                            );
                            Self::metric_chip(
                                ui,
                                "SNR/Sens Drop",
                                &format!("{}", analytics.loss_breakdown.sensitivity_or_snr),
                                if analytics.loss_breakdown.sensitivity_or_snr > 0 {
                                    p.danger
                                } else {
                                    p.text_secondary
                                },
                            );
                            Self::metric_chip(
                                ui,
                                "Route/Hop Drop",
                                &format!("{}", analytics.loss_breakdown.routing_or_hop_limit),
                                if analytics.loss_breakdown.routing_or_hop_limit > 0 {
                                    p.warn
                                } else {
                                    p.text_secondary
                                },
                            );
                            Self::metric_chip(
                                ui,
                                "Retries",
                                &format!("{}", analytics.total_retries),
                                if analytics.total_retries > 0 {
                                    p.accent
                                } else {
                                    p.text_secondary
                                },
                            );
                            Self::metric_chip(
                                ui,
                                "Duplicates",
                                &format!("{}", analytics.total_duplicates),
                                if analytics.total_duplicates > 0 {
                                    p.warn
                                } else {
                                    p.text_secondary
                                },
                            );
                            Self::metric_chip(
                                ui,
                                "Relays",
                                &format!("{}", analytics.total_forwards),
                                p.text_secondary,
                            );
                            Self::metric_chip(
                                ui,
                                "ACKs",
                                &format!("{}", analytics.ack_received_count),
                                if analytics.ack_received_count > 0 {
                                    p.ok
                                } else {
                                    p.text_secondary
                                },
                            );
                        });

                        let active_nodes: Vec<_> = analytics
                            .per_node
                            .iter()
                            .filter(|n| {
                                n.packets_sent > 0
                                    || n.packets_forwarded > 0
                                    || n.packets_received > 0
                            })
                            .collect();
                        if !active_nodes.is_empty() {
                            ui.add_space(4.0);
                            egui::ScrollArea::horizontal()
                                .max_height(26.0)
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new("Per-Node:")
                                                .size(11.0)
                                                .color(p.text_disabled),
                                        );
                                        for na in active_nodes {
                                            let display_name = topology
                                                .get_node(na.node_id)
                                                .map(|n| n.name.as_str())
                                                .unwrap_or("Node");
                                            // Avoid misleading "TX:0 PDR:0%" on receive-only nodes.
                                            let text = if na.role == NodeRole::Gateway {
                                                format!(
                                                    "{} RX:{}",
                                                    display_name, na.packets_received
                                                )
                                            } else if na.role == NodeRole::Relay {
                                                format!(
                                                    "{} FWD:{} DC:{:.1}%",
                                                    display_name,
                                                    na.packets_forwarded,
                                                    na.duty_cycle_pct
                                                )
                                            } else if na.packets_sent == 0 {
                                                format!(
                                                    "{} RX:{}",
                                                    display_name, na.packets_received
                                                )
                                            } else if na.packets_received > 0 {
                                                format!(
                                                    "{} TX:{} RX:{} PDR:{:.0}%",
                                                    display_name,
                                                    na.packets_sent,
                                                    na.packets_received,
                                                    na.delivery_ratio * 100.0,
                                                )
                                            } else {
                                                format!(
                                                    "{} TX:{} PDR:{:.0}%",
                                                    display_name,
                                                    na.packets_sent,
                                                    na.delivery_ratio * 100.0,
                                                )
                                            };
                                            egui::Frame::new()
                                                .fill(p.bg_raised)
                                                .stroke(egui::Stroke::new(1.0, p.border))
                                                .corner_radius(4.0)
                                                .inner_margin(egui::Margin::symmetric(6, 2))
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        RichText::new(text)
                                                            .family(egui::FontFamily::Monospace)
                                                            .size(10.5)
                                                            .color(p.text_secondary),
                                                    );
                                                });
                                        }
                                    });
                                });
                        }
                    });
            }

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            if filters.show_comm_test {
                Self::show_comm_test(ui, packets, topology, data_source, comm_test);
                return;
            }
            if filters.show_events_timeline {
                Self::show_events_timeline(ui, events, filters, selected_packet_id);
                return;
            }

            // Packet table filter
            let filtered: Vec<&Packet> = packets
                .iter()
                .filter(|pk| {
                    if let Some(src) = filters.source_filter {
                        if pk.header.source_id != src {
                            return false;
                        }
                    }
                    if let Some(s) = filters.status_filter {
                        if pk.status != s {
                            return false;
                        }
                    }
                    if !filters.search_query.is_empty() {
                        let q = filters.search_query.to_lowercase();
                        let reason_match = pk
                            .loss_reason
                            .as_deref()
                            .unwrap_or("")
                            .to_lowercase()
                            .contains(&q);
                        let m = pk.payload_preview.to_lowercase().contains(&q)
                            || pk.id.to_string().to_lowercase().contains(&q)
                            || format!("{}", pk.header.sequence_number).contains(&q)
                            || reason_match;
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
                (ui.available_height() - 190.0).max(180.0)
            } else {
                ui.available_height() - 10.0
            };

            ui.allocate_ui(egui::Vec2::new(ui.available_width(), table_height), |ui| {
                TableBuilder::new(ui)
                    .striped(true)
                    .resizable(true)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::exact(84.0)) // ID
                    .column(Column::exact(48.0)) // Seq
                    .column(Column::exact(96.0)) // Time (HH:MM:SS.mmm)
                    .column(Column::exact(108.0)) // Source (unique name)
                    .column(Column::exact(108.0)) // Dest (unique name)
                    .column(Column::exact(38.0)) // SF
                    .column(Column::exact(58.0)) // Hop/R
                    .column(Column::exact(68.0)) // Airtime
                    .column(Column::exact(104.0)) // Status
                    .column(Column::exact(172.0)) // Signal (RSSI + SNR)
                    .column(Column::remainder()) // Payload / Notes
                    .header(24.0, |mut h| {
                        for (label, tip) in [
                            ("ID", "Short packet identifier"),
                            ("Seq", "Sequence number"),
                            (
                                "Time",
                                "Local arrival time (HH:MM:SS.mmm); hover row for raw ms",
                            ),
                            ("Source", "Transmitting node"),
                            ("Dest", "Destination node"),
                            ("SF", "LoRa spreading factor"),
                            ("Hop/R", "Hop count / Retransmission attempt"),
                            ("Airtime", "Computed time-on-air"),
                            ("Status", "Delivery status"),
                            ("Signal", "Measured RSSI (dBm) and SNR (dB)"),
                            ("Payload / Notes", "Decoded payload or loss reason"),
                        ] {
                            h.col(|ui| {
                                ui.label(
                                    RichText::new(label)
                                        .size(11.5)
                                        .strong()
                                        .color(p.text_secondary),
                                )
                                .on_hover_text(tip);
                            });
                        }
                    })
                    .body(|mut body| {
                        for pk in filtered.iter().rev() {
                            let is_sel = *selected_packet_id == Some(pk.id);
                            let fmt_ts = crate::widgets::format_timestamp_ms(pk.created_at_ms);
                            let src_lbl = topology
                                .get_node(pk.header.source_id)
                                .map(|n| n.name.clone())
                                .unwrap_or_else(|| format!("{}", pk.header.source_id));
                            let dst_lbl = topology
                                .get_node(pk.header.destination_id)
                                .map(|n| n.name.clone())
                                .unwrap_or_else(|| format!("{}", pk.header.destination_id));
                            body.row(24.0, |mut row| {
                                row.set_selected(is_sel);
                                row.col(|ui| {
                                    if ui
                                        .selectable_label(
                                            is_sel,
                                            RichText::new(format!("{}", pk.id))
                                                .family(egui::FontFamily::Monospace)
                                                .size(11.5),
                                        )
                                        .on_hover_cursor(CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        *selected_packet_id = Some(pk.id);
                                    }
                                });
                                row.col(|ui| {
                                    let dup_tag = if pk.is_duplicate { "D" } else { "" };
                                    ui.label(
                                        RichText::new(format!(
                                            "#{:03}{}",
                                            pk.header.sequence_number, dup_tag
                                        ))
                                        .family(egui::FontFamily::Monospace)
                                        .size(11.5),
                                    );
                                });
                                row.col(|ui| {
                                    ui.label(
                                        RichText::new(&fmt_ts)
                                            .family(egui::FontFamily::Monospace)
                                            .size(11.5),
                                    )
                                    .on_hover_text(format!(
                                        "Raw timestamp: {} ms",
                                        pk.created_at_ms
                                    ));
                                });
                                row.col(|ui| {
                                    ui.add(
                                        egui::Label::new(RichText::new(&src_lbl).size(11.5))
                                            .truncate(),
                                    )
                                    .on_hover_text(format!(
                                        "{} ({})",
                                        src_lbl, pk.header.source_id
                                    ));
                                });
                                row.col(|ui| {
                                    ui.add(
                                        egui::Label::new(RichText::new(&dst_lbl).size(11.5))
                                            .truncate(),
                                    )
                                    .on_hover_text(format!(
                                        "{} ({})",
                                        dst_lbl, pk.header.destination_id
                                    ));
                                });
                                row.col(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "SF{}",
                                            pk.header.spreading_factor.value()
                                        ))
                                        .family(egui::FontFamily::Monospace)
                                        .size(11.5),
                                    );
                                });
                                row.col(|ui| {
                                    let hr = if pk.retry_attempt > 0 {
                                        format!("{}h / {}r", pk.hop_count, pk.retry_attempt)
                                    } else {
                                        format!("{} hop", pk.hop_count)
                                    };
                                    ui.label(
                                        RichText::new(hr)
                                            .family(egui::FontFamily::Monospace)
                                            .size(11.0)
                                            .color(p.text_secondary),
                                    )
                                    .on_hover_text(format!(
                                        "{} hop(s), {} retry attempt(s)",
                                        pk.hop_count, pk.retry_attempt
                                    ));
                                });
                                row.col(|ui| {
                                    ui.label(
                                        RichText::new(format!("{:.1}ms", pk.header.airtime_ms))
                                            .family(egui::FontFamily::Monospace)
                                            .size(11.5),
                                    );
                                });
                                row.col(|ui| {
                                    let (text, st) = match pk.status {
                                        PacketStatus::Delivered => {
                                            if pk.ack_received {
                                                ("Delivered+ACK", Status::Ok)
                                            } else {
                                                ("Delivered", Status::Ok)
                                            }
                                        }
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
                                    let txt = match &pk.loss_reason {
                                        Some(reason) => {
                                            format!("{} ({})", pk.payload_preview, reason)
                                        }
                                        None => pk.payload_preview.clone(),
                                    };
                                    ui.label(RichText::new(txt).size(11.5).color(p.text_secondary));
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

    fn metric_chip(ui: &mut Ui, label: &str, value: &str, value_col: egui::Color32) {
        let p = Theme::p();
        egui::Frame::new()
            .fill(p.bg_raised)
            .stroke(egui::Stroke::new(1.0, p.border))
            .corner_radius(4.0)
            .inner_margin(egui::Margin::symmetric(7, 3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).size(11.0).color(p.text_secondary));
                    ui.label(
                        RichText::new(value)
                            .family(egui::FontFamily::Monospace)
                            .size(11.0)
                            .strong()
                            .color(value_col),
                    );
                });
            });
    }

    fn show_events_timeline(
        ui: &mut Ui,
        events: &[SimulationEventRecord],
        filters: &AnalyzerFilters,
        selected_packet_id: &mut Option<PacketId>,
    ) {
        let p = Theme::p();
        let filtered: Vec<&SimulationEventRecord> = events
            .iter()
            .filter(|rec| {
                if let Some(src) = filters.source_filter {
                    let matches_node = match &rec.event {
                        SimulationEvent::PacketCreated { node_id, .. } => *node_id == src,
                        SimulationEvent::TransmissionStarted { source_id, .. }
                        | SimulationEvent::AckReceived { source_id, .. }
                        | SimulationEvent::DuplicateDetected { source_id, .. } => *source_id == src,
                        SimulationEvent::AckScheduled { destination_id, .. } => {
                            *destination_id == src
                        }
                        SimulationEvent::PacketReceived { destination_id, .. } => {
                            *destination_id == src
                        }
                        SimulationEvent::PacketForwarded {
                            via_relay,
                            next_hop,
                            ..
                        } => *via_relay == src || *next_hop == src,
                        SimulationEvent::NodeStatusChanged { node_id, .. } => *node_id == src,
                        _ => false,
                    };
                    if !matches_node {
                        return false;
                    }
                }
                if !filters.search_query.is_empty() {
                    let q = filters.search_query.to_lowercase();
                    let detail = format!("{:?}", rec.event).to_lowercase();
                    if !detail.contains(&q) {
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
                    RichText::new("No simulation events match the current filters.")
                        .size(13.0)
                        .color(p.text_secondary),
                );
            });
            return;
        }

        ui.allocate_ui(
            egui::Vec2::new(ui.available_width(), ui.available_height() - 10.0),
            |ui| {
                TableBuilder::new(ui)
                    .striped(true)
                    .resizable(true)
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(Column::exact(64.0))
                    .column(Column::exact(84.0))
                    .column(Column::exact(140.0))
                    .column(Column::remainder())
                    .header(24.0, |mut h| {
                        for lbl in [
                            "Ev#",
                            "Time",
                            "Event Type",
                            "Details (click to inspect packet)",
                        ] {
                            h.col(|ui| {
                                ui.label(
                                    RichText::new(lbl)
                                        .size(11.5)
                                        .strong()
                                        .color(p.text_secondary),
                                );
                            });
                        }
                    })
                    .body(|mut body| {
                        for rec in filtered.iter().rev() {
                            let (kind, st, detail, pkt_ref) = Self::describe_event(&rec.event);
                            body.row(24.0, |mut row| {
                                row.col(|ui| {
                                    ui.label(
                                        RichText::new(format!("#{}", rec.seq_id))
                                            .family(egui::FontFamily::Monospace)
                                            .size(11.5)
                                            .color(p.text_disabled),
                                    );
                                });
                                row.col(|ui| {
                                    ui.label(
                                        RichText::new(format!("{} ms", rec.event.timestamp_ms()))
                                            .family(egui::FontFamily::Monospace)
                                            .size(11.5)
                                            .color(p.accent),
                                    );
                                });
                                row.col(|ui| {
                                    status_pill(ui, kind, st);
                                });
                                row.col(|ui| {
                                    if let Some(pid) = pkt_ref {
                                        let is_sel = *selected_packet_id == Some(pid);
                                        if ui
                                            .selectable_label(
                                                is_sel,
                                                RichText::new(detail).size(11.5),
                                            )
                                            .on_hover_cursor(CursorIcon::PointingHand)
                                            .clicked()
                                        {
                                            *selected_packet_id = Some(pid);
                                        }
                                    } else {
                                        ui.label(
                                            RichText::new(detail)
                                                .size(11.5)
                                                .color(p.text_secondary),
                                        );
                                    }
                                });
                            });
                        }
                    });
            },
        );
    }

    fn describe_event(ev: &SimulationEvent) -> (&'static str, Status, String, Option<PacketId>) {
        match ev {
            SimulationEvent::PacketCreated {
                packet_id,
                node_id,
                seq,
                ..
            } => (
                "Created",
                Status::Neutral,
                format!("Pkt {} generated by {} (seq #{})", packet_id, node_id, seq),
                Some(*packet_id),
            ),
            SimulationEvent::TransmissionStarted {
                packet_id,
                source_id,
                airtime_ms,
                ..
            } => (
                "TX Start",
                Status::Accent,
                format!(
                    "Pkt {} TX from {} ({:.1} ms airtime)",
                    packet_id, source_id, airtime_ms
                ),
                Some(*packet_id),
            ),
            SimulationEvent::TransmissionCompleted { packet_id, .. } => (
                "TX Done",
                Status::Neutral,
                format!("Pkt {} cleared RF medium", packet_id),
                Some(*packet_id),
            ),
            SimulationEvent::PacketReceived {
                packet_id,
                destination_id,
                rssi_dbm,
                snr_db,
                ..
            } => (
                "Received",
                Status::Ok,
                format!(
                    "Pkt {} delivered to {} (RSSI {:.1} dBm, SNR {:.1} dB)",
                    packet_id, destination_id, rssi_dbm, snr_db
                ),
                Some(*packet_id),
            ),
            SimulationEvent::PacketLost {
                packet_id, reason, ..
            } => (
                "Lost",
                Status::Err,
                format!("Pkt {} lost: {}", packet_id, reason),
                Some(*packet_id),
            ),
            SimulationEvent::CollisionDetected {
                packet_id,
                colliding_with,
                ..
            } => (
                "Collision",
                Status::Err,
                format!("Pkt {} collided with {}", packet_id, colliding_with),
                Some(*packet_id),
            ),
            SimulationEvent::AckScheduled {
                packet_id,
                destination_id,
                ..
            } => (
                "ACK Sched",
                Status::Accent,
                format!("ACK scheduled to {} for pkt {}", destination_id, packet_id),
                Some(*packet_id),
            ),
            SimulationEvent::AckReceived {
                packet_id,
                source_id,
                ..
            } => (
                "ACK RX",
                Status::Ok,
                format!("{} received ACK for pkt {}", source_id, packet_id),
                Some(*packet_id),
            ),
            SimulationEvent::TimeoutTriggered {
                packet_id, attempt, ..
            } => (
                "Timeout",
                Status::Warn,
                format!("ACK timeout on pkt {} (attempt {})", packet_id, attempt),
                Some(*packet_id),
            ),
            SimulationEvent::RetransmissionScheduled {
                packet_id,
                attempt,
                execute_at_ms,
                ..
            } => (
                "Retry Sched",
                Status::Warn,
                format!(
                    "Pkt {} retry #{} queued for {} ms",
                    packet_id, attempt, execute_at_ms
                ),
                Some(*packet_id),
            ),
            SimulationEvent::DuplicateDetected { source_id, seq, .. } => (
                "Duplicate",
                Status::Neutral,
                format!("Gateway detected duplicate seq #{} from {}", seq, source_id),
                None,
            ),
            SimulationEvent::PacketForwarded {
                packet_id,
                via_relay,
                next_hop,
                hop_count,
                ..
            } => (
                "Mesh Hop",
                Status::Accent,
                format!(
                    "Pkt {} relayed via {} -> {} (hop #{})",
                    packet_id, via_relay, next_hop, hop_count
                ),
                Some(*packet_id),
            ),
            SimulationEvent::NodeStatusChanged {
                node_id,
                old_status,
                new_status,
                ..
            } => (
                "Node State",
                Status::Warn,
                format!("{} changed {:?} -> {:?}", node_id, old_status, new_status),
                None,
            ),
        }
    }

    fn show_comm_test(
        ui: &mut Ui,
        packets: &[Packet],
        topology: &NetworkTopology,
        data_source: DataSource,
        comm: &mut CommTestState,
    ) {
        let p = Theme::p();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // 2.1 Packet Transmission
                card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section_header(
                        ui,
                        "",
                        "Packet Transmission & Burst Generator",
                        Some("Text or hexadecimal payloads with sequence tracking & confirmation history"),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut comm.is_hex, false, "Text");
                        ui.selectable_value(&mut comm.is_hex, true, "Hex");
                        ui.add(
                            egui::TextEdit::singleline(&mut comm.payload_input)
                                .hint_text(if comm.is_hex {
                                    "48 45 4C 4C 4F"
                                } else {
                                    "CMD:PING"
                                })
                                .desired_width(220.0),
                        );
                        ui.label(RichText::new("Count").size(12.0).color(p.text_secondary));
                        ui.add(egui::DragValue::new(&mut comm.packet_count).range(1..=100));
                        ui.label(
                            RichText::new("Interval (ms)")
                                .size(12.0)
                                .color(p.text_secondary),
                        );
                        ui.add(
                            egui::DragValue::new(&mut comm.interval_ms)
                                .speed(50.0)
                                .range(200..=60_000),
                        );
                        ui.label(RichText::new("Next Seq").size(12.0).color(p.text_secondary));
                        ui.add(egui::DragValue::new(&mut comm.next_seq).range(1..=u32::MAX));
                    });

                    ui.add_space(4.0);
                    match comm.decoded_payload() {
                        Ok(bytes) => {
                            let hex_preview: String = bytes
                                .iter()
                                .take(24)
                                .map(|b| format!("{:02X}", b))
                                .collect::<Vec<_>>()
                                .join(" ");
                            ui.label(
                                RichText::new(format!(
                                    "Preview ({} bytes): {}",
                                    bytes.len(),
                                    if hex_preview.is_empty() {
                                        "<empty>".to_string()
                                    } else {
                                        hex_preview
                                    }
                                ))
                                .family(egui::FontFamily::Monospace)
                                .size(11.5)
                                .color(p.text_secondary),
                            );
                        }
                        Err(err) => {
                            ui.label(RichText::new(err).size(11.5).color(p.err));
                        }
                    }

                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new("Wio-Node-1 Mode:")
                                .size(12.0)
                                .color(p.text_secondary),
                        );
                        for &role in WioRadioRole::all() {
                            if ui
                                .selectable_value(&mut comm.node1_role, role, role.label())
                                .changed()
                            {
                                comm.apply_node1_role = true;
                            }
                        }
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new("Wio-Node-2 Mode:")
                                .size(12.0)
                                .color(p.text_secondary),
                        );
                        for &role in WioRadioRole::all() {
                            if ui
                                .selectable_value(&mut comm.node2_role, role, role.label())
                                .changed()
                            {
                                comm.apply_node2_role = true;
                            }
                        }
                    });

                    ui.add_space(6.0);
                    let valid_payload = comm.decoded_payload().is_ok();
                    ui.horizontal_wrapped(|ui| {
                        ui.add_enabled_ui(valid_payload, |ui| {
                            if primary_button(ui, "Send Once").clicked() {
                                comm.trigger_send_once = true;
                            }
                            if comm.burst_remaining == 0 {
                                if secondary_button(
                                    ui,
                                    format!("Send Burst ({}x)", comm.packet_count),
                                )
                                .clicked()
                                {
                                    comm.trigger_start_burst = true;
                                }
                            } else if secondary_button(
                                ui,
                                format!("Stop Burst ({} left)", comm.burst_remaining),
                            )
                            .clicked()
                            {
                                comm.trigger_stop_burst = true;
                            }
                        });
                        if secondary_button(ui, "Clear History").clicked() {
                            comm.trigger_clear_history = true;
                        }
                        ui.checkbox(&mut comm.continuous_rx_enabled, "Continuous RX");
                        if data_source == DataSource::Hardware && topology.nodes.len() < 2 {
                            status_pill(
                                ui,
                                "Single Wio-E5 (local TX/RX only; 2nd radio needed for RF link)",
                                Status::Warn,
                            );
                        } else if data_source == DataSource::Hardware {
                            status_pill(ui, "Dual Wio-E5 Link Ready", Status::Ok);
                        }
                    });

                    if !comm.tx_history.is_empty() {
                        ui.add_space(6.0);
                        egui::ScrollArea::vertical()
                            .id_salt("comm_tx_hist_scroll")
                            .max_height(100.0)
                            .show(ui, |ui| {
                                for entry in comm.tx_history.iter().rev().take(20) {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "[{}] seq={} '{}' -> {}",
                                                entry.timestamp_label,
                                                entry.seq,
                                                entry.payload_preview,
                                                entry.status
                                            ))
                                            .family(egui::FontFamily::Monospace)
                                            .size(11.0)
                                            .color(if entry.error.is_some() {
                                                p.err
                                            } else {
                                                p.text_secondary
                                            }),
                                        );
                                        if let Some(ref e) = entry.error {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(e).size(11.0).color(p.err),
                                                )
                                                .wrap(),
                                            );
                                        }
                                    });
                                }
                            });
                    }
                });

                ui.add_space(8.0);

                // 2.2 Live Received Messages (both nodes, real-time from `packets`)
                card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section_header(
                        ui,
                        "",
                        "Received Messages (Live RX)",
                        Some("Real packets captured from connected devices / simulation — zero fabricated entries"),
                    );
                    let rx_packets: Vec<&Packet> = packets
                        .iter()
                        .filter(|pk| {
                            pk.status == PacketStatus::Delivered
                                || pk.source == DataSource::Hardware
                        })
                        .collect();
                    let n1_rx = rx_packets
                        .iter()
                        .filter(|pk| pk.header.destination_id == NodeId(1))
                        .count();
                    let n2_rx = rx_packets
                        .iter()
                        .filter(|pk| pk.header.destination_id == NodeId(2))
                        .count();
                    ui.horizontal_wrapped(|ui| {
                        Self::metric_chip(
                            ui,
                            "Total RX",
                            &format!("{}", rx_packets.len()),
                            p.accent_green,
                        );
                        Self::metric_chip(ui, "Node-1 RX", &format!("{}", n1_rx), p.text_primary);
                        Self::metric_chip(ui, "Node-2 RX", &format!("{}", n2_rx), p.text_primary);
                    });
                    ui.add_space(4.0);
                    if rx_packets.is_empty() {
                        ui.label(
                            RichText::new(
                                "No received packets yet. Ensure both nodes are connected and armed with matching Regional Band + 50-ohm antenna.",
                            )
                            .size(11.5)
                            .color(p.text_secondary),
                        );
                    } else {
                        egui::ScrollArea::vertical()
                            .id_salt("comm_rx_live_scroll")
                            .max_height(120.0)
                            .show(ui, |ui| {
                                for pk in rx_packets.iter().rev().take(25) {
                                    let rssi_s = pk
                                        .rssi_dbm
                                        .map(|r| format!("{:.0} dBm", r))
                                        .unwrap_or_else(|| "—".to_string());
                                    let snr_s = pk
                                        .snr_db
                                        .map(|s| format!("{:.1} dB", s))
                                        .unwrap_or_else(|| "—".to_string());
                                    let hex_s: String = pk
                                        .payload
                                        .iter()
                                        .take(16)
                                        .map(|b| format!("{:02X}", b))
                                        .collect::<Vec<_>>()
                                        .join(" ");
                                    ui.label(
                                        RichText::new(format!(
                                            "#{} {} -> {} | '{}' | RSSI {} | SNR {} | {}B [{}]",
                                            pk.header.sequence_number,
                                            pk.header.source_id,
                                            pk.header.destination_id,
                                            pk.payload_preview,
                                            rssi_s,
                                            snr_s,
                                            pk.payload.len(),
                                            hex_s
                                        ))
                                        .family(egui::FontFamily::Monospace)
                                        .size(11.0)
                                        .color(p.accent_green),
                                    );
                                }
                            });
                    }
                });

                ui.add_space(8.0);

                // 2.3 Communication Statistics
                let comm_stats =
                    CommunicationStats::compute(packets, comm.expected_packets_override);
                card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section_header(
                        ui,
                        "",
                        "Communication Statistics (PDR, Missing Sequences & Signal Distribution)",
                        Some("PDR = (Unique Received / Expected) x 100 · Duplicates & out-of-order tracked separately"),
                    );
                    ui.horizontal_wrapped(|ui| {
                        Self::metric_chip(
                            ui,
                            "TX",
                            &format!("{}", comm_stats.total_transmitted),
                            p.text_primary,
                        );
                        Self::metric_chip(
                            ui,
                            "Unique RX",
                            &format!("{}", comm_stats.total_received),
                            p.accent_green,
                        );
                        Self::metric_chip(
                            ui,
                            "PDR",
                            &format!("{:.1}%", comm_stats.pdr_pct),
                            p.accent_green,
                        );
                        Self::metric_chip(
                            ui,
                            "Loss",
                            &format!("{:.1}%", comm_stats.loss_pct),
                            p.err,
                        );
                        Self::metric_chip(
                            ui,
                            "Duplicates",
                            &format!("{}", comm_stats.duplicate_count),
                            p.text_secondary,
                        );
                        Self::metric_chip(
                            ui,
                            "Out-of-Order",
                            &format!("{}", comm_stats.out_of_order_count),
                            p.warn,
                        );
                    });
                    ui.add_space(4.0);
                    let missing_str = if comm_stats.missing_sequences.is_empty() {
                        "None".to_string()
                    } else {
                        let shown: Vec<String> = comm_stats
                            .missing_sequences
                            .iter()
                            .take(12)
                            .map(|s| s.to_string())
                            .collect();
                        if comm_stats.missing_sequences.len() > 12 {
                            format!(
                                "{} (+{} more)",
                                shown.join(", "),
                                comm_stats.missing_sequences.len() - 12
                            )
                        } else {
                            shown.join(", ")
                        }
                    };
                    ui.label(
                        RichText::new(format!("Missing Sequences: {}", missing_str))
                            .family(egui::FontFamily::Monospace)
                            .size(11.5)
                            .color(p.text_secondary),
                    );
                    ui.horizontal_wrapped(|ui| {
                        let rssi_str = comm_stats
                            .rssi_histogram
                            .iter()
                            .map(|(k, v)| format!("{}: {}", k, v))
                            .collect::<Vec<_>>()
                            .join(" | ");
                        ui.label(
                            RichText::new(format!("RSSI Dist: {}", rssi_str))
                                .family(egui::FontFamily::Monospace)
                                .size(11.0)
                                .color(p.text_secondary),
                        );
                    });
                    ui.horizontal_wrapped(|ui| {
                        let snr_str = comm_stats
                            .snr_histogram
                            .iter()
                            .map(|(k, v)| format!("{}: {}", k, v))
                            .collect::<Vec<_>>()
                            .join(" | ");
                        ui.label(
                            RichText::new(format!("SNR Dist: {}", snr_str))
                                .family(egui::FontFamily::Monospace)
                                .size(11.0)
                                .color(p.text_secondary),
                        );
                    });
                });

                ui.add_space(8.0);

                // 2.4 Application-Level RTT & Ping Testing
                let rtt = RttStats::compute(&comm.ping_samples);
                card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section_header(
                        ui,
                        "",
                        "Application-Level RTT & Ping Testing",
                        Some("Includes serial and device processing overhead — not pure radio propagation latency"),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Pings").size(12.0).color(p.text_secondary));
                        ui.add(egui::DragValue::new(&mut comm.ping_count).range(1..=20));
                        ui.label(
                            RichText::new("Timeout (ms)")
                                .size(12.0)
                                .color(p.text_secondary),
                        );
                        ui.add(
                            egui::DragValue::new(&mut comm.ping_timeout_ms)
                                .speed(100.0)
                                .range(200..=10_000),
                        );
                        if primary_button(ui, "Run Ping Test").clicked() {
                            comm.trigger_run_ping = true;
                        }
                    });

                    ui.add_space(6.0);
                    let fmt_ms = |v: Option<f64>| -> String {
                        v.map(|x| format!("{:.1} ms", x))
                            .unwrap_or_else(|| "—".to_string())
                    };
                    ui.horizontal_wrapped(|ui| {
                        Self::metric_chip(ui, "Sent", &format!("{}", rtt.sent), p.text_primary);
                        Self::metric_chip(ui, "OK", &format!("{}", rtt.received), p.accent_green);
                        Self::metric_chip(ui, "Timeouts", &format!("{}", rtt.timed_out), p.warn);
                        Self::metric_chip(ui, "Failed", &format!("{}", rtt.failed), p.err);
                        Self::metric_chip(ui, "Min", &fmt_ms(rtt.min_ms), p.text_primary);
                        Self::metric_chip(ui, "Avg", &fmt_ms(rtt.avg_ms), p.accent_blue);
                        Self::metric_chip(ui, "Max", &fmt_ms(rtt.max_ms), p.text_primary);
                        Self::metric_chip(ui, "StdDev", &fmt_ms(rtt.std_dev_ms), p.text_secondary);
                        Self::metric_chip(ui, "P50", &fmt_ms(rtt.p50_ms), p.text_secondary);
                        Self::metric_chip(ui, "P95", &fmt_ms(rtt.p95_ms), p.text_secondary);
                    });
                });
            });
    }
}
