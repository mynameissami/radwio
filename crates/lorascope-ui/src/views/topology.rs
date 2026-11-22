use egui::{Color32, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use lorascope_domain::prelude::*;
use std::collections::HashMap;

use crate::theme::Theme;

pub struct TopologyView;

impl TopologyView {
    pub fn show(
        ui: &mut Ui,
        topology: &mut NetworkTopology,
        selected_node_id: &mut Option<NodeId>,
        active_transmissions: &HashMap<PacketId, Packet>,
        virtual_time_ms: u64,
    ) {
        ui.vertical(|ui| {
            // Topology Toolbar
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Star Network Topology Canvas")
                        .size(15.0)
                        .strong()
                        .color(Theme::TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("➕ Add End Node").clicked() {
                        let next_id = (topology.nodes.keys().map(|k| k.0).max().unwrap_or(1)) + 1;
                        let count = topology.nodes.len();
                        let angle = (count as f32 * 60.0).to_radians();
                        let pos = (350.0 + 170.0 * angle.cos(), 250.0 + 170.0 * angle.sin());
                        let new_node =
                            Node::new_end_node(next_id, format!("Node-{:02}", next_id), pos);
                        let _ = topology.add_node(new_node);
                    }
                    if ui.button("↺ Reset Star Layout").clicked() {
                        *topology = NetworkTopology::create_default_star();
                        *selected_node_id = None;
                    }
                });
            });

            ui.separator();

            // 2D Canvas Area
            let canvas_size = ui.available_size();
            let (response, painter) = ui.allocate_painter(canvas_size, Sense::click_and_drag());
            let to_screen = response.rect;

            // Draw subtle background grid
            let grid_step = 40.0;
            let grid_stroke = Stroke::new(1.0, Color32::from_rgb(26, 32, 42));
            for x in (to_screen.left() as i32..to_screen.right() as i32).step_by(grid_step as usize)
            {
                painter.line_segment(
                    [
                        Pos2::new(x as f32, to_screen.top()),
                        Pos2::new(x as f32, to_screen.bottom()),
                    ],
                    grid_stroke,
                );
            }
            for y in (to_screen.top() as i32..to_screen.bottom() as i32).step_by(grid_step as usize)
            {
                painter.line_segment(
                    [
                        Pos2::new(to_screen.left(), y as f32),
                        Pos2::new(to_screen.right(), y as f32),
                    ],
                    grid_stroke,
                );
            }

            // Canvas coordinate mapping
            let coord_origin = to_screen.min;

            // Handle Node dragging
            if response.dragged() {
                if let Some(sel_id) = *selected_node_id {
                    if let Some(node) = topology.get_node_mut(sel_id) {
                        let delta = response.drag_delta();
                        node.position.0 += delta.x;
                        node.position.1 += delta.y;
                    }
                }
            }

            // Draw Star Network Links
            let coord_pos = if let Some(coord) = topology.coordinator() {
                Pos2::new(
                    coord_origin.x + coord.position.0,
                    coord_origin.y + coord.position.1,
                )
            } else {
                Pos2::new(to_screen.center().x, to_screen.center().y)
            };

            for link in &topology.links {
                if let Some(src_node) = topology.get_node(link.source) {
                    let src_pos = Pos2::new(
                        coord_origin.x + src_node.position.0,
                        coord_origin.y + src_node.position.1,
                    );

                    // Link stroke
                    let link_color = if link.active {
                        Color32::from_rgb(45, 65, 85)
                    } else {
                        Color32::from_rgb(40, 40, 40)
                    };
                    painter.line_segment([src_pos, coord_pos], Stroke::new(1.5, link_color));

                    // Check if there is an active transmission on this link
                    for pkt in active_transmissions.values() {
                        if pkt.header.source_id == link.source
                            && pkt.header.destination_id == link.destination
                        {
                            if let Some(start_time) = pkt.transmission_start_ms {
                                let elapsed = virtual_time_ms.saturating_sub(start_time) as f32;
                                let airtime = pkt.header.airtime_ms.max(1.0) as f32;
                                let progress = (elapsed / airtime).clamp(0.0, 1.0);

                                let packet_pos = Pos2::new(
                                    src_pos.x + (coord_pos.x - src_pos.x) * progress,
                                    src_pos.y + (coord_pos.y - src_pos.y) * progress,
                                );

                                // Animated pulsing radio wave
                                painter.circle_filled(packet_pos, 5.0, Theme::ACCENT_CYAN);
                                painter.circle_stroke(
                                    packet_pos,
                                    9.0,
                                    Stroke::new(
                                        1.5,
                                        Color32::from_rgba_unmultiplied(0, 229, 255, 120),
                                    ),
                                );
                            }
                        }
                    }
                }
            }

            // Draw Nodes
            let mut clicked_node: Option<NodeId> = None;
            let mouse_pos = response.hover_pos();

            for node in topology.nodes.values() {
                let node_pos = Pos2::new(
                    coord_origin.x + node.position.0,
                    coord_origin.y + node.position.1,
                );
                let is_selected = *selected_node_id == Some(node.id);
                let radius = if node.is_gateway() { 22.0 } else { 16.0 };

                let rect = Rect::from_center_size(node_pos, Vec2::splat(radius * 2.0));
                let is_hovered = mouse_pos.is_some_and(|mp| rect.contains(mp));

                if response.clicked() && is_hovered {
                    clicked_node = Some(node.id);
                }

                // Node fill & stroke
                let fill_color = match node.status {
                    NodeStatus::Active => {
                        if node.is_gateway() {
                            Color32::from_rgb(10, 50, 70)
                        } else {
                            Theme::BG_CARD
                        }
                    }
                    NodeStatus::Sleeping => Color32::from_rgb(45, 40, 20),
                    NodeStatus::Offline => Color32::from_rgb(35, 35, 40),
                };

                let stroke_color = if is_selected {
                    Theme::ACCENT_CYAN
                } else if is_hovered {
                    Color32::WHITE
                } else if node.is_gateway() {
                    Theme::ACCENT_BLUE
                } else {
                    match node.status {
                        NodeStatus::Active => Theme::ACCENT_GREEN,
                        NodeStatus::Sleeping => Theme::ACCENT_AMBER,
                        NodeStatus::Offline => Theme::TEXT_MUTED,
                    }
                };

                let stroke_width = if is_selected { 2.5 } else { 1.5 };
                painter.circle_filled(node_pos, radius, fill_color);
                painter.circle_stroke(node_pos, radius, Stroke::new(stroke_width, stroke_color));

                // Gateway radiating antenna pulses
                if node.is_gateway() && node.status == NodeStatus::Active {
                    painter.circle_stroke(
                        node_pos,
                        radius + 6.0,
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(41, 121, 255, 80)),
                    );
                }

                // Node icon / symbol
                let symbol = if node.is_gateway() { "⚡ GW" } else { "●" };
                painter.text(
                    node_pos,
                    egui::Align2::CENTER_CENTER,
                    symbol,
                    egui::FontId::proportional(if node.is_gateway() { 11.0 } else { 13.0 }),
                    if node.is_gateway() {
                        Theme::ACCENT_CYAN
                    } else {
                        stroke_color
                    },
                );

                // Label below node
                let label_pos = Pos2::new(node_pos.x, node_pos.y + radius + 10.0);
                painter.text(
                    label_pos,
                    egui::Align2::CENTER_CENTER,
                    &node.name,
                    egui::FontId::proportional(11.0),
                    if is_selected {
                        Theme::ACCENT_CYAN
                    } else {
                        Theme::TEXT_PRIMARY
                    },
                );
            }

            if let Some(id) = clicked_node {
                *selected_node_id = Some(id);
            }
        });
    }
}
