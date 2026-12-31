// RightInspector — adaptive Gateway, EndNode, Relay, Link, and Packet inspector
// Strictly respects DataSource mode separation and explicit Missing/Not-Measured metric states.

use crate::components::{HexViewer, SignalMeter};
use crate::theme::Theme;
use crate::widgets::{card, secondary_button, section_header, status_pill, Status};
use egui::RichText;
use radwio_analytics::{
    DirectionalLinkMetrics, LinkAnalyticsSnapshot, LinkQualityStatus, NodeSignalSummary,
};
use radwio_domain::prelude::*;
use radwio_hardware::WioE5DeviceInfo;

const INSPECTOR_CONTROL_WIDTH: f32 = 118.0;

#[derive(Debug, Default)]
pub struct InspectorActions {
    pub node_mutated: bool,
    pub remove_link: Option<LinkId>,
    pub inspect_packet: Option<PacketId>,
    pub toggle_link_active: Option<LinkId>,
}

pub struct RightInspector;

impl RightInspector {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut egui::Ui,
        topology: &mut NetworkTopology,
        selected_node_id: Option<NodeId>,
        selected_link_id: Option<LinkId>,
        selected_packet: Option<&Packet>,
        link_analytics: &LinkAnalyticsSnapshot,
        is_simulation_mode: bool,
        device_info: &WioE5DeviceInfo,
        secondary_device_info: &WioE5DeviceInfo,
    ) -> InspectorActions {
        let mut actions = InspectorActions::default();
        let p = Theme::p();

        let badge_info = if let Some(nid) = selected_node_id {
            topology.get_node(nid).map(|n| match n.role {
                NodeRole::Gateway => ("Gateway", Status::Accent),
                NodeRole::Relay => ("Relay", Status::Accent),
                NodeRole::EndNode => ("End Node", Status::Ok),
                NodeRole::Unknown => ("Unknown", Status::Neutral),
            })
        } else if selected_link_id.is_some() {
            Some(("Link", Status::Accent))
        } else if selected_packet.is_some() {
            Some(("Packet", Status::Neutral))
        } else {
            None
        };

        ui.vertical(|ui| {
            ui.add_space(4.0);

            // Header row (explicitly right-aligned badge so it never overflows the panel edge)
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("INSPECTOR")
                        .size(11.0)
                        .strong()
                        .color(p.text_disabled),
                );
                if let Some((lbl, st)) = badge_info {
                    let row_right = ui.max_rect().right();
                    let font = egui::FontId::proportional(12.0);
                    let (bg, fg, border) = match st {
                        Status::Ok => (p.status_ok_bg, p.ok, p.status_ok_border),
                        Status::Warn => (p.status_warn_bg, p.warn, p.status_warn_border),
                        Status::Err => (p.status_err_bg, p.danger, p.status_err_border),
                        Status::Accent => (p.status_accent_bg, p.accent, p.status_accent_border),
                        Status::Neutral => (p.bg_raised, p.text_secondary, p.border_subtle),
                    };
                    let galley = ui.painter().layout_no_wrap(lbl.to_string(), font, fg);
                    let pad = egui::vec2(8.0, 2.0);
                    let pill_size = galley.size() + pad * 2.0;
                    let cy = ui.cursor().top() + ui.spacing().interact_size.y * 0.5;
                    let pill_rect = egui::Rect::from_min_size(
                        egui::pos2(
                            (row_right - pill_size.x).max(ui.cursor().left()),
                            cy - pill_size.y * 0.5,
                        ),
                        pill_size,
                    );
                    ui.painter().rect_filled(pill_rect, 4.0, bg);
                    ui.painter().rect_stroke(
                        pill_rect,
                        4.0,
                        egui::Stroke::new(0.75, border),
                        egui::StrokeKind::Inside,
                    );
                    ui.painter().galley(pill_rect.min + pad, galley, fg);
                }
            });
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(10.0);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::NONE
                        .inner_margin(egui::Margin {
                            left: 0,
                            right: 10,
                            top: 2,
                            bottom: 14,
                        })
                        .show(ui, |ui| {
                            if let Some(nid) = selected_node_id {
                                let connected_count = topology
                                    .links
                                    .iter()
                                    .filter(|l| l.source == nid || l.destination == nid)
                                    .count();
                                let upstream: Vec<String> = topology
                                    .links
                                    .iter()
                                    .filter(|l| l.source == nid)
                                    .filter_map(|l| topology.get_node(l.destination))
                                    .map(|n| n.name.clone())
                                    .collect();
                                let downstream: Vec<String> = topology
                                    .links
                                    .iter()
                                    .filter(|l| l.destination == nid)
                                    .filter_map(|l| topology.get_node(l.source))
                                    .map(|n| n.name.clone())
                                    .collect();
                                let signal = link_analytics.per_node_signal.get(&nid).cloned();

                                if let Some(node) = topology.get_node_mut(nid) {
                                    actions.node_mutated = Self::show_node(
                                        ui,
                                        node,
                                        signal.as_ref(),
                                        connected_count,
                                        &upstream,
                                        &downstream,
                                        is_simulation_mode,
                                        device_info,
                                        secondary_device_info,
                                    );
                                }
                            } else if let Some(lid) = selected_link_id {
                                Self::show_link(ui, topology, lid, link_analytics, &mut actions);
                            } else if let Some(packet) = selected_packet {
                                Self::show_packet(ui, packet);
                            } else {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(60.0);
                                    ui.label(RichText::new("—").size(32.0).color(p.text_disabled));
                                    ui.add_space(12.0);
                                    ui.label(
                                        RichText::new("Nothing selected")
                                            .size(14.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.add_space(6.0);
                                    ui.label(
                                        RichText::new(
                                            "Click a node, link, or packet event to inspect.",
                                        )
                                        .size(12.0)
                                        .color(p.text_secondary),
                                    );
                                });
                            }
                        });
                });
        });

        actions
    }

    fn prop_row(ui: &mut egui::Ui, label: &str, value: &str) {
        let p = Theme::p();
        let avail_w = ui.available_width().max(80.0);
        let lbl_font = egui::FontId::proportional(12.0);
        let val_font = egui::FontId::monospace(12.0);
        let lbl_galley = ui
            .painter()
            .layout_no_wrap(label.to_string(), lbl_font, p.text_secondary);
        let val_galley = ui
            .painter()
            .layout_no_wrap(value.to_string(), val_font, p.text_primary);
        let gap = 12.0;

        if lbl_galley.size().x + gap + val_galley.size().x <= avail_w && !value.contains('\n') {
            let row_h = lbl_galley.size().y.max(val_galley.size().y).max(16.0);
            let (row_rect, resp) =
                ui.allocate_exact_size(egui::vec2(avail_w, row_h), egui::Sense::hover());
            let painter = ui.painter();
            painter.galley(
                egui::pos2(
                    row_rect.left(),
                    row_rect.center().y - lbl_galley.size().y * 0.5,
                ),
                lbl_galley,
                p.text_secondary,
            );
            let val_w = val_galley.size().x;
            painter.galley(
                egui::pos2(
                    (row_rect.right() - val_w).max(row_rect.left()),
                    row_rect.center().y - val_galley.size().y * 0.5,
                ),
                val_galley,
                p.text_primary,
            );
            if value.len() > 24 {
                resp.on_hover_text(value);
            }
        } else {
            ui.vertical(|ui| {
                ui.set_max_width(avail_w);
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(label).size(11.5).color(p.text_secondary));
                ui.add(
                    egui::Label::new(
                        RichText::new(value)
                            .size(11.5)
                            .color(p.text_primary)
                            .family(egui::FontFamily::Monospace),
                    )
                    .wrap(),
                );
            });
        }
    }

    fn control_row<R>(
        ui: &mut egui::Ui,
        label: &str,
        add_control: impl FnOnce(&mut egui::Ui) -> R,
    ) -> R {
        let p = Theme::p();
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(12.5).color(p.text_secondary));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                add_control(ui)
            })
            .inner
        })
        .inner
    }

    fn fmt_opt_f32(val: Option<f32>, suffix: &str) -> String {
        val.map(|v| format!("{v:.1}{suffix}"))
            .unwrap_or_else(|| "Not measured".to_string())
    }

    fn fmt_opt_f64(val: Option<f64>, suffix: &str) -> String {
        val.map(|v| format!("{v:.1}{suffix}"))
            .unwrap_or_else(|| "Not measured".to_string())
    }

    #[allow(clippy::too_many_arguments)]
    fn show_node(
        ui: &mut egui::Ui,
        node: &mut Node,
        signal: Option<&NodeSignalSummary>,
        connected_links: usize,
        upstream: &[String],
        downstream: &[String],
        is_simulation_mode: bool,
        device_info: &WioE5DeviceInfo,
        secondary_device_info: &WioE5DeviceInfo,
    ) -> bool {
        let mut changed = false;
        let p = Theme::p();

        // Title + Status pill
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(&node.name)
                    .size(16.0)
                    .strong()
                    .color(p.text_primary),
            );
            let (text, st) = match node.status {
                NodeStatus::Active => ("Active", Status::Ok),
                NodeStatus::Sleeping => ("Sleeping", Status::Warn),
                NodeStatus::Offline => ("Offline", Status::Err),
            };
            status_pill(ui, text, st);
        });
        ui.add_space(3.0);
        ui.label(
            RichText::new(format!(
                "ID: Node-{}  •  {}  •  {}",
                node.id.0,
                node.role.label(),
                if is_simulation_mode {
                    "Simulated"
                } else {
                    "Hardware Topology"
                }
            ))
            .size(11.5)
            .color(p.text_secondary),
        );
        ui.add_space(12.0);

        // 1. Primary Telemetry & Status Card (immediately visible above the fold)
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 7.0;
            section_header(
                ui,
                "",
                if is_simulation_mode {
                    "Signal & Status"
                } else {
                    "Hardware & Signal"
                },
                None,
            );

            if is_simulation_mode {
                Self::control_row(ui, "State", |ui| {
                    egui::ComboBox::from_id_salt("node_status_cb")
                        .width(INSPECTOR_CONTROL_WIDTH)
                        .selected_text(format!("{:?}", node.status))
                        .show_ui(ui, |ui| {
                            changed |= ui
                                .selectable_value(&mut node.status, NodeStatus::Active, "Active")
                                .changed();
                            changed |= ui
                                .selectable_value(
                                    &mut node.status,
                                    NodeStatus::Sleeping,
                                    "Sleeping",
                                )
                                .changed();
                            changed |= ui
                                .selectable_value(&mut node.status, NodeStatus::Offline, "Offline")
                                .changed();
                        });
                });
            } else if let Some(hb) = &node.hardware_binding {
                let matching_hw_info = if device_info.port.as_deref() == Some(hb.port_path.as_str())
                {
                    Some(device_info)
                } else if secondary_device_info.port.as_deref() == Some(hb.port_path.as_str()) {
                    Some(secondary_device_info)
                } else {
                    None
                };
                let conn_lbl = matching_hw_info
                    .map(|i| i.connection_state.label())
                    .unwrap_or_else(|| {
                        if hb.connection_state_label.is_empty() {
                            "Disconnected"
                        } else {
                            hb.connection_state_label.as_str()
                        }
                    });
                Self::prop_row(ui, "Model", &hb.profile_label);
                Self::prop_row(
                    ui,
                    "Port / State",
                    &format!("{} ({})", hb.port_path, conn_lbl),
                );
                let fw = matching_hw_info
                    .and_then(|i| i.firmware.as_deref())
                    .or(hb.firmware.as_deref())
                    .unwrap_or("Not retrieved");
                Self::prop_row(ui, "Firmware", fw);
                let mode = matching_hw_info
                    .and_then(|i| i.mode.as_deref())
                    .or(hb.operating_mode.as_deref())
                    .unwrap_or("Unknown");
                let band = matching_hw_info
                    .and_then(|i| i.region.as_deref())
                    .or(hb.regional_band.as_deref())
                    .unwrap_or("Unspecified");
                Self::prop_row(ui, "Mode / Band", &format!("{mode} · {band}"));
                Self::prop_row(
                    ui,
                    "Capabilities",
                    if hb.capabilities_summary.is_empty() {
                        "Query AT+TEST=?"
                    } else {
                        &hb.capabilities_summary
                    },
                );
                if let Some(ref act) = hb.last_activity_label {
                    Self::prop_row(ui, "Last Activity", act);
                }
                Self::prop_row(
                    ui,
                    "Battery / V",
                    &hb.battery_mv
                        .map(|mv| format!("{:.2} V", mv as f32 / 1000.0))
                        .unwrap_or_else(|| "Unsupported".to_string()),
                );
            } else {
                Self::prop_row(ui, "Device Binding", "Unbound (Virtual)");
                Self::prop_row(ui, "Firmware", "Not retrieved");
            }

            Self::prop_row(
                ui,
                "Tx / Rx Pkts",
                &format!("{} / {}", node.packets_sent, node.packets_received),
            );
            Self::prop_row(
                ui,
                "Last Seen",
                &signal
                    .and_then(|s| s.last_seen_ms)
                    .map(crate::widgets::format_timestamp_ms)
                    .unwrap_or_else(|| "Not measured".to_string()),
            );
            Self::prop_row(
                ui,
                "RSSI (Avg)",
                &Self::fmt_opt_f32(signal.and_then(|s| s.avg_rssi_dbm), " dBm"),
            );
            Self::prop_row(
                ui,
                "SNR (Avg)",
                &Self::fmt_opt_f32(signal.and_then(|s| s.avg_snr_db), " dB"),
            );
            Self::prop_row(
                ui,
                "PDR / Loss",
                &match (
                    signal.and_then(|s| s.pdr_pct),
                    signal.and_then(|s| s.loss_pct),
                ) {
                    (Some(pdr), Some(loss)) => format!("{pdr:.1}% / {loss:.1}%"),
                    _ => "Not measured".to_string(),
                },
            );
        });

        ui.add_space(10.0);

        // 2. Role-Specific Cards
        match node.role {
            NodeRole::Gateway => {
                card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 7.0;
                    section_header(ui, "", "Gateway Links", None);
                    Self::prop_row(ui, "Logical Links", &format!("{connected_links}"));
                });
                ui.add_space(10.0);
            }
            NodeRole::Relay => {
                card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 7.0;
                    section_header(ui, "", "Relay & Forwarding", None);
                    Self::prop_row(
                        ui,
                        "Upstream",
                        &if upstream.is_empty() {
                            "None".to_string()
                        } else {
                            upstream.join(", ")
                        },
                    );
                    Self::prop_row(
                        ui,
                        "Downstream",
                        &if downstream.is_empty() {
                            "None".to_string()
                        } else {
                            downstream.join(", ")
                        },
                    );
                    if is_simulation_mode {
                        let fwd_cnt = signal.map(|s| s.forwarded_count).unwrap_or(0);
                        Self::prop_row(ui, "Forwarded Pkts", &format!("{fwd_cnt}"));
                        Self::prop_row(ui, "Routing Model", "Simulated BFS Mesh");
                    } else {
                        Self::prop_row(ui, "Forwarded Pkts", "Unsupported");
                        ui.label(
                            RichText::new(
                                "Stock Wio-E5 AT+TEST firmware does not expose autonomous mesh forwarding.",
                            )
                            .size(10.5)
                            .color(p.warn),
                        );
                    }
                });
                ui.add_space(10.0);
            }
            NodeRole::EndNode | NodeRole::Unknown => {
                // Simulation-only Traffic Profile MUST NOT appear in Hardware Mode!
                if is_simulation_mode && node.role == NodeRole::EndNode {
                    card(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 7.0;
                        section_header(ui, "", "Traffic Profile (Simulated)", None);
                        changed |= Self::control_row(ui, "Interval (s)", |ui| {
                            ui.add_sized(
                                [INSPECTOR_CONTROL_WIDTH, 24.0],
                                egui::DragValue::new(&mut node.tx_interval_secs)
                                    .speed(0.1)
                                    .range(0.5..=60.0),
                            )
                            .changed()
                        });
                        changed |= Self::control_row(ui, "Jitter (s)", |ui| {
                            ui.add_sized(
                                [INSPECTOR_CONTROL_WIDTH, 24.0],
                                egui::DragValue::new(&mut node.tx_jitter_secs)
                                    .speed(0.05)
                                    .range(0.0..=5.0),
                            )
                            .changed()
                        });
                        changed |= Self::control_row(ui, "Payload (B)", |ui| {
                            ui.add_sized(
                                [INSPECTOR_CONTROL_WIDTH, 24.0],
                                egui::DragValue::new(&mut node.payload_size_bytes)
                                    .range(8..=222)
                                    .suffix(" B"),
                            )
                            .changed()
                        });
                        changed |= Self::control_row(ui, "Repeated TX", |ui| {
                            ui.checkbox(&mut node.repeated_tx_enabled, "").changed()
                        });

                        let mut loss_pct = (node.packet_loss_rate * 100.0).round() as u32;
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Sim Packet Loss")
                                    .size(12.5)
                                    .color(p.text_secondary),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(format!("{loss_pct}%"))
                                            .size(12.5)
                                            .strong()
                                            .color(p.text_primary)
                                            .family(egui::FontFamily::Monospace),
                                    );
                                },
                            );
                        });
                        let slider_w = (ui.available_width() - 4.0).max(120.0);
                        ui.spacing_mut().slider_width = slider_w;
                        if ui
                            .add(egui::Slider::new(&mut loss_pct, 0..=100).show_value(false))
                            .changed()
                        {
                            node.packet_loss_rate = (loss_pct as f64) / 100.0;
                            changed = true;
                        }
                    });
                    ui.add_space(10.0);
                }
            }
        }

        // 3. Radio Parameters Card
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 7.0;
            section_header(
                ui,
                "",
                "Radio Parameters",
                if is_simulation_mode {
                    None
                } else {
                    Some("Reference configuration (use Hardware view to send AT config)")
                },
            );
            Self::control_row(ui, "Spreading Factor", |ui| {
                egui::ComboBox::from_id_salt("node_sf_cb")
                    .width(INSPECTOR_CONTROL_WIDTH)
                    .selected_text(format!("SF{}", node.radio_config.spreading_factor.value()))
                    .show_ui(ui, |ui| {
                        for &sf in SpreadingFactor::all() {
                            changed |= ui
                                .selectable_value(
                                    &mut node.radio_config.spreading_factor,
                                    sf,
                                    format!("SF{}", sf.value()),
                                )
                                .changed();
                        }
                    });
            });
            Self::control_row(ui, "Bandwidth", |ui| {
                egui::ComboBox::from_id_salt("node_bw_cb")
                    .width(INSPECTOR_CONTROL_WIDTH)
                    .selected_text(format!("{} kHz", node.radio_config.bandwidth.in_khz()))
                    .show_ui(ui, |ui| {
                        for &bw in Bandwidth::all() {
                            changed |= ui
                                .selectable_value(
                                    &mut node.radio_config.bandwidth,
                                    bw,
                                    format!("{} kHz", bw.in_khz()),
                                )
                                .changed();
                        }
                    });
            });
            Self::control_row(ui, "Coding Rate", |ui| {
                egui::ComboBox::from_id_salt("node_cr_cb")
                    .width(INSPECTOR_CONTROL_WIDTH)
                    .selected_text(format!("4/{}", node.radio_config.coding_rate.denominator()))
                    .show_ui(ui, |ui| {
                        for &cr in CodingRate::all() {
                            changed |= ui
                                .selectable_value(
                                    &mut node.radio_config.coding_rate,
                                    cr,
                                    format!("4/{}", cr.denominator()),
                                )
                                .changed();
                        }
                    });
            });
            changed |= Self::control_row(ui, "Tx Power", |ui| {
                ui.add_sized(
                    [INSPECTOR_CONTROL_WIDTH, 24.0],
                    egui::DragValue::new(&mut node.tx_power_dbm)
                        .range(2..=22)
                        .suffix(" dBm"),
                )
                .changed()
            });
            Self::prop_row(
                ui,
                "ToA (Payload)",
                &format!(
                    "{:.1} ms",
                    node.radio_config
                        .calculate_time_on_air_ms(node.payload_size_bytes.max(1))
                ),
            );
        });

        ui.add_space(10.0);

        // 4. Identity & Notes Card (Editable Name, Group, Notes — without mutating physical hardware)
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 7.0;
            section_header(ui, "", "Identity & Notes", None);
            changed |= Self::control_row(ui, "Name", |ui| {
                ui.add_sized(
                    [INSPECTOR_CONTROL_WIDTH + 16.0, 24.0],
                    egui::TextEdit::singleline(&mut node.name),
                )
                .changed()
            });
            changed |= Self::control_row(ui, "Group", |ui| {
                ui.add_sized(
                    [INSPECTOR_CONTROL_WIDTH + 16.0, 24.0],
                    egui::TextEdit::singleline(&mut node.group).hint_text("Optional group"),
                )
                .changed()
            });
            if !is_simulation_mode {
                Self::prop_row(ui, "Logical Role", node.role.label());
            }
            Self::prop_row(
                ui,
                "Canvas Pos",
                &format!("({:.0}, {:.0}) u", node.position.0, node.position.1),
            );
            ui.label(RichText::new("Notes").size(12.0).color(p.text_secondary));
            changed |= ui
                .add_sized(
                    [ui.available_width(), 44.0],
                    egui::TextEdit::multiline(&mut node.notes).hint_text("Researcher notes..."),
                )
                .changed();
        });

        changed
    }

    fn show_link(
        ui: &mut egui::Ui,
        topology: &NetworkTopology,
        link_id: LinkId,
        link_analytics: &LinkAnalyticsSnapshot,
        actions: &mut InspectorActions,
    ) {
        let p = Theme::p();
        let src_name = topology
            .get_node(link_id.source)
            .map(|n| n.name.clone())
            .unwrap_or_else(|| link_id.source.to_string());
        let dst_name = topology
            .get_node(link_id.destination)
            .map(|n| n.name.clone())
            .unwrap_or_else(|| link_id.destination.to_string());
        let link = topology.get_link(link_id);
        let reverse_id = link_id.reversed();
        let has_reverse = topology.get_link(reverse_id).is_some()
            || link_analytics.directional.contains_key(&reverse_id);

        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("{} -> {}", src_name, dst_name))
                    .size(15.0)
                    .strong()
                    .color(p.text_primary),
            );
            if let Some(l) = link {
                status_pill(ui, l.relationship.label(), Status::Accent);
                status_pill(
                    ui,
                    if l.active { "Active" } else { "Inactive" },
                    if l.active {
                        Status::Ok
                    } else {
                        Status::Neutral
                    },
                );
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(
                "Bidirectional directions are tracked independently — A->B never proves B->A.",
            )
            .size(11.0)
            .color(p.text_secondary),
        );
        ui.add_space(10.0);

        ui.horizontal(|ui| {
            if secondary_button(ui, "Toggle Active").clicked() {
                actions.toggle_link_active = Some(link_id);
            }
            if secondary_button(ui, "Remove Link").clicked() {
                actions.remove_link = Some(link_id);
            }
        });
        ui.add_space(10.0);

        Self::show_direction_card(
            ui,
            &format!("Forward ({} -> {})", src_name, dst_name),
            link_analytics.directional.get(&link_id),
            actions,
        );

        ui.add_space(12.0);

        if has_reverse {
            Self::show_direction_card(
                ui,
                &format!("Reverse ({} -> {})", dst_name, src_name),
                link_analytics.directional.get(&reverse_id),
                actions,
            );
        } else {
            card(ui, |ui| {
                ui.set_width(ui.available_width());
                section_header(
                    ui,
                    "",
                    &format!("Reverse ({} -> {})", dst_name, src_name),
                    None,
                );
                ui.label(
                    RichText::new("No reverse link packets measured.")
                        .size(12.0)
                        .color(p.text_secondary),
                );
            });
        }
    }

    fn show_direction_card(
        ui: &mut egui::Ui,
        title: &str,
        metrics: Option<&DirectionalLinkMetrics>,
        actions: &mut InspectorActions,
    ) {
        let p = Theme::p();
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 7.0;
            section_header(ui, "", title, None);

            let Some(m) = metrics else {
                Self::prop_row(ui, "Link State", "Unknown");
                Self::prop_row(ui, "RSSI", "Not measured");
                Self::prop_row(ui, "SNR", "Not measured");
                Self::prop_row(ui, "PDR", "Not measured");
                return;
            };

            let st_label = if m.is_stale {
                format!("{} (Stale)", m.quality_status.label())
            } else {
                m.quality_status.label().to_string()
            };
            let st_kind = match m.quality_status {
                LinkQualityStatus::Good => Status::Ok,
                LinkQualityStatus::Degraded => Status::Warn,
                LinkQualityStatus::Poor => Status::Err,
                LinkQualityStatus::Inactive | LinkQualityStatus::Unknown => Status::Neutral,
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new("Quality").size(12.5).color(p.text_secondary));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    status_pill(ui, &st_label, st_kind);
                });
            });
            Self::prop_row(
                ui,
                "Provenance",
                m.source.map(|s| s.as_str()).unwrap_or("Unknown"),
            );
            Self::prop_row(
                ui,
                "Packet Count",
                &format!("{} TX / {} RX", m.tx_count, m.rx_count),
            );
            Self::prop_row(ui, "PDR", &Self::fmt_opt_f64(m.pdr_pct, "%"));
            Self::prop_row(
                ui,
                "Packet Loss",
                &Self::fmt_opt_f64(m.packet_loss_pct, "%"),
            );
            Self::prop_row(ui, "Avg RSSI", &Self::fmt_opt_f32(m.avg_rssi_dbm, " dBm"));
            Self::prop_row(ui, "Avg SNR", &Self::fmt_opt_f32(m.avg_snr_db, " dB"));
            Self::prop_row(
                ui,
                "Avg Latency",
                &Self::fmt_opt_f64(m.avg_latency_ms, " ms"),
            );
            Self::prop_row(
                ui,
                "Last Seen",
                &m.last_seen_ms
                    .map(crate::widgets::format_timestamp_ms)
                    .unwrap_or_else(|| "Not measured".to_string()),
            );

            if let Some(pid) = m.last_packet_id {
                Self::control_row(ui, "Last Packet", |ui| {
                    if ui.small_button(format!("{pid}")).clicked() {
                        actions.inspect_packet = Some(pid);
                    }
                });
            }
        });
    }

    fn show_packet(ui: &mut egui::Ui, packet: &Packet) {
        let p = Theme::p();

        // Packet header
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("Packet {}", packet.id))
                    .size(15.0)
                    .strong()
                    .color(p.text_primary)
                    .family(egui::FontFamily::Monospace),
            );
            let (text, st) = match packet.status {
                PacketStatus::Delivered => ("Delivered", Status::Ok),
                PacketStatus::Lost => ("Lost", Status::Err),
                PacketStatus::Transmitting => ("In Flight", Status::Accent),
                PacketStatus::Collided => ("Collided", Status::Warn),
                PacketStatus::Created => ("Created", Status::Neutral),
            };
            status_pill(ui, text, st);
        });
        ui.add_space(14.0);

        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            section_header(ui, "", "Packet Details", None);
            Self::prop_row(ui, "Provenance", packet.source.as_str());
            Self::prop_row(ui, "Source", &format!("{}", packet.header.source_id));
            Self::prop_row(ui, "Dest", &format!("{}", packet.header.destination_id));
            Self::prop_row(ui, "Seq", &format!("#{:03}", packet.header.sequence_number));
            Self::prop_row(
                ui,
                "SF",
                &format!("SF{}", packet.header.spreading_factor.value()),
            );
            Self::prop_row(ui, "ToA", &format!("{:.2} ms", packet.header.airtime_ms));
            Self::prop_row(ui, "Created", &format!("{} ms", packet.created_at_ms));
            if let Some(comp) = packet.completed_at_ms {
                Self::prop_row(ui, "Completed", &format!("{} ms", comp));
                if let Some(start) = packet.transmission_start_ms {
                    Self::prop_row(ui, "Latency", &format!("{} ms", comp.saturating_sub(start)));
                }
            }
            Self::control_row(ui, "Signal", |ui| {
                SignalMeter::show(ui, packet.rssi_dbm, packet.snr_db);
            });
        });

        ui.add_space(12.0);
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;
            section_header(ui, "", "Payload", None);
            HexViewer::show(ui, &packet.payload);
        });
    }
}
