use crate::icons::{self, Icons};
use crate::theme::Theme;
use crate::widgets::card::dashboard_card;
use crate::widgets::{status_chip, Status};
use egui::{Align2, CursorIcon, FontId, Pos2, Sense, Stroke, Ui, Vec2};
use radwio_domain::prelude::*;
use radwio_hardware::{SerialPortInfo, WioE5DeviceInfo};
use std::collections::HashMap;

pub struct TopologyCanvasWidget;

impl TopologyCanvasWidget {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        topology: &NetworkTopology,
        active_transmissions: &HashMap<PacketId, Packet>,
        virtual_time_ms: u64,
        is_simulation_mode: bool,
        hardware_connected: bool,
        secondary_hardware_connected: bool,
        device_info: &WioE5DeviceInfo,
        secondary_device_info: &WioE5DeviceInfo,
        discovered_ports: &[SerialPortInfo],
        card_height: f32,
        on_expand: &mut bool,
    ) {
        let p = Theme::p();
        let title = if is_simulation_mode {
            "Network Topology"
        } else {
            "Hardware Interface"
        };

        let remote_count = if !is_simulation_mode {
            topology
                .nodes
                .values()
                .filter(|n| {
                    n.hardware_binding
                        .as_ref()
                        .is_some_and(|hb| hb.port_path.starts_with("Remote RF"))
                })
                .count()
        } else {
            0
        };
        let (badge_status, badge_text) = if is_simulation_mode {
            if active_transmissions.is_empty() {
                (Status::Neutral, "Idle")
            } else {
                (Status::Accent, "Active TX")
            }
        } else if remote_count > 0 {
            let local_cnt =
                usize::from(hardware_connected) + usize::from(secondary_hardware_connected);
            if local_cnt > 0 {
                (Status::Ok, "Local + Remote")
            } else {
                (Status::Accent, "Remote Peer")
            }
        } else if hardware_connected && secondary_hardware_connected {
            (Status::Ok, "2 Connected")
        } else if discovered_ports.len() >= 2 {
            (Status::Accent, "2 Detected")
        } else if hardware_connected || secondary_hardware_connected {
            (Status::Ok, "1 Connected")
        } else {
            (Status::Neutral, "Offline")
        };

        let mut right_slot = |ui: &mut Ui| {
            let (exp_rect, exp_resp) =
                ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::click());
            let exp_resp = exp_resp.on_hover_cursor(CursorIcon::PointingHand);
            Icons::draw_expand(
                ui.painter(),
                exp_rect.center(),
                icons::SIZE_SM,
                if exp_resp.hovered() {
                    p.text_primary
                } else {
                    p.text_secondary
                },
            );
            if exp_resp
                .on_hover_text("Open full Topology Editor")
                .clicked()
            {
                *on_expand = true;
            }
            status_chip(ui, badge_text, badge_status);
        };

        dashboard_card(ui, title, card_height, Some(&mut right_slot), |ui| {
            let canvas_h = ui.available_height().max(150.0);
            let (response, painter) = ui.allocate_painter(
                Vec2::new(ui.available_width().max(80.0), canvas_h),
                Sense::hover(),
            );
            let to_screen = response.rect;
            let painter = painter.with_clip_rect(to_screen);

            painter.rect_filled(to_screen, 6.0, p.bg_base);
            painter.rect_stroke(
                to_screen,
                6.0,
                Stroke::new(1.0, p.border_subtle),
                egui::StrokeKind::Inside,
            );

            let center = to_screen.center();

            // Subtle concentric visual guide rings (no unexplained multiplier labels to collide with nodes).
            let max_ring_r = (to_screen.width().min(to_screen.height()) * 0.42).max(24.0);
            for frac in [0.36_f32, 0.68, 1.0] {
                painter.circle_stroke(center, max_ring_r * frac, Stroke::new(1.0, p.border_subtle));
            }

            if !is_simulation_mode {
                let has_multi_topo = topology.nodes.len() >= 2;
                let dual_mode = has_multi_topo
                    || discovered_ports.len() >= 2
                    || (hardware_connected && secondary_hardware_connected)
                    || secondary_hardware_connected;
                if dual_mode {
                    let spread = (to_screen.width() * 0.25).min(78.0);
                    let left_pos = Pos2::new(center.x - spread, center.y - 10.0);
                    let right_pos = Pos2::new(center.x + spread, center.y - 10.0);

                    if has_multi_topo {
                        let nodes_vec: Vec<&Node> = topology.nodes.values().take(2).collect();
                        let n1 = nodes_vec[0];
                        let n2 = nodes_vec[1];
                        let has_observed_link = topology
                            .links
                            .iter()
                            .any(|l| l.relationship == LinkRelationship::Observed && l.active);
                        let link_col = if has_observed_link
                            || (hardware_connected && secondary_hardware_connected)
                        {
                            p.ok
                        } else {
                            p.border_bright
                        };
                        painter.line_segment([left_pos, right_pos], Stroke::new(1.6, link_col));

                        let draw_topo_hw_node = |pos: Pos2, n: &Node| {
                            let is_remote = n
                                .hardware_binding
                                .as_ref()
                                .is_some_and(|hb| hb.port_path.starts_with("Remote RF"));
                            let observed = n
                                .hardware_binding
                                .as_ref()
                                .is_some_and(|hb| hb.link_observed);
                            let active = n.status == NodeStatus::Active;
                            let ring_col = if observed {
                                p.ok
                            } else if active {
                                p.accent
                            } else {
                                p.border_bright
                            };
                            let node_col = if active || observed {
                                p.text_primary
                            } else {
                                p.text_secondary
                            };
                            painter.circle_stroke(pos, 20.0, Stroke::new(1.8, ring_col));
                            painter.circle_filled(pos, 17.5, p.bg_raised);
                            Icons::draw_antenna(&painter, pos, 16.0, node_col);
                            painter.text(
                                Pos2::new(pos.x, pos.y + 24.0),
                                Align2::CENTER_TOP,
                                &n.name,
                                FontId::proportional(11.0),
                                p.text_primary,
                            );
                            let origin_lbl = if is_remote {
                                "Remote RF".to_string()
                            } else {
                                n.hardware_binding
                                    .as_ref()
                                    .map(|hb| hb.port_path.clone())
                                    .unwrap_or_else(|| "Local USB".to_string())
                            };
                            painter.text(
                                Pos2::new(pos.x, pos.y + 37.0),
                                Align2::CENTER_TOP,
                                &origin_lbl,
                                FontId::monospace(10.0),
                                p.text_secondary,
                            );
                            let raw_sub = n
                                .hardware_binding
                                .as_ref()
                                .map(|hb| hb.connection_state_label.as_str())
                                .unwrap_or(if active { "Connected" } else { "Available" });
                            let short_sub = if raw_sub.starts_with("RF Ready") {
                                "RF Ready"
                            } else if raw_sub.starts_with("Observed") {
                                "Observed"
                            } else if raw_sub.starts_with("Remote Peer") {
                                "Configured"
                            } else if raw_sub.starts_with("Info Retrieved") {
                                "Info OK"
                            } else if raw_sub.starts_with("Device Responding") {
                                "Responding"
                            } else {
                                raw_sub
                            };
                            painter.text(
                                Pos2::new(pos.x, pos.y + 50.0),
                                Align2::CENTER_TOP,
                                short_sub,
                                FontId::proportional(10.0),
                                if observed || (active && !is_remote) {
                                    p.ok
                                } else {
                                    p.text_muted
                                },
                            );
                            let hit = egui::Rect::from_center_size(pos, Vec2::new(110.0, 120.0));
                            ui.interact(
                                hit,
                                ui.id().with(("hw_prev_node", n.id.0)),
                                Sense::hover(),
                            )
                            .on_hover_text(format!("{} — {} ({})", n.name, raw_sub, origin_lbl));
                        };

                        draw_topo_hw_node(left_pos, n1);
                        draw_topo_hw_node(right_pos, n2);
                        return;
                    }

                    let link_col = if hardware_connected && secondary_hardware_connected {
                        p.ok
                    } else {
                        p.border_bright
                    };
                    painter.line_segment([left_pos, right_pos], Stroke::new(1.6, link_col));

                    let port1 = device_info
                        .port
                        .as_deref()
                        .or_else(|| discovered_ports.first().map(|s| s.path.as_str()))
                        .unwrap_or("Wio-Node-1");
                    let port2 = secondary_device_info
                        .port
                        .as_deref()
                        .or_else(|| discovered_ports.get(1).map(|s| s.path.as_str()))
                        .unwrap_or("Wio-Node-2");

                    let draw_hw_node = |pos: Pos2,
                                        connected: bool,
                                        port_label: &str,
                                        info: &WioE5DeviceInfo,
                                        node_title: &str| {
                        let node_col = if connected {
                            p.text_primary
                        } else {
                            p.text_secondary
                        };
                        let ring_col = if connected { p.ok } else { p.border_bright };
                        painter.circle_stroke(pos, 20.0, Stroke::new(1.8, ring_col));
                        painter.circle_filled(pos, 17.5, p.bg_raised);
                        Icons::draw_antenna(&painter, pos, 16.0, node_col);
                        painter.text(
                            Pos2::new(pos.x, pos.y + 24.0),
                            Align2::CENTER_TOP,
                            node_title,
                            FontId::proportional(11.0),
                            p.text_primary,
                        );
                        painter.text(
                            Pos2::new(pos.x, pos.y + 37.0),
                            Align2::CENTER_TOP,
                            port_label,
                            FontId::monospace(10.0),
                            p.text_secondary,
                        );
                        let sub = if let Some(ref addr) = info.dev_addr {
                            format!("DevAddr: {addr}")
                        } else if connected {
                            "Connected".to_string()
                        } else {
                            "Available".to_string()
                        };
                        painter.text(
                            Pos2::new(pos.x, pos.y + 50.0),
                            Align2::CENTER_TOP,
                            sub,
                            FontId::proportional(10.0),
                            if connected { p.ok } else { p.text_muted },
                        );
                    };

                    draw_hw_node(
                        left_pos,
                        hardware_connected,
                        port1,
                        device_info,
                        "Wio-Node-1",
                    );
                    draw_hw_node(
                        right_pos,
                        secondary_hardware_connected,
                        port2,
                        secondary_device_info,
                        "Wio-Node-2",
                    );
                    return;
                }

                let node_col = if hardware_connected {
                    p.text_primary
                } else {
                    p.text_muted
                };
                let ring_col = if hardware_connected { p.ok } else { p.border };
                let icon_pos = Pos2::new(center.x, center.y - 12.0);
                painter.circle_stroke(icon_pos, 22.0, Stroke::new(1.8, ring_col));
                painter.circle_filled(icon_pos, 19.0, p.bg_raised);
                Icons::draw_antenna(&painter, icon_pos, 18.0, node_col);

                let title = if hardware_connected {
                    device_info.port.as_deref().unwrap_or("Wio-E5 USB UART")
                } else {
                    "No Wio-E5 Attached"
                };
                painter.text(
                    Pos2::new(center.x, icon_pos.y + 28.0),
                    Align2::CENTER_TOP,
                    title,
                    FontId::proportional(11.5),
                    p.text_primary,
                );
                let sub = if let Some(ref addr) = device_info.dev_addr {
                    format!("DevAddr: {addr}")
                } else {
                    "RF link testing requires a second node".to_string()
                };
                painter.text(
                    Pos2::new(center.x, icon_pos.y + 44.0),
                    Align2::CENTER_TOP,
                    sub,
                    FontId::proportional(10.5),
                    p.text_secondary,
                );
                return;
            }

            // Simulation Mode: reserve explicit margins inside the canvas so EVERY node
            // circle and its two-line label fit cleanly without touching the border.
            let coord_logical = topology
                .coordinator()
                .map(|c| c.position)
                .unwrap_or((350.0, 250.0));

            let mut max_dx = 120.0_f32;
            let mut max_dy = 120.0_f32;
            for n in topology.nodes.values() {
                max_dx = max_dx.max((n.position.0 - coord_logical.0).abs());
                max_dy = max_dy.max((n.position.1 - coord_logical.1).abs());
            }

            let pad_x = 76.0_f32.min(to_screen.width() * 0.28);
            let pad_y = 44.0_f32.min(to_screen.height() * 0.24);
            let usable_rx = (to_screen.width() * 0.5 - pad_x).max(20.0);
            let usable_ry = (to_screen.height() * 0.5 - pad_y).max(20.0);
            let scale_x = usable_rx / max_dx;
            let scale_y = usable_ry / max_dy;
            // Keep nodes inside the ellipse AND visually near-circular when room permits.
            let map_pos = |pos: (f32, f32)| -> Pos2 {
                Pos2::new(
                    center.x + (pos.0 - coord_logical.0) * scale_x,
                    center.y + (pos.1 - coord_logical.1) * scale_y,
                )
            };

            let gw_pos = map_pos(coord_logical);

            // Links + in-flight packet pulses
            for link in &topology.links {
                if let (Some(src), Some(dst)) = (
                    topology.get_node(link.source),
                    topology.get_node(link.destination),
                ) {
                    let p_src = map_pos(src.position);
                    let p_dst = map_pos(dst.position);

                    let link_col = if link.active && src.status == NodeStatus::Active {
                        p.border_bright
                    } else {
                        p.border_subtle
                    };
                    painter.line_segment([p_src, p_dst], Stroke::new(1.1, link_col));

                    for pkt in active_transmissions.values() {
                        if pkt.header.source_id == link.source
                            && pkt.header.destination_id == link.destination
                        {
                            if let Some(start) = pkt.transmission_start_ms {
                                let elapsed = virtual_time_ms.saturating_sub(start) as f32;
                                let airtime = pkt.header.airtime_ms.max(1.0) as f32;
                                let t = (elapsed / airtime).clamp(0.0, 1.0);
                                let pulse_pos = Pos2::new(
                                    p_src.x + (p_dst.x - p_src.x) * t,
                                    p_src.y + (p_dst.y - p_src.y) * t,
                                );
                                painter
                                    .line_segment([p_src, pulse_pos], Stroke::new(1.8, p.accent));
                                painter.circle_filled(pulse_pos, 3.5, p.accent);
                            }
                        }
                    }
                }
            }

            // Place node labels relative to node side while keeping them strictly inside `to_screen`.
            let draw_clamped_node_label =
                |pos: Pos2, name: &str, sub: &str, sub_col: egui::Color32| {
                    let dx = pos.x - center.x;
                    let dy = pos.y - center.y;
                    let pad_edge = 6.0;

                    if dx.abs() >= dy.abs() {
                        // Left / right side nodes: place label beside the circle
                        let (base_x, align) = if dx < 0.0 {
                            (pos.x - 15.0, Align2::RIGHT_CENTER)
                        } else {
                            (pos.x + 15.0, Align2::LEFT_CENTER)
                        };
                        let x =
                            base_x.clamp(to_screen.left() + pad_edge, to_screen.right() - pad_edge);
                        let y = pos
                            .y
                            .clamp(to_screen.top() + 18.0, to_screen.bottom() - 18.0);
                        painter.text(
                            Pos2::new(x, y - 6.0),
                            align,
                            name,
                            FontId::proportional(10.5),
                            p.text_primary,
                        );
                        painter.text(
                            Pos2::new(x, y + 6.0),
                            align,
                            sub,
                            FontId::monospace(9.5),
                            sub_col,
                        );
                    } else if dy < 0.0 {
                        // Top node: stack both lines cleanly ABOVE circle inside reserved top padding
                        let x = pos
                            .x
                            .clamp(to_screen.left() + 36.0, to_screen.right() - 36.0);
                        let sub_y = (pos.y - 15.0).max(to_screen.top() + 20.0);
                        painter.text(
                            Pos2::new(x, sub_y - 12.0),
                            Align2::CENTER_BOTTOM,
                            name,
                            FontId::proportional(10.5),
                            p.text_primary,
                        );
                        painter.text(
                            Pos2::new(x, sub_y),
                            Align2::CENTER_BOTTOM,
                            sub,
                            FontId::monospace(9.5),
                            sub_col,
                        );
                    } else {
                        // Bottom node: stack both lines cleanly BELOW circle inside reserved bottom padding
                        let x = pos
                            .x
                            .clamp(to_screen.left() + 36.0, to_screen.right() - 36.0);
                        let name_y = (pos.y + 14.0).min(to_screen.bottom() - 26.0);
                        painter.text(
                            Pos2::new(x, name_y),
                            Align2::CENTER_TOP,
                            name,
                            FontId::proportional(10.5),
                            p.text_primary,
                        );
                        painter.text(
                            Pos2::new(x, name_y + 12.0),
                            Align2::CENTER_TOP,
                            sub,
                            FontId::monospace(9.5),
                            sub_col,
                        );
                    }
                };

            // Gateway (distinct antenna circle)
            if let Some(gw) = topology.coordinator() {
                let gw_col = match gw.status {
                    NodeStatus::Active => p.accent,
                    NodeStatus::Sleeping => p.warn,
                    NodeStatus::Offline => p.text_muted,
                };
                painter.circle_filled(gw_pos, 17.0, p.node_gateway_bg);
                painter.circle_stroke(gw_pos, 17.0, Stroke::new(1.8, gw_col));
                Icons::draw_antenna(&painter, gw_pos, 15.0, gw_col);
                painter.text(
                    Pos2::new(gw_pos.x, gw_pos.y + 20.0),
                    Align2::CENTER_TOP,
                    &gw.name,
                    FontId::proportional(10.5),
                    p.text_primary,
                );
            }

            // End Nodes (consistent painter-drawn role marker)
            for node in topology.end_nodes() {
                let pos = map_pos(node.position);
                let stroke_col = match node.status {
                    NodeStatus::Active => p.ok,
                    NodeStatus::Sleeping => p.warn,
                    NodeStatus::Offline => p.text_muted,
                };
                painter.circle_filled(pos, 11.0, p.bg_raised);
                painter.circle_stroke(pos, 11.0, Stroke::new(1.4, stroke_col));
                Icons::draw_end_node_marker(&painter, pos, 13.0, stroke_col);
                draw_clamped_node_label(
                    pos,
                    &node.name,
                    &format!("Tx {}", node.packets_sent),
                    p.text_muted,
                );
            }

            // Relay Nodes (consistent diamond marker)
            for node in topology
                .nodes
                .values()
                .filter(|n| n.role == NodeRole::Relay)
            {
                let pos = map_pos(node.position);
                let stroke_col = match node.status {
                    NodeStatus::Active => p.accent,
                    NodeStatus::Sleeping => p.warn,
                    NodeStatus::Offline => p.text_muted,
                };
                painter.circle_filled(pos, 11.5, p.node_relay_bg);
                painter.circle_stroke(pos, 11.5, Stroke::new(1.4, stroke_col));
                Icons::draw_relay_marker(&painter, pos, 15.0, stroke_col);
                draw_clamped_node_label(pos, &node.name, "Relay", p.accent);
            }
        });
    }
}
