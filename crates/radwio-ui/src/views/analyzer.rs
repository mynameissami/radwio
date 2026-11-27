// AnalyzerView — filter bar + analytics strip + packet/event tables + hex viewer

use crate::components::{HexViewer, SignalMeter};
use crate::theme::Theme;
use crate::widgets::{secondary_button, status_pill, Status};
use egui::{CursorIcon, RichText, Ui};
use egui_extras::{Column, TableBuilder};
use radwio_analytics::NetworkAnalytics;
use radwio_domain::prelude::*;

#[derive(Default)]
pub struct AnalyzerFilters {
    pub search_query: String,
    pub source_filter: Option<NodeId>,
    pub status_filter: Option<PacketStatus>,
    pub show_events_timeline: bool,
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

                for (lbl, is_events) in [("Packets", false), ("Event Timeline", true)] {
                    let active = filters.show_events_timeline == is_events;
                    let fill = if active { p.bg_selected } else { p.bg_panel };
                    let stroke_col = if active { p.text_primary } else { p.border };
                    let text_col = if active {
                        p.text_primary
                    } else {
                        p.text_secondary
                    };
                    let btn = egui::Button::new(RichText::new(lbl).size(12.0).color(text_col))
                        .fill(fill)
                        .stroke(egui::Stroke::new(1.0, stroke_col))
                        .corner_radius(6.0);
                    if ui
                        .add(btn)
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        filters.show_events_timeline = is_events;
                    }
                }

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
                        .hint_text("Search payload, ID, seq...")
                        .desired_width(180.0),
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
                    ui.add_space(6.0);
                    for (label, opt) in &[
                        ("All", None),
                        ("Delivered", Some(PacketStatus::Delivered)),
                        ("Lost", Some(PacketStatus::Lost)),
                        ("Collided", Some(PacketStatus::Collided)),
                        ("In Flight", Some(PacketStatus::Transmitting)),
                    ] {
                        let sel = filters.status_filter == *opt;
                        let color = if sel {
                            p.text_primary
                        } else {
                            p.text_secondary
                        };
                        let resp = ui
                            .add(
                                egui::Label::new(
                                    RichText::new(*label).size(12.5).color(color).strong(),
                                )
                                .sense(egui::Sense::click()),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand);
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
                            };
                            status_pill(ui, prov, Status::Accent);
                            ui.add_space(6.0);
                            Self::metric_chip(
                                ui,
                                "PDR",
                                &format!("{:.1}%", analytics.packet_stats.delivery_ratio * 100.0),
                                p.accent_green,
                            );
                            Self::metric_chip(
                                ui,
                                "Collisions",
                                &format!("{}", analytics.loss_breakdown.collision),
                                p.accent_orange,
                            );
                            Self::metric_chip(
                                ui,
                                "SNR/Sens Drop",
                                &format!("{}", analytics.loss_breakdown.sensitivity_or_snr),
                                p.err,
                            );
                            Self::metric_chip(
                                ui,
                                "Route/Hop Drop",
                                &format!("{}", analytics.loss_breakdown.routing_or_hop_limit),
                                p.warn,
                            );
                            Self::metric_chip(
                                ui,
                                "Retries",
                                &format!("{}", analytics.total_retries),
                                p.accent_blue,
                            );
                            Self::metric_chip(
                                ui,
                                "Duplicates",
                                &format!("{}", analytics.total_duplicates),
                                p.text_secondary,
                            );
                            Self::metric_chip(
                                ui,
                                "Relays",
                                &format!("{}", analytics.total_forwards),
                                p.accent_purple,
                            );
                            Self::metric_chip(
                                ui,
                                "ACKs",
                                &format!("{}", analytics.ack_received_count),
                                p.accent_green,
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
                                            let text = if na.role == NodeRole::Gateway {
                                                format!("{} RX:{}", na.node_id, na.packets_received)
                                            } else if na.role == NodeRole::Relay {
                                                format!(
                                                    "{} FWD:{} DC:{:.1}%",
                                                    na.node_id,
                                                    na.packets_forwarded,
                                                    na.duty_cycle_pct
                                                )
                                            } else {
                                                format!(
                                                    "{} TX:{} PDR:{:.0}%",
                                                    na.node_id,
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
                    .column(Column::exact(84.0))
                    .column(Column::exact(46.0))
                    .column(Column::exact(68.0))
                    .column(Column::exact(64.0))
                    .column(Column::exact(64.0))
                    .column(Column::exact(38.0))
                    .column(Column::exact(42.0))
                    .column(Column::exact(68.0))
                    .column(Column::exact(96.0))
                    .column(Column::exact(120.0))
                    .column(Column::remainder())
                    .header(24.0, |mut h| {
                        for label in &[
                            "ID",
                            "Seq",
                            "Time",
                            "Source",
                            "Dest",
                            "SF",
                            "Hop/R",
                            "Airtime",
                            "Status",
                            "Signal",
                            "Payload / Notes",
                        ] {
                            h.col(|ui| {
                                ui.label(
                                    RichText::new(*label)
                                        .size(11.5)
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
                                        RichText::new(format!("{}", pk.created_at_ms))
                                            .family(egui::FontFamily::Monospace)
                                            .size(11.5),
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
                                        .size(11.5),
                                    );
                                });
                                row.col(|ui| {
                                    let hr = if pk.retry_attempt > 0 {
                                        format!("{}h/{}r", pk.hop_count, pk.retry_attempt)
                                    } else {
                                        format!("{}h", pk.hop_count)
                                    };
                                    ui.label(
                                        RichText::new(hr)
                                            .family(egui::FontFamily::Monospace)
                                            .size(11.0)
                                            .color(p.text_secondary),
                                    );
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
}
