// TopologyView — dot/line grid background, range rings, clean flat nodes

use crate::theme::Theme;
use crate::widgets::{status_pill, Status};
use egui::{Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use lorascope_domain::prelude::*;
use std::collections::HashMap;

pub struct TopologyView;

impl TopologyView {
    pub fn show(
        ui: &mut Ui,
        topology: &mut NetworkTopology,
        selected_node_id: &mut Option<NodeId>,
        active_transmissions: &HashMap<PacketId, Packet>,
        virtual_time_ms: u64,
    ) -> bool {
        let mut topology_changed = false;
        let p = Theme::p();
        ui.vertical(|ui| {
            // Page header
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Network Topology")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                let in_flight = active_transmissions.len();
                if in_flight > 0 {
                    status_pill(ui, &format!("{} transmitting", in_flight), Status::Accent);
                } else {
                    status_pill(ui, "Channel idle", Status::Neutral);
                }
                ui.label(
                    RichText::new("Drag nodes · Click to inspect")
                        .size(12.0)
                        .color(p.text_secondary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if crate::widgets::secondary_button(ui, "Add End Node").clicked() {
                        let next_id = (topology.nodes.keys().map(|k| k.0).max().unwrap_or(1)) + 1;
                        let count = topology.nodes.len();
                        let angle = (count as f32 * 65.0).to_radians();
                        let pos = (380.0 + 175.0 * angle.cos(), 260.0 + 175.0 * angle.sin());
                        let node = Node::new_end_node(next_id, format!("Node-{:02}", next_id), pos);
                        let _ = topology.add_node(node);
                        topology_changed = true;
                    }
                    if crate::widgets::secondary_button(ui, "Add Relay").clicked() {
                        let next_id = (topology.nodes.keys().map(|k| k.0).max().unwrap_or(1)) + 1;
                        let count = topology.nodes.len();
                        let angle = (count as f32 * 50.0).to_radians();
                        let pos = (350.0 + 115.0 * angle.cos(), 250.0 + 115.0 * angle.sin());
                        topology.is_mesh = true;
                        let node = Node::new_relay(next_id, format!("Relay-{:02}", next_id), pos);
                        let _ = topology.add_node(node);
                        topology_changed = true;
                    }
                    if topology.is_mesh {
                        status_pill(ui, "Mesh Routing", Status::Accent);
                    } else {
                        status_pill(ui, "Star Topology", Status::Neutral);
                    }
                });
            });

            ui.add_space(4.0);
            ui.separator();

            // Canvas
            let canvas_size = ui.available_size();
            let (response, painter) = ui.allocate_painter(canvas_size, Sense::click_and_drag());
            let to_screen = response.rect;

            // Background
            painter.rect_filled(to_screen, 0.0, p.bg_base);

            let coord_origin = to_screen.min;

            // Centre on coordinator
            let coord_pos = if let Some(coord) = topology.coordinator() {
                Pos2::new(
                    coord_origin.x + coord.position.0,
                    coord_origin.y + coord.position.1,
                )
            } else {
                to_screen.center()
            };

            // Subtle dot grid (every 32px)
            let dot_color = Color32::from_rgb(28, 36, 50);
            let spacing = 32.0_f32;
            let mut gx = to_screen.left() + (coord_pos.x - to_screen.left()) % spacing;
            while gx <= to_screen.right() {
                let mut gy = to_screen.top() + (coord_pos.y - to_screen.top()) % spacing;
                while gy <= to_screen.bottom() {
                    painter.circle_filled(Pos2::new(gx, gy), 1.0, dot_color);
                    gy += spacing;
                }
                gx += spacing;
            }

            // Range rings
            let ring_stroke = Stroke::new(1.0, p.border);
            for &r in &[80.0_f32, 160.0, 240.0, 320.0] {
                painter.circle_stroke(coord_pos, r, ring_stroke);
                painter.text(
                    Pos2::new(coord_pos.x + 4.0, coord_pos.y - r + 3.0),
                    egui::Align2::LEFT_TOP,
                    format!("{:.0}m", r * 2.5),
                    FontId::monospace(10.0),
                    p.text_disabled,
                );
            }

            // Crosshairs
            painter.line_segment(
                [
                    Pos2::new(coord_pos.x, to_screen.top()),
                    Pos2::new(coord_pos.x, to_screen.bottom()),
                ],
                Stroke::new(1.0, p.border),
            );
            painter.line_segment(
                [
                    Pos2::new(to_screen.left(), coord_pos.y),
                    Pos2::new(to_screen.right(), coord_pos.y),
                ],
                Stroke::new(1.0, p.border),
            );

            // Node dragging (live mesh link rebuild in Mesh mode)
            if response.dragged() {
                if let Some(sel_id) = *selected_node_id {
                    if let Some(node) = topology.get_node_mut(sel_id) {
                        let d = response.drag_delta();
                        node.position.0 += d.x;
                        node.position.1 += d.y;
                        if d.length_sq() > 0.0 {
                            if topology.is_mesh {
                                topology.rebuild_links();
                            }
                            topology_changed = true;
                        }
                    }
                }
            }

            // Links + in-flight pulses (point-to-point across both Star and Mesh edges)
            for link in &topology.links {
                if let (Some(src_node), Some(dst_node)) = (
                    topology.get_node(link.source),
                    topology.get_node(link.destination),
                ) {
                    let src_pos = Pos2::new(
                        coord_origin.x + src_node.position.0,
                        coord_origin.y + src_node.position.1,
                    );
                    let dst_pos = Pos2::new(
                        coord_origin.x + dst_node.position.0,
                        coord_origin.y + dst_node.position.1,
                    );

                    let both_active = link.active
                        && src_node.status == NodeStatus::Active
                        && dst_node.status == NodeStatus::Active;
                    let link_color = if both_active {
                        p.border_bright
                    } else {
                        p.border_subtle
                    };
                    painter.line_segment([src_pos, dst_pos], Stroke::new(1.3, link_color));

                    for pkt in active_transmissions.values() {
                        if pkt.header.source_id == link.source
                            && pkt.header.destination_id == link.destination
                        {
                            if let Some(start) = pkt.transmission_start_ms {
                                let elapsed = virtual_time_ms.saturating_sub(start) as f32;
                                let airtime = pkt.header.airtime_ms.max(1.0) as f32;
                                let t = (elapsed / airtime).clamp(0.0, 1.0);

                                let pulse = Pos2::new(
                                    src_pos.x + (dst_pos.x - src_pos.x) * t,
                                    src_pos.y + (dst_pos.y - src_pos.y) * t,
                                );

                                painter.line_segment([src_pos, pulse], Stroke::new(2.0, p.accent));
                                painter.circle_filled(pulse, 5.0, p.accent);
                                painter.text(
                                    Pos2::new(pulse.x, pulse.y - 10.0),
                                    egui::Align2::CENTER_BOTTOM,
                                    format!(
                                        "SF{} #{:02}",
                                        pkt.header.spreading_factor.value(),
                                        pkt.header.sequence_number
                                    ),
                                    FontId::monospace(10.0),
                                    p.accent,
                                );
                            }
                        }
                    }
                }
            }

            // Draw nodes
            let mut clicked_node: Option<NodeId> = None;
            let mouse_pos = response.hover_pos();

            for node in topology.nodes.values() {
                let node_pos = Pos2::new(
                    coord_origin.x + node.position.0,
                    coord_origin.y + node.position.1,
                );
                let is_selected = *selected_node_id == Some(node.id);
                let radius = if node.is_gateway() { 22.0 } else { 16.0 };

                let hit_rect = Rect::from_center_size(node_pos, Vec2::splat(radius * 2.0));
                let is_hovered = mouse_pos.is_some_and(|mp| hit_rect.contains(mp));

                if response.clicked() && is_hovered {
                    clicked_node = Some(node.id);
                }

                // Selection ring
                if is_selected {
                    painter.circle_stroke(node_pos, radius + 5.0, Stroke::new(2.0, p.accent));
                }

                // Node fill + border
                let (fill, border) = match node.status {
                    NodeStatus::Active => match node.role {
                        NodeRole::Gateway => (Color32::from_rgb(10, 36, 50), p.accent),
                        NodeRole::Relay => (Color32::from_rgb(18, 28, 42), p.accent_blue),
                        NodeRole::EndNode => (p.bg_raised, p.ok),
                    },
                    NodeStatus::Sleeping => (Color32::from_rgb(40, 34, 12), p.warn),
                    NodeStatus::Offline => (p.bg_raised, p.text_disabled),
                };
                painter.circle_filled(node_pos, radius, fill);
                let sw = if is_selected {
                    2.0
                } else if is_hovered {
                    1.5
                } else {
                    1.0
                };
                let sc = if is_hovered && !is_selected {
                    p.text_primary
                } else {
                    border
                };
                painter.circle_stroke(node_pos, radius, Stroke::new(sw, sc));

                // Gateway concentric accent ring
                if node.is_gateway() && node.status == NodeStatus::Active {
                    painter.circle_stroke(
                        node_pos,
                        radius + 10.0,
                        Stroke::new(0.8, Color32::from_rgb(0, 90, 110)),
                    );
                }

                // Icon text
                let icon = match node.role {
                    NodeRole::Gateway => "GW",
                    NodeRole::Relay => "RL",
                    NodeRole::EndNode => "EN",
                };
                painter.text(
                    node_pos,
                    egui::Align2::CENTER_CENTER,
                    icon,
                    FontId::proportional(if node.is_gateway() { 11.0 } else { 10.0 }),
                    if is_selected { p.accent } else { sc },
                );

                // Label
                painter.text(
                    Pos2::new(node_pos.x, node_pos.y + radius + 10.0),
                    egui::Align2::CENTER_CENTER,
                    &node.name,
                    FontId::proportional(11.0),
                    if is_selected {
                        p.accent
                    } else {
                        p.text_primary
                    },
                );

                // Hover tooltip
                if is_hovered {
                    let tr = Rect::from_min_size(
                        Pos2::new(node_pos.x + radius + 10.0, node_pos.y - 30.0),
                        Vec2::new(170.0, 72.0),
                    );
                    painter.rect_filled(tr, 6.0, p.bg_panel);
                    painter.rect_stroke(
                        tr,
                        6.0,
                        Stroke::new(1.0, p.border),
                        egui::StrokeKind::Outside,
                    );

                    painter.text(
                        Pos2::new(tr.left() + 8.0, tr.top() + 6.0),
                        egui::Align2::LEFT_TOP,
                        format!("{} (Node-{})", node.name, node.id.0),
                        FontId::proportional(12.0),
                        p.accent,
                    );
                    painter.text(
                        Pos2::new(tr.left() + 8.0, tr.top() + 22.0),
                        egui::Align2::LEFT_TOP,
                        format!("Role: {:?} · Status: {:?}", node.role, node.status),
                        FontId::proportional(11.0),
                        p.text_secondary,
                    );
                    painter.text(
                        Pos2::new(tr.left() + 8.0, tr.top() + 38.0),
                        egui::Align2::LEFT_TOP,
                        format!(
                            "Interval: {:.1}s · Loss: {:.0}%",
                            node.tx_interval_secs,
                            node.packet_loss_rate * 100.0
                        ),
                        FontId::proportional(11.0),
                        p.text_disabled,
                    );
                    painter.text(
                        Pos2::new(tr.left() + 8.0, tr.top() + 54.0),
                        egui::Align2::LEFT_TOP,
                        format!("Tx: {} · Rx: {}", node.packets_sent, node.packets_received),
                        FontId::proportional(11.0),
                        p.ok,
                    );
                }
            }

            if let Some(id) = clicked_node {
                *selected_node_id = Some(id);
            }
        });
        topology_changed
    }
}
