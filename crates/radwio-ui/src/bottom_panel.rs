// BottomPanel — underlined text tabs, filterable packet stream, events, live diagnostics, directional link metrics.

use crate::components::SignalMeter;
use crate::theme::Theme;
use crate::widgets::{secondary_button, status_chip, status_pill, Status};
use egui::{Frame, RichText, ScrollArea, Stroke, Ui};
use egui_extras::{Column, TableBuilder};
use radwio_analytics::{LinkAnalyticsSnapshot, LinkQualityStatus};
use radwio_domain::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BottomTab {
    #[default]
    PacketLog,
    EventLog,
    Diagnostics,
    LinkMetrics,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DirectionFilter {
    #[default]
    All,
    FromGateway,
    ToGateway,
}

impl DirectionFilter {
    pub fn label(&self) -> &'static str {
        match self {
            Self::All => "All Dir",
            Self::FromGateway => "Downlink",
            Self::ToGateway => "Uplink",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiagnosticSeverity {
    #[default]
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticEntry {
    pub category: String,
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub source: String,
}

#[derive(Debug, Clone, Default)]
pub struct BottomPanelState {
    pub search_query: String,
    pub node_filter: Option<NodeId>,
    pub direction_filter: DirectionFilter,
    pub status_filter: Option<PacketStatus>,
    pub paused: bool,
    pub auto_scroll: bool,
    pub expanded_packet_id: Option<PacketId>,
    pub frozen_packet_count: Option<usize>,
    /// Whether the dock body is currently expanded (collapsed by default when empty).
    pub expanded: bool,
    /// `Some(true/false)` once the user manually opens/closes the dock so auto-expand won't override.
    pub user_override: Option<bool>,
}

#[derive(Debug, Default)]
pub struct BottomPanelActions {
    pub selected_packet: Option<PacketId>,
    pub selected_link: Option<LinkId>,
    pub export_csv_requested: bool,
}

pub struct BottomPanel;

impl BottomPanel {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        current_tab: &mut BottomTab,
        state: &mut BottomPanelState,
        topology: &NetworkTopology,
        packets: &[Packet],
        events: &[SimulationEventRecord],
        diagnostics: &[DiagnosticEntry],
        link_analytics: &LinkAnalyticsSnapshot,
        is_simulation_mode: bool,
        selected_packet_id: &mut Option<PacketId>,
    ) -> BottomPanelActions {
        let mut actions = BottomPanelActions::default();
        let p = Theme::p();

        let visible_packets: &[Packet] = if state.paused {
            let cap = state
                .frozen_packet_count
                .unwrap_or(packets.len())
                .min(packets.len());
            &packets[..cap]
        } else {
            state.frozen_packet_count = None;
            packets
        };

        ui.vertical(|ui| {
            // Tab bar — underlined text tabs with counts + collapse/expand chevron
            ui.horizontal(|ui| {
                let chev = if state.expanded { "▾" } else { "▸" };
                if ui
                    .add(
                        egui::Label::new(RichText::new(chev).size(13.0).color(p.text_secondary))
                            .sense(egui::Sense::click()),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(if state.expanded {
                        "Collapse bottom panel"
                    } else {
                        "Expand bottom panel"
                    })
                    .clicked()
                {
                    let next = !state.expanded;
                    state.expanded = next;
                    state.user_override = Some(next);
                }
                ui.add_space(4.0);
                let prev_tab = *current_tab;
                Self::tab_btn(
                    ui,
                    current_tab,
                    BottomTab::PacketLog,
                    &format!("Packet Stream  {}", visible_packets.len()),
                );
                Self::tab_btn(
                    ui,
                    current_tab,
                    BottomTab::EventLog,
                    &format!("Events  {}", events.len()),
                );
                Self::tab_btn(
                    ui,
                    current_tab,
                    BottomTab::Diagnostics,
                    &format!("Diagnostics  {}", diagnostics.len()),
                );
                Self::tab_btn(
                    ui,
                    current_tab,
                    BottomTab::LinkMetrics,
                    &format!("Link Metrics  {}", link_analytics.directional.len()),
                );
                if *current_tab != prev_tab && !state.expanded {
                    state.expanded = true;
                    state.user_override = Some(true);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    status_chip(
                        ui,
                        if is_simulation_mode {
                            "Simulation"
                        } else {
                            "Hardware"
                        },
                        if is_simulation_mode {
                            Status::Accent
                        } else {
                            Status::Ok
                        },
                    );
                });
            });

            if !state.expanded {
                return;
            }

            ui.separator();

            match current_tab {
                BottomTab::PacketLog => Self::packet_table(
                    ui,
                    p,
                    state,
                    topology,
                    visible_packets,
                    is_simulation_mode,
                    selected_packet_id,
                    &mut actions,
                ),
                BottomTab::EventLog => Self::event_log(ui, p, events),
                BottomTab::Diagnostics => Self::diagnostics_tab(ui, p, diagnostics),
                BottomTab::LinkMetrics => Self::link_metrics_tab(
                    ui,
                    p,
                    topology,
                    link_analytics,
                    is_simulation_mode,
                    &mut actions,
                ),
            }
        });

        actions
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
            egui::Label::new(RichText::new(label).size(12.5).color(color).strong())
                .sense(egui::Sense::click()),
        );
        if selected {
            let r = resp.rect;
            ui.painter().line_segment(
                [r.left_bottom(), r.right_bottom()],
                Stroke::new(2.0, p.accent),
            );
        }
        if resp.clicked() {
            *current = tab;
        }
        ui.add_space(10.0);
    }

    #[allow(clippy::too_many_arguments)]
    fn packet_table(
        ui: &mut Ui,
        p: crate::theme::Palette,
        state: &mut BottomPanelState,
        topology: &NetworkTopology,
        packets: &[Packet],
        is_simulation_mode: bool,
        selected_packet_id: &mut Option<PacketId>,
        actions: &mut BottomPanelActions,
    ) {
        // Filter & control bar
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut state.search_query)
                    .hint_text("Search packets")
                    .desired_width(170.0),
            );
            egui::ComboBox::from_id_salt("bp_node_filter")
                .width(105.0)
                .selected_text(
                    state
                        .node_filter
                        .and_then(|id| topology.get_node(id))
                        .map(|n| n.name.as_str())
                        .unwrap_or("All Nodes"),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut state.node_filter, None, "All Nodes");
                    for (&id, n) in &topology.nodes {
                        ui.selectable_value(&mut state.node_filter, Some(id), &n.name);
                    }
                });
            egui::ComboBox::from_id_salt("bp_dir_filter")
                .width(92.0)
                .selected_text(state.direction_filter.label())
                .show_ui(ui, |ui| {
                    for dir in [
                        DirectionFilter::All,
                        DirectionFilter::ToGateway,
                        DirectionFilter::FromGateway,
                    ] {
                        ui.selectable_value(&mut state.direction_filter, dir, dir.label());
                    }
                });
            egui::ComboBox::from_id_salt("bp_status_filter")
                .width(96.0)
                .selected_text(match state.status_filter {
                    None => "All Status",
                    Some(PacketStatus::Delivered) => "Delivered",
                    Some(PacketStatus::Lost) => "Lost",
                    Some(PacketStatus::Collided) => "Collided",
                    Some(PacketStatus::Transmitting) => "In Flight",
                    Some(PacketStatus::Created) => "Created",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut state.status_filter, None, "All Status");
                    ui.selectable_value(
                        &mut state.status_filter,
                        Some(PacketStatus::Delivered),
                        "Delivered",
                    );
                    ui.selectable_value(&mut state.status_filter, Some(PacketStatus::Lost), "Lost");
                    ui.selectable_value(
                        &mut state.status_filter,
                        Some(PacketStatus::Collided),
                        "Collided",
                    );
                    ui.selectable_value(
                        &mut state.status_filter,
                        Some(PacketStatus::Transmitting),
                        "In Flight",
                    );
                });

            if secondary_button(ui, if state.paused { "Resume" } else { "Pause" }).clicked() {
                state.paused = !state.paused;
                state.frozen_packet_count = if state.paused {
                    Some(packets.len())
                } else {
                    None
                };
            }
            crate::widgets::toggle_checkbox(ui, &mut state.auto_scroll, "Auto-scroll");
            if secondary_button(ui, "Export CSV").clicked() {
                actions.export_csv_requested = true;
            }
        });
        ui.add_space(4.0);

        let q = state.search_query.trim().to_ascii_lowercase();
        let gw_id = topology.coordinator_id;
        let filtered: Vec<&Packet> = packets
            .iter()
            .filter(|pkt| {
                if let Some(nf) = state.node_filter {
                    if pkt.header.source_id != nf && pkt.header.destination_id != nf {
                        return false;
                    }
                }
                match state.direction_filter {
                    DirectionFilter::All => {}
                    DirectionFilter::ToGateway => {
                        if pkt.header.destination_id != gw_id {
                            return false;
                        }
                    }
                    DirectionFilter::FromGateway => {
                        if pkt.header.source_id != gw_id {
                            return false;
                        }
                    }
                }
                if let Some(sf) = state.status_filter {
                    if pkt.status != sf {
                        return false;
                    }
                }
                if !q.is_empty() {
                    let hay = format!(
                        "{} #{} {} {}",
                        pkt.id,
                        pkt.header.sequence_number,
                        pkt.header.source_id,
                        pkt.payload_preview
                    )
                    .to_ascii_lowercase();
                    if !hay.contains(&q) {
                        return false;
                    }
                }
                true
            })
            .collect();

        if filtered.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(14.0);
                let message = if packets.is_empty() {
                    if is_simulation_mode {
                        "No packets yet. Run the simulation to see live traffic."
                    } else {
                        "No hardware RX packets yet. Connect a device and capture traffic."
                    }
                } else {
                    "No packets match current search/filter criteria."
                };
                ui.label(RichText::new(message).size(12.5).color(p.text_secondary));
            });
            return;
        }

        // Expandable details drawer when user toggles Details on a row
        if let Some(exp_id) = state.expanded_packet_id {
            if let Some(pkt) = filtered.iter().copied().find(|pk| pk.id == exp_id) {
                Frame::new()
                    .fill(p.bg_raised)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(6)
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "Details {} · Seq #{} · {} -> {} · {} · {} B · ToA {:.2}ms",
                                    pkt.id,
                                    pkt.header.sequence_number,
                                    pkt.header.source_id,
                                    pkt.header.destination_id,
                                    pkt.source.as_str(),
                                    pkt.payload.len(),
                                    pkt.header.airtime_ms,
                                ))
                                .family(egui::FontFamily::Monospace)
                                .size(11.5)
                                .color(p.text_primary),
                            );
                            if secondary_button(ui, "Close Details").clicked() {
                                state.expanded_packet_id = None;
                            }
                        });
                    });
                ui.add_space(4.0);
            }
        }

        let mut table = TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::exact(84.0)) // ID
            .column(Column::exact(48.0)) // Seq
            .column(Column::exact(72.0)) // Time
            .column(Column::exact(72.0)) // Source
            .column(Column::exact(72.0)) // Dest
            .column(Column::exact(48.0)) // Len
            .column(Column::exact(42.0)) // SF
            .column(Column::exact(68.0)) // Airtime
            .column(Column::exact(88.0)) // Status
            .column(Column::exact(126.0)) // Signal
            .column(Column::remainder()); // Payload + Expand

        if state.auto_scroll {
            table = table.stick_to_bottom(true);
        }

        table
            .header(24.0, |mut h| {
                for label in &[
                    "ID",
                    "Seq",
                    "Time (ms)",
                    "Source",
                    "Dest",
                    "Len",
                    "SF",
                    "Airtime",
                    "Status",
                    "Signal",
                    "Payload",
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
                for pkt in filtered.iter().rev().take(200) {
                    let is_sel = *selected_packet_id == Some(pkt.id);
                    body.row(24.0, |mut row| {
                        row.col(|ui| {
                            if ui
                                .selectable_label(
                                    is_sel,
                                    RichText::new(format!("{}", pkt.id))
                                        .family(egui::FontFamily::Monospace)
                                        .size(11.5),
                                )
                                .clicked()
                            {
                                *selected_packet_id = Some(pkt.id);
                                actions.selected_packet = Some(pkt.id);
                            }
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(format!("#{:03}", pkt.header.sequence_number))
                                    .family(egui::FontFamily::Monospace)
                                    .size(11.5),
                            );
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(format!("{}", pkt.created_at_ms))
                                    .family(egui::FontFamily::Monospace)
                                    .size(11.5),
                            );
                        });
                        row.col(|ui| {
                            ui.label(RichText::new(format!("{}", pkt.header.source_id)).size(11.5));
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(format!("{}", pkt.header.destination_id)).size(11.5),
                            );
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(format!("{}B", pkt.payload.len()))
                                    .family(egui::FontFamily::Monospace)
                                    .size(11.5),
                            );
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(format!("SF{}", pkt.header.spreading_factor.value()))
                                    .family(egui::FontFamily::Monospace)
                                    .size(11.5),
                            );
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(format!("{:.1}ms", pkt.header.airtime_ms))
                                    .family(egui::FontFamily::Monospace)
                                    .size(11.5),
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
                            ui.horizontal(|ui| {
                                if ui
                                    .small_button("+")
                                    .on_hover_text("Toggle row details")
                                    .clicked()
                                {
                                    state.expanded_packet_id =
                                        if state.expanded_packet_id == Some(pkt.id) {
                                            None
                                        } else {
                                            Some(pkt.id)
                                        };
                                }
                                ui.label(
                                    RichText::new(&pkt.payload_preview)
                                        .size(11.5)
                                        .color(p.text_secondary),
                                );
                            });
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
                            .size(11.5)
                            .color(p.text_disabled),
                    );
                    ui.label(
                        RichText::new(format!("@{:06}ms", record.event.timestamp_ms()))
                            .family(egui::FontFamily::Monospace)
                            .size(11.5)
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
                    let chip_color = match kind_st {
                        Status::Ok => p.ok,
                        Status::Err => p.err,
                        Status::Accent => p.accent,
                        Status::Warn => p.warn,
                        Status::Neutral => p.text_disabled,
                    };
                    Frame::new()
                        .fill(p.transparent)
                        .stroke(Stroke::new(1.0, chip_color))
                        .corner_radius(4)
                        .inner_margin(egui::Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.label(RichText::new(kind_name).size(10.5).color(chip_color));
                        });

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
                        SimulationEvent::TimeoutTriggered { attempt, .. } => {
                            format!("ACK timeout (attempt #{attempt})")
                        }
                        _ => String::new(),
                    };
                    if !detail.is_empty() {
                        ui.label(RichText::new(detail).size(11.5).color(p.text_secondary));
                    }
                });
            }
        });
    }

    fn diagnostics_tab(ui: &mut Ui, p: crate::theme::Palette, diagnostics: &[DiagnosticEntry]) {
        if diagnostics.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(18.0);
                ui.label(
                    RichText::new("No active errors or warnings detected.")
                        .size(12.5)
                        .color(p.ok),
                );
            });
            return;
        }
        ScrollArea::vertical().show(ui, |ui| {
            for diag in diagnostics {
                ui.horizontal_wrapped(|ui| {
                    let st = match diag.severity {
                        DiagnosticSeverity::Info => Status::Neutral,
                        DiagnosticSeverity::Warn => Status::Warn,
                        DiagnosticSeverity::Error => Status::Err,
                    };
                    status_pill(ui, &diag.category, st);
                    ui.label(
                        RichText::new(&diag.message)
                            .size(12.0)
                            .color(p.text_primary),
                    );
                    ui.label(
                        RichText::new(format!("[{}]", diag.source))
                            .family(egui::FontFamily::Monospace)
                            .size(11.0)
                            .color(p.text_disabled),
                    );
                });
                ui.add_space(3.0);
            }
        });
    }

    fn link_metrics_tab(
        ui: &mut Ui,
        p: crate::theme::Palette,
        topology: &NetworkTopology,
        link_analytics: &LinkAnalyticsSnapshot,
        is_simulation_mode: bool,
        actions: &mut BottomPanelActions,
    ) {
        if link_analytics.directional.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(18.0);
                ui.label(
                    RichText::new("No directional link traffic observed yet.")
                        .size(12.5)
                        .color(p.text_secondary),
                );
            });
            return;
        }

        TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::exact(150.0)) // Link
            .column(Column::exact(96.0)) // State
            .column(Column::exact(84.0)) // Provenance
            .column(Column::exact(82.0)) // TX/RX
            .column(Column::exact(70.0)) // PDR
            .column(Column::exact(84.0)) // Avg RSSI
            .column(Column::exact(76.0)) // Avg SNR
            .column(Column::remainder()) // Avg Latency
            .header(24.0, |mut h| {
                for label in &[
                    "Direction",
                    "Quality",
                    "Provenance",
                    "TX / RX",
                    "PDR (%)",
                    "RSSI (dBm)",
                    "SNR (dB)",
                    "Latency (ms)",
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
                for (lid, m) in &link_analytics.directional {
                    let src_name = topology
                        .get_node(lid.source)
                        .map(|n| n.name.as_str())
                        .unwrap_or("?");
                    let dst_name = topology
                        .get_node(lid.destination)
                        .map(|n| n.name.as_str())
                        .unwrap_or("?");
                    body.row(24.0, |mut row| {
                        row.col(|ui| {
                            if ui
                                .selectable_label(false, format!("{src_name} -> {dst_name}"))
                                .clicked()
                            {
                                actions.selected_link = Some(*lid);
                            }
                        });
                        row.col(|ui| {
                            let st = match m.quality_status {
                                LinkQualityStatus::Good => Status::Ok,
                                LinkQualityStatus::Degraded => Status::Warn,
                                LinkQualityStatus::Poor => Status::Err,
                                LinkQualityStatus::Inactive | LinkQualityStatus::Unknown => {
                                    Status::Neutral
                                }
                            };
                            status_pill(ui, m.quality_status.label(), st);
                        });
                        row.col(|ui| {
                            let prov =
                                m.source
                                    .map(|s| s.as_str())
                                    .unwrap_or(if is_simulation_mode {
                                        "Simulation"
                                    } else {
                                        "Unknown"
                                    });
                            ui.label(RichText::new(prov).size(11.5).color(p.text_secondary));
                        });
                        row.col(|ui| {
                            ui.label(
                                RichText::new(format!("{} / {}", m.tx_count, m.rx_count))
                                    .family(egui::FontFamily::Monospace)
                                    .size(11.5),
                            );
                        });
                        row.col(|ui| {
                            let v = m
                                .pdr_pct
                                .map(|pdr| format!("{pdr:.1}%"))
                                .unwrap_or_else(|| "Not measured".to_string());
                            ui.label(
                                RichText::new(v)
                                    .family(egui::FontFamily::Monospace)
                                    .size(11.5),
                            );
                        });
                        row.col(|ui| {
                            let v = m
                                .avg_rssi_dbm
                                .map(|r| format!("{r:.1} dBm"))
                                .unwrap_or_else(|| "Not measured".to_string());
                            ui.label(
                                RichText::new(v)
                                    .family(egui::FontFamily::Monospace)
                                    .size(11.5),
                            );
                        });
                        row.col(|ui| {
                            let v = m
                                .avg_snr_db
                                .map(|s| format!("{s:+.1} dB"))
                                .unwrap_or_else(|| "Not measured".to_string());
                            ui.label(
                                RichText::new(v)
                                    .family(egui::FontFamily::Monospace)
                                    .size(11.5),
                            );
                        });
                        row.col(|ui| {
                            let v = m
                                .avg_latency_ms
                                .map(|l| format!("{l:.1} ms"))
                                .unwrap_or_else(|| "—".to_string());
                            ui.label(
                                RichText::new(v)
                                    .family(egui::FontFamily::Monospace)
                                    .size(11.5),
                            );
                        });
                    });
                }
            });
    }
}
