use egui::{Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use lorascope_domain::prelude::*;
use std::collections::HashMap;

use crate::components::{Badge, BadgeKind};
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
            // Topology Header Bar
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("2D RF Radar & Star Topology Canvas").size(15.0).strong().color(Theme::TEXT_PRIMARY));
                        let in_flight_count = active_transmissions.len();
                        if in_flight_count > 0 {
                            Badge::show(ui, format!("{} Transmitting", in_flight_count), BadgeKind::Warning);
                        } else {
                            Badge::show(ui, "Channel Idle", BadgeKind::Neutral);
                        }
                    });
                    ui.label(RichText::new("Interactive spatial canvas • Drag nodes to reposition • Click to inspect properties").size(10.5).color(Theme::TEXT_MUTED));
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(RichText::new("➕ Add End Node").color(Theme::ACCENT_CYAN)).clicked() {
                        let next_id = (topology.nodes.keys().map(|k| k.0).max().unwrap_or(1)) + 1;
                        let count = topology.nodes.len();
                        let angle = (count as f32 * 65.0).to_radians();
                        let pos = (380.0 + 175.0 * angle.cos(), 260.0 + 175.0 * angle.sin());
                        let new_node = Node::new_end_node(next_id, format!("Node-{:02}", next_id), pos);
                        let _ = topology.add_node(new_node);
                    }
                    if ui.button("↺ Reset Coordinates").clicked() {
                        *topology = NetworkTopology::create_default_star();
                        *selected_node_id = None;
                    }
                });
            });

            ui.add_space(4.0);
            ui.separator();

            // Canvas Space
            let canvas_size = ui.available_size();
            let (response, painter) = ui.allocate_painter(canvas_size, Sense::click_and_drag());
            let to_screen = response.rect;

            // Fill canvas with flat panel color
            painter.rect_filled(to_screen, 0.0, Theme::BG_VOID);

            let coord_origin = to_screen.min;

            // Determine Center (Coordinator position)
            let coord_pos = if let Some(coord) = topology.coordinator() {
                Pos2::new(coord_origin.x + coord.position.0, coord_origin.y + coord.position.1)
            } else {
                Pos2::new(to_screen.center().x, to_screen.center().y)
            };

            // Flat dot-grid background (no glowing rings)
            let dot_spacing = 32.0_f32;
            let dot_color = Color32::from_rgb(28, 36, 50);
            let grid_x_start = to_screen.left() + (coord_pos.x - to_screen.left()) % dot_spacing;
            let grid_y_start = to_screen.top() + (coord_pos.y - to_screen.top()) % dot_spacing;
            let mut gx = grid_x_start;
            while gx <= to_screen.right() {
                let mut gy = grid_y_start;
                while gy <= to_screen.bottom() {
                    painter.circle_filled(Pos2::new(gx, gy), 1.0, dot_color);
                    gy += dot_spacing;
                }
                gx += dot_spacing;
            }

            // Flat range rings (single pixel, no alpha fade)
            let range_radii = [80.0, 160.0, 240.0, 320.0];
            let ring_stroke = Stroke::new(1.0, Color32::from_rgb(32, 42, 58));
            for &r in &range_radii {
                painter.circle_stroke(coord_pos, r, ring_stroke);
                painter.text(
                    Pos2::new(coord_pos.x + 4.0, coord_pos.y - r + 3.0),
                    egui::Align2::LEFT_TOP,
                    format!("{:.0}m", r * 2.5),
                    FontId::monospace(9.0),
                    Color32::from_rgb(60, 76, 96),
                );
            }

            // Flat crosshair lines
            let crosshair_stroke = Stroke::new(1.0, Color32::from_rgb(32, 42, 58));
            painter.line_segment([Pos2::new(coord_pos.x, to_screen.top()), Pos2::new(coord_pos.x, to_screen.bottom())], crosshair_stroke);
            painter.line_segment([Pos2::new(to_screen.left(), coord_pos.y), Pos2::new(to_screen.right(), coord_pos.y)], crosshair_stroke);

            // Handle Node Dragging
            if response.dragged() {
                if let Some(sel_id) = *selected_node_id {
                    if let Some(node) = topology.get_node_mut(sel_id) {
                        let delta = response.drag_delta();
                        node.position.0 += delta.x;
                        node.position.1 += delta.y;
                    }
                }
            }

            // Draw Links & Traveling In-Flight Pulse Particles
            for link in &topology.links {
                if let Some(src_node) = topology.get_node(link.source) {
                    let src_pos = Pos2::new(coord_origin.x + src_node.position.0, coord_origin.y + src_node.position.1);

                    // Base link line
                    let link_color = if link.active {
                        Color32::from_rgb(42, 72, 110)
                    } else {
                        Color32::from_rgb(28, 36, 52)
                    };
                    painter.line_segment([src_pos, coord_pos], Stroke::new(1.0, link_color));

                    // Check for active transmission along this link
                    for pkt in active_transmissions.values() {
                        if pkt.header.source_id == link.source && pkt.header.destination_id == link.destination {
                            if let Some(start_time) = pkt.transmission_start_ms {
                                let elapsed = virtual_time_ms.saturating_sub(start_time) as f32;
                                let airtime = pkt.header.airtime_ms.max(1.0) as f32;
                                let progress = (elapsed / airtime).clamp(0.0, 1.0);

                                let packet_pos = Pos2::new(
                                    src_pos.x + (coord_pos.x - src_pos.x) * progress,
                                    src_pos.y + (coord_pos.y - src_pos.y) * progress,
                                );

                                // Flat pulse: solid accent line segment + filled square marker
                                painter.line_segment([src_pos, packet_pos], Stroke::new(2.0, Theme::ACCENT_CYAN));
                                painter.rect_filled(
                                    Rect::from_center_size(packet_pos, Vec2::splat(8.0)),
                                    0.0,
                                    Theme::ACCENT_CYAN,
                                );

                                // Packet label above marker
                                painter.text(
                                    Pos2::new(packet_pos.x, packet_pos.y - 10.0),
                                    egui::Align2::CENTER_BOTTOM,
                                    format!("SF{} #{:02}", pkt.header.spreading_factor.value(), pkt.header.sequence_number),
                                    FontId::monospace(9.0),
                                    Theme::ACCENT_CYAN,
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
                let node_pos = Pos2::new(coord_origin.x + node.position.0, coord_origin.y + node.position.1);
                let is_selected = *selected_node_id == Some(node.id);
                let radius = if node.is_gateway() { 24.0 } else { 18.0 };

                let rect = Rect::from_center_size(node_pos, Vec2::splat(radius * 2.0));
                let is_hovered = mouse_pos.is_some_and(|mp| rect.contains(mp));

                if response.clicked() && is_hovered {
                    clicked_node = Some(node.id);
                }

                // If Selected: flat outer square selection indicator (no halos)
                if is_selected {
                    let sel_rect = Rect::from_center_size(node_pos, Vec2::splat(radius * 2.0 + 10.0));
                    painter.rect_stroke(
                        sel_rect,
                        0.0,
                        Stroke::new(2.0, Theme::ACCENT_CYAN),
                        egui::StrokeKind::Outside,
                    );
                }

                // Node Base Colors — flat fills
                let (fill_color, border_color) = match node.status {
                    NodeStatus::Active => {
                        if node.is_gateway() {
                            (Color32::from_rgb(18, 50, 76), Theme::ACCENT_CYAN)
                        } else {
                            (Color32::from_rgb(18, 44, 30), Theme::ACCENT_GREEN)
                        }
                    }
                    NodeStatus::Sleeping => (Color32::from_rgb(50, 42, 14), Theme::ACCENT_AMBER),
                    NodeStatus::Offline => (Theme::BG_CARD, Theme::TEXT_MUTED),
                };

                // Draw Node — square for gateway, circle for end nodes (flat)
                if node.is_gateway() {
                    let gw_rect = Rect::from_center_size(node_pos, Vec2::splat(radius * 2.0));
                    painter.rect_filled(gw_rect, 0.0, fill_color);
                    painter.rect_stroke(
                        gw_rect,
                        0.0,
                        Stroke::new(if is_selected { 2.0 } else { 1.5 }, border_color),
                        egui::StrokeKind::Outside,
                    );
                } else {
                    painter.circle_filled(node_pos, radius, fill_color);
                    painter.circle_stroke(
                        node_pos,
                        radius,
                        Stroke::new(if is_selected { 2.0 } else { 1.5 }, if is_hovered && !is_selected { Theme::TEXT_PRIMARY } else { border_color }),
                    );
                }
                let final_stroke_color = if is_hovered && !is_selected { Theme::TEXT_PRIMARY } else { border_color };

                // Central Node Icon
                let icon_text = if node.is_gateway() { "GW" } else { "●" };
                painter.text(
                    node_pos,
                    egui::Align2::CENTER_CENTER,
                    icon_text,
                    FontId::proportional(if node.is_gateway() { 12.0 } else { 14.0 }),
                    if node.is_gateway() { Theme::ACCENT_CYAN } else { final_stroke_color },
                );

                // Node Label Badge Below Node
                let label_pos = Pos2::new(node_pos.x, node_pos.y + radius + 11.0);
                painter.text(
                    label_pos,
                    egui::Align2::CENTER_CENTER,
                    &node.name,
                    FontId::proportional(11.0),
                    if is_selected { Theme::ACCENT_CYAN } else { Theme::TEXT_PRIMARY },
                );

                // Hover Card Tooltip — flat, no corner radius
                if is_hovered {
                    let tooltip_rect = Rect::from_min_size(
                        Pos2::new(node_pos.x + radius + 10.0, node_pos.y - 30.0),
                        Vec2::new(160.0, 72.0),
                    );
                    painter.rect_filled(tooltip_rect, 0.0, Theme::BG_PANEL);
                    painter.rect_stroke(
                        tooltip_rect,
                        0.0,
                        Stroke::new(1.0, Theme::BORDER_COLOR),
                        egui::StrokeKind::Outside,
                    );

                    painter.text(
                        Pos2::new(tooltip_rect.left() + 8.0, tooltip_rect.top() + 6.0),
                        egui::Align2::LEFT_TOP,
                        format!("{} (Node-{})", node.name, node.id.0),
                        FontId::proportional(11.0),
                        Theme::ACCENT_CYAN,
                    );
                    painter.text(
                        Pos2::new(tooltip_rect.left() + 8.0, tooltip_rect.top() + 22.0),
                        egui::Align2::LEFT_TOP,
                        format!("Role: {:?} • Status: {:?}", node.role, node.status),
                        FontId::proportional(10.0),
                        Theme::TEXT_SECONDARY,
                    );
                    painter.text(
                        Pos2::new(tooltip_rect.left() + 8.0, tooltip_rect.top() + 38.0),
                        egui::Align2::LEFT_TOP,
                        format!("Interval: {:.1}s • Loss: {:.0}%", node.tx_interval_secs, node.packet_loss_rate * 100.0),
                        FontId::proportional(10.0),
                        Theme::TEXT_MUTED,
                    );
                    painter.text(
                        Pos2::new(tooltip_rect.left() + 8.0, tooltip_rect.top() + 54.0),
                        egui::Align2::LEFT_TOP,
                        format!("Packets: {} tx / {} rx", node.packets_sent, node.packets_received),
                        FontId::proportional(10.0),
                        Theme::ACCENT_GREEN,
                    );
                }
            }

            if let Some(id) = clicked_node {
                *selected_node_id = Some(id);
            }
        });
    }
}
