use crate::icons::Icons;
use crate::theme::Theme;
use egui::{Color32, FontId, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use lorascope_domain::prelude::*;
use std::collections::HashMap;

pub struct TopologyCanvasWidget;

impl TopologyCanvasWidget {
    pub fn show(
        ui: &mut Ui,
        _topology: &NetworkTopology,
        _active_transmissions: &HashMap<PacketId, Packet>,
        virtual_time_ms: u64,
        on_expand: &mut bool,
    ) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                // Header row
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Network Topology")
                            .size(14.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.add_space(4.0);
                    Icons::status_dot(ui, p.accent_green);
                    ui.label(
                        RichText::new("Live")
                            .size(11.0)
                            .strong()
                            .color(p.accent_green),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("⚙").size(13.0).color(p.text_disabled));
                        ui.add_space(4.0);
                        if ui
                            .add(
                                egui::Label::new(
                                    RichText::new("⛶").size(13.0).color(p.text_secondary),
                                )
                                .sense(Sense::click()),
                            )
                            .clicked()
                        {
                            *on_expand = true;
                        }
                    });
                });

                ui.add_space(6.0);

                // Canvas Area
                let canvas_h = 200.0;
                let (response, painter) =
                    ui.allocate_painter(Vec2::new(ui.available_width(), canvas_h), Sense::hover());
                let to_screen = response.rect;

                // Subtle dark canvas background
                painter.rect_filled(to_screen, 6.0, Color32::from_rgb(10, 14, 26));
                painter.rect_stroke(
                    to_screen,
                    6.0,
                    Stroke::new(1.0, Color32::from_rgb(18, 25, 46)),
                    egui::StrokeKind::Outside,
                );

                // Left floating toolbar (+, -, target, settings)
                let tb_w = 24.0;
                let tb_rect = Rect::from_min_size(
                    Pos2::new(to_screen.left() + 8.0, to_screen.top() + 10.0),
                    Vec2::new(tb_w, 92.0),
                );
                painter.rect_filled(tb_rect, 4.0, Color32::from_rgb(14, 20, 36));
                painter.rect_stroke(
                    tb_rect,
                    4.0,
                    Stroke::new(1.0, p.border),
                    egui::StrokeKind::Outside,
                );

                let tb_icons = ["+", "-", "o", "x"];
                for (i, &ic) in tb_icons.iter().enumerate() {
                    let y = tb_rect.top() + 11.0 + i as f32 * 22.0;
                    painter.text(
                        Pos2::new(tb_rect.center().x, y),
                        egui::Align2::CENTER_CENTER,
                        ic,
                        FontId::proportional(11.0),
                        p.text_secondary,
                    );
                }

                // Center coordinator position
                let center = Pos2::new(to_screen.center().x + 10.0, to_screen.center().y);

                // Draw radar concentric rings around Gateway
                for &r in &[32.0_f32, 64.0, 96.0] {
                    painter.circle_stroke(
                        center,
                        r,
                        Stroke::new(1.0, Color32::from_rgb(20, 28, 50)),
                    );
                }

                // 4 Nodes around center with specific colors and icons matching the reference image:
                // Node 02 (Top-Left): Green, Laptop/Monitor
                // Node 03 (Bottom-Left): Purple, Thermometer
                // Node 04 (Top-Right): Orange, Plant
                // Node 05 (Bottom-Right): Cyan, Water Droplet
                let node_configs = [
                    (
                        "Node 02",
                        "(End Device)",
                        Pos2::new(center.x - 95.0, center.y - 48.0),
                        p.accent_green,
                        "laptop",
                    ),
                    (
                        "Node 03",
                        "(End Device)",
                        Pos2::new(center.x - 95.0, center.y + 48.0),
                        p.accent_purple,
                        "thermometer",
                    ),
                    (
                        "Node 04",
                        "(End Device)",
                        Pos2::new(center.x + 95.0, center.y - 48.0),
                        p.accent_orange,
                        "plant",
                    ),
                    (
                        "Node 05",
                        "(End Device)",
                        Pos2::new(center.x + 95.0, center.y + 48.0),
                        p.accent,
                        "droplet",
                    ),
                ];

                // Draw dotted links from nodes to gateway
                for &(_name, _sub, pos, col, _icon) in &node_configs {
                    // Dotted line simulation using dashed segments
                    let steps = 14;
                    for s in 0..steps {
                        if s % 2 == 0 {
                            let t1 = s as f32 / steps as f32;
                            let t2 = (s as f32 + 0.6) / steps as f32;
                            let p1 = Pos2::new(
                                pos.x + (center.x - pos.x) * t1,
                                pos.y + (center.y - pos.y) * t1,
                            );
                            let p2 = Pos2::new(
                                pos.x + (center.x - pos.x) * t2,
                                pos.y + (center.y - pos.y) * t2,
                            );
                            painter.line_segment(
                                [p1, p2],
                                Stroke::new(1.2, Color32::from_rgb(34, 46, 76)),
                            );
                        }
                    }

                    // Animate packet dot along line
                    let pulse_progress = ((virtual_time_ms as f32 * 0.001) % 1.0).clamp(0.0, 1.0);
                    let pulse_pos = Pos2::new(
                        pos.x + (center.x - pos.x) * pulse_progress,
                        pos.y + (center.y - pos.y) * pulse_progress,
                    );
                    painter.circle_filled(pulse_pos, 2.5, col);
                }

                // Draw Gateway at Center
                // Glowing cyan outer ring
                painter.circle_stroke(center, 24.0, Stroke::new(2.5, p.accent_blue));
                painter.circle_stroke(
                    center,
                    28.0,
                    Stroke::new(1.0, Color32::from_rgb(0, 140, 255)),
                );
                painter.circle_filled(center, 22.0, Color32::from_rgb(12, 36, 70));
                Icons::draw_antenna(&painter, center, 18.0, p.accent);

                // Gateway label below
                painter.text(
                    Pos2::new(center.x, center.y + 30.0),
                    egui::Align2::CENTER_TOP,
                    "Gateway",
                    FontId::proportional(10.5),
                    p.text_primary,
                );
                painter.text(
                    Pos2::new(center.x, center.y + 42.0),
                    egui::Align2::CENTER_TOP,
                    "(Node 01)",
                    FontId::proportional(9.5),
                    p.accent_blue,
                );

                // Draw the 4 End Nodes
                for &(name, sub, pos, col, icon) in &node_configs {
                    // Outer glowing ring
                    painter.circle_stroke(pos, 17.0, Stroke::new(2.0, col));
                    painter.circle_stroke(
                        pos,
                        20.0,
                        Stroke::new(
                            0.8,
                            Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 70),
                        ),
                    );
                    painter.circle_filled(pos, 15.0, Color32::from_rgb(14, 20, 36));

                    // Vector Icon inside node
                    match icon {
                        "laptop" => Icons::draw_laptop(&painter, pos, 15.0, col),
                        "thermometer" => Icons::draw_thermometer(&painter, pos, 15.0, col),
                        "plant" => Icons::draw_plant(&painter, pos, 15.0, col),
                        "droplet" => Icons::draw_droplet(&painter, pos, 15.0, col),
                        _ => {}
                    }

                    // Name and subtitle text
                    let is_left = pos.x < center.x;
                    let text_x = if is_left { pos.x - 22.0 } else { pos.x + 22.0 };
                    let align = if is_left {
                        egui::Align2::RIGHT_CENTER
                    } else {
                        egui::Align2::LEFT_CENTER
                    };

                    painter.text(
                        Pos2::new(text_x, pos.y - 5.0),
                        align,
                        name,
                        FontId::proportional(10.5),
                        p.text_primary,
                    );
                    painter.text(
                        Pos2::new(text_x, pos.y + 6.0),
                        align,
                        sub,
                        FontId::proportional(9.0),
                        p.text_disabled,
                    );
                }
            });
    }
}
