use crate::icons::Icons;
use crate::theme::Theme;
use egui::{CursorIcon, FontId, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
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
        on_expand: &mut bool,
    ) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(if is_simulation_mode {
                            "Network Topology"
                        } else {
                            "Hardware Interface Topology"
                        })
                        .size(14.0)
                        .strong()
                        .color(p.text_primary),
                    );
                    ui.add_space(4.0);
                    let (badge_col, badge_text) = if is_simulation_mode {
                        if active_transmissions.is_empty() {
                            (p.ok, "Virtual Topology")
                        } else {
                            (p.accent, "Active TX")
                        }
                    } else if hardware_connected && secondary_hardware_connected {
                        (p.ok, "Dual Nodes (2 Connected)")
                    } else if discovered_ports.len() >= 2 {
                        (p.accent, "2 Nodes Detected")
                    } else if hardware_connected || secondary_hardware_connected {
                        (p.ok, "Single Device")
                    } else {
                        (p.text_disabled, "Offline")
                    };
                    Icons::status_dot(ui, badge_col);
                    ui.label(
                        RichText::new(badge_text)
                            .size(11.0)
                            .strong()
                            .color(badge_col),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if is_simulation_mode {
                            let (exp_rect, exp_resp) =
                                ui.allocate_exact_size(Vec2::new(20.0, 20.0), Sense::click());
                            let exp_resp = exp_resp.on_hover_cursor(CursorIcon::PointingHand);
                            Icons::draw_expand(
                                ui.painter(),
                                exp_rect.center(),
                                14.0,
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
                        }
                    });
                });

                ui.add_space(6.0);

                let canvas_h = 200.0;
                let (response, painter) =
                    ui.allocate_painter(Vec2::new(ui.available_width(), canvas_h), Sense::hover());
                let to_screen = response.rect;

                painter.rect_filled(to_screen, 6.0, p.bg_base);
                painter.rect_stroke(
                    to_screen,
                    6.0,
                    Stroke::new(1.0, p.border_subtle),
                    egui::StrokeKind::Outside,
                );

                let center = to_screen.center();

                // Monochrome radar concentric rings
                for &r in &[32.0_f32, 62.0, 90.0] {
                    painter.circle_stroke(center, r, Stroke::new(1.0, p.border_subtle));
                }

                if !is_simulation_mode {
                    let dual_mode = discovered_ports.len() >= 2
                        || (hardware_connected && secondary_hardware_connected)
                        || secondary_hardware_connected;
                    if dual_mode {
                        let left_pos = Pos2::new(center.x - 74.0, center.y - 6.0);
                        let right_pos = Pos2::new(center.x + 74.0, center.y - 6.0);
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

                        let draw_hw_node =
                            |pos: Pos2,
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
                                painter.circle_stroke(pos, 22.0, Stroke::new(1.8, ring_col));
                                painter.circle_filled(pos, 19.0, p.bg_raised);
                                Icons::draw_antenna(&painter, pos, 17.0, node_col);
                                painter.text(
                                    Pos2::new(pos.x, pos.y + 27.0),
                                    egui::Align2::CENTER_TOP,
                                    node_title,
                                    FontId::proportional(10.5),
                                    p.text_primary,
                                );
                                painter.text(
                                    Pos2::new(pos.x, pos.y + 40.0),
                                    egui::Align2::CENTER_TOP,
                                    port_label,
                                    FontId::monospace(9.5),
                                    p.text_secondary,
                                );
                                let sub = if let Some(ref addr) = info.dev_addr {
                                    format!("DevAddr: {}", addr)
                                } else if connected {
                                    "Connected".to_string()
                                } else {
                                    "Available".to_string()
                                };
                                painter.text(
                                    Pos2::new(pos.x, pos.y + 52.0),
                                    egui::Align2::CENTER_TOP,
                                    sub,
                                    FontId::proportional(9.0),
                                    if connected { p.ok } else { p.text_disabled },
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

                    let dual_mode = discovered_ports.len() >= 2
                        || (hardware_connected && secondary_hardware_connected)
                        || secondary_hardware_connected;
                    if dual_mode {
                        let left_pos = Pos2::new(center.x - 74.0, center.y - 6.0);
                        let right_pos = Pos2::new(center.x + 74.0, center.y - 6.0);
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

                        let draw_hw_node =
                            |pos: Pos2,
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
                                painter.circle_stroke(pos, 22.0, Stroke::new(1.8, ring_col));
                                painter.circle_filled(pos, 19.0, p.bg_raised);
                                Icons::draw_antenna(&painter, pos, 17.0, node_col);
                                painter.text(
                                    Pos2::new(pos.x, pos.y + 27.0),
                                    egui::Align2::CENTER_TOP,
                                    node_title,
                                    FontId::proportional(10.5),
                                    p.text_primary,
                                );
                                painter.text(
                                    Pos2::new(pos.x, pos.y + 40.0),
                                    egui::Align2::CENTER_TOP,
                                    port_label,
                                    FontId::monospace(9.5),
                                    p.text_secondary,
                                );
                                let sub = if let Some(ref addr) = info.dev_addr {
                                    format!("DevAddr: {}", addr)
                                } else if connected {
                                    "Connected".to_string()
                                } else {
                                    "Available".to_string()
                                };
                                painter.text(
                                    Pos2::new(pos.x, pos.y + 52.0),
                                    egui::Align2::CENTER_TOP,
                                    sub,
                                    FontId::proportional(9.0),
                                    if connected { p.ok } else { p.text_disabled },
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
                        p.text_disabled
                    };
                    let ring_col = if hardware_connected { p.ok } else { p.border };
                    painter.circle_stroke(center, 24.0, Stroke::new(1.8, ring_col));
                    painter.circle_filled(center, 21.0, p.bg_raised);
                    Icons::draw_antenna(&painter, center, 19.0, node_col);

                    let title = if hardware_connected {
                        device_info.port.as_deref().unwrap_or("Wio-E5 USB UART")
                    } else {
                        "No Wio-E5 Attached"
                    };
                    painter.text(
                        Pos2::new(center.x, center.y + 30.0),
                        egui::Align2::CENTER_TOP,
                        title,
                        FontId::proportional(11.0),
                        p.text_primary,
                    );
                    let sub = if let Some(ref addr) = device_info.dev_addr {
                        format!("DevAddr: {}", addr)
                    } else {
                        "Single radio probe (end-to-end RF requires peer node)".to_string()
                    };
                    painter.text(
                        Pos2::new(center.x, center.y + 45.0),
                        egui::Align2::CENTER_TOP,
                        sub,
                        FontId::proportional(9.5),
                        p.text_secondary,
                    );
                    return;
                }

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
                let scale_x = ((to_screen.width() * 0.34) / max_dx).min(0.65);
                let scale_y = ((to_screen.height() * 0.36) / max_dy).min(0.45);
                let map_pos = |pos: (f32, f32)| -> Pos2 {
                    Pos2::new(
                        center.x + (pos.0 - coord_logical.0) * scale_x,
                        center.y + (pos.1 - coord_logical.1) * scale_y,
                    )
                };

                let gw_pos = map_pos(coord_logical);

                // Links + real packet pulses
                for link in &topology.links {
                    if let (Some(src), Some(dst)) = (
                        topology.get_node(link.source),
                        topology.get_node(link.destination),
                    ) {
                        let p_src = map_pos(src.position);
                        let p_dst = map_pos(dst.position);

                        let link_col = if link.active && src.status == NodeStatus::Active {
                            p.border
                        } else {
                            p.border_subtle
                        };

                        let steps = 12;
                        for s in 0..steps {
                            if s % 2 == 0 {
                                let t1 = s as f32 / steps as f32;
                                let t2 = (s as f32 + 0.55) / steps as f32;
                                let seg1 = Pos2::new(
                                    p_src.x + (p_dst.x - p_src.x) * t1,
                                    p_src.y + (p_dst.y - p_src.y) * t1,
                                );
                                let seg2 = Pos2::new(
                                    p_src.x + (p_dst.x - p_src.x) * t2,
                                    p_src.y + (p_dst.y - p_src.y) * t2,
                                );
                                painter.line_segment([seg1, seg2], Stroke::new(1.1, link_col));
                            }
                        }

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
                                    painter.line_segment(
                                        [p_src, pulse_pos],
                                        Stroke::new(1.5, p.text_primary),
                                    );
                                    painter.circle_filled(pulse_pos, 3.2, p.text_primary);
                                }
                            }
                        }
                    }
                }

                // Coordinator / Gateway (monochrome icon & dark-slate circle)
                if let Some(gw) = topology.coordinator() {
                    let gw_col = match gw.status {
                        NodeStatus::Active => p.text_primary,
                        NodeStatus::Sleeping => p.text_secondary,
                        NodeStatus::Offline => p.text_disabled,
                    };
                    painter.circle_stroke(gw_pos, 21.0, Stroke::new(1.8, p.border_bright));
                    painter.circle_filled(gw_pos, 19.5, p.bg_raised);
                    Icons::draw_antenna(&painter, gw_pos, 17.0, gw_col);
                    painter.text(
                        Pos2::new(gw_pos.x, gw_pos.y + 25.0),
                        egui::Align2::CENTER_TOP,
                        &gw.name,
                        FontId::proportional(10.0),
                        p.text_primary,
                    );
                }

                // End Nodes (monochrome icons & clean dark-black borders)
                let icon_cycle = ["laptop", "thermometer", "plant", "droplet"];
                for (idx, node) in topology.end_nodes().into_iter().enumerate() {
                    let pos = map_pos(node.position);
                    let (stroke_col, icon_col) = match node.status {
                        NodeStatus::Active => (p.border_bright, p.text_primary),
                        NodeStatus::Sleeping => (p.border, p.text_secondary),
                        NodeStatus::Offline => (p.border_subtle, p.text_disabled),
                    };

                    painter.circle_stroke(pos, 14.5, Stroke::new(1.5, stroke_col));
                    painter.circle_filled(pos, 13.5, p.bg_raised);

                    match icon_cycle[idx % icon_cycle.len()] {
                        "laptop" => Icons::draw_laptop(&painter, pos, 14.0, icon_col),
                        "thermometer" => Icons::draw_thermometer(&painter, pos, 14.0, icon_col),
                        "plant" => Icons::draw_plant(&painter, pos, 14.0, icon_col),
                        _ => Icons::draw_droplet(&painter, pos, 14.0, icon_col),
                    }

                    let is_left = pos.x < center.x;
                    let text_x = if is_left { pos.x - 19.0 } else { pos.x + 19.0 };
                    let align = if is_left {
                        egui::Align2::RIGHT_CENTER
                    } else {
                        egui::Align2::LEFT_CENTER
                    };

                    painter.text(
                        Pos2::new(text_x, pos.y - 4.0),
                        align,
                        &node.name,
                        FontId::proportional(10.0),
                        p.text_primary,
                    );
                    painter.text(
                        Pos2::new(text_x, pos.y + 6.0),
                        align,
                        format!("Tx:{}", node.packets_sent),
                        FontId::proportional(9.0),
                        p.text_disabled,
                    );
                }

                // Relay Nodes (Mesh intermediate routers)
                for node in topology
                    .nodes
                    .values()
                    .filter(|n| n.role == NodeRole::Relay)
                {
                    let pos = map_pos(node.position);
                    let (stroke_col, icon_col) = match node.status {
                        NodeStatus::Active => (p.accent, p.text_primary),
                        NodeStatus::Sleeping => (p.border, p.text_secondary),
                        NodeStatus::Offline => (p.border_subtle, p.text_disabled),
                    };

                    painter.circle_stroke(pos, 14.5, Stroke::new(1.6, stroke_col));
                    painter.circle_filled(pos, 13.5, p.bg_raised);
                    Icons::draw_chip(&painter, pos, 14.0, icon_col);

                    let is_left = pos.x < center.x;
                    let text_x = if is_left { pos.x - 19.0 } else { pos.x + 19.0 };
                    let align = if is_left {
                        egui::Align2::RIGHT_CENTER
                    } else {
                        egui::Align2::LEFT_CENTER
                    };

                    painter.text(
                        Pos2::new(text_x, pos.y - 4.0),
                        align,
                        &node.name,
                        FontId::proportional(10.0),
                        p.text_primary,
                    );
                    painter.text(
                        Pos2::new(text_x, pos.y + 6.0),
                        align,
                        format!("Relay {}", node.id.0),
                        FontId::proportional(9.0),
                        p.accent,
                    );
                }

                let info_rect = Rect::from_min_size(
                    Pos2::new(to_screen.left() + 8.0, to_screen.top() + 8.0),
                    Vec2::new(82.0, 20.0),
                );
                painter.rect_filled(info_rect, 4.0, p.bg_raised);
                painter.rect_stroke(
                    info_rect,
                    4.0,
                    Stroke::new(1.0, p.border),
                    egui::StrokeKind::Outside,
                );
                painter.text(
                    info_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("{} nodes", topology.nodes.len()),
                    FontId::proportional(10.0),
                    p.text_secondary,
                );
            });
    }
}
