use egui::{Color32, Pos2, Rect, Stroke, Ui, Vec2};

pub struct Icons;

impl Icons {
    /// Renders a small glowing status dot.
    pub fn status_dot(ui: &mut Ui, color: Color32) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), egui::Sense::hover());
        let painter = ui.painter();
        let center = rect.center();
        // Outer subtle glow
        painter.circle_stroke(
            center,
            4.5,
            Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 60),
            ),
        );
        // Inner solid dot
        painter.circle_filled(center, 3.0, color);
    }

    /// Renders a small status dot with custom radius.
    pub fn draw_dot(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
        painter.circle_stroke(
            center,
            radius + 1.5,
            Stroke::new(
                1.0,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 70),
            ),
        );
        painter.circle_filled(center, radius, color);
    }

    /// Renders a small upward or downward triangle delta indicator.
    pub fn draw_delta_arrow(ui: &mut Ui, is_positive: bool, color: Color32) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(8.0, 10.0), egui::Sense::hover());
        let painter = ui.painter();
        let c = rect.center();
        let half_w = 3.5;
        let half_h = 3.0;

        let points = if is_positive {
            vec![
                Pos2::new(c.x, c.y - half_h),
                Pos2::new(c.x - half_w, c.y + half_h),
                Pos2::new(c.x + half_w, c.y + half_h),
            ]
        } else {
            vec![
                Pos2::new(c.x, c.y + half_h),
                Pos2::new(c.x - half_w, c.y - half_h),
                Pos2::new(c.x + half_w, c.y - half_h),
            ]
        };
        painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
    }

    /// Radio tower antenna icon with radiating waves.
    pub fn draw_antenna(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let stroke = Stroke::new(1.5, color);

        // Mast
        let top = Pos2::new(center.x, center.y - half * 0.85);
        let bottom = Pos2::new(center.x, center.y + half * 0.75);
        painter.line_segment([top, bottom], stroke);

        // Tower legs
        let left_foot = Pos2::new(center.x - half * 0.55, center.y + half * 0.85);
        let right_foot = Pos2::new(center.x + half * 0.55, center.y + half * 0.85);
        let mast_mid = Pos2::new(center.x, center.y - half * 0.1);
        painter.line_segment([mast_mid, left_foot], stroke);
        painter.line_segment([mast_mid, right_foot], stroke);

        // Horizontal crossbars
        let bar_y1 = center.y + half * 0.25;
        let bar_y2 = center.y + half * 0.55;
        painter.line_segment(
            [
                Pos2::new(center.x - half * 0.3, bar_y1),
                Pos2::new(center.x + half * 0.3, bar_y1),
            ],
            stroke,
        );
        painter.line_segment(
            [
                Pos2::new(center.x - half * 0.45, bar_y2),
                Pos2::new(center.x + half * 0.45, bar_y2),
            ],
            stroke,
        );

        // Top emitter dot
        painter.circle_filled(top, 2.0, color);

        // Radio signal wave arcs
        let wave_stroke = Stroke::new(1.2, color);
        for &r in &[half * 0.4, half * 0.7] {
            let left_arc_p1 = Pos2::new(top.x - r * 0.85, top.y - r * 0.5);
            let left_arc_p2 = Pos2::new(top.x - r, top.y);
            let left_arc_p3 = Pos2::new(top.x - r * 0.85, top.y + r * 0.5);
            painter.line_segment([left_arc_p1, left_arc_p2], wave_stroke);
            painter.line_segment([left_arc_p2, left_arc_p3], wave_stroke);

            let right_arc_p1 = Pos2::new(top.x + r * 0.85, top.y - r * 0.5);
            let right_arc_p2 = Pos2::new(top.x + r, top.y);
            let right_arc_p3 = Pos2::new(top.x + r * 0.85, top.y + r * 0.5);
            painter.line_segment([right_arc_p1, right_arc_p2], wave_stroke);
            painter.line_segment([right_arc_p2, right_arc_p3], wave_stroke);
        }
    }

    /// Laptop computer icon for Node 02.
    pub fn draw_laptop(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let stroke = Stroke::new(1.5, color);

        // Screen outline
        let screen_w = half * 1.35;
        let screen_h = half * 0.95;
        let screen_rect = Rect::from_center_size(
            Pos2::new(center.x, center.y - half * 0.22),
            Vec2::new(screen_w, screen_h),
        );
        painter.rect_stroke(screen_rect, 2.0, stroke, egui::StrokeKind::Outside);
        painter.rect_filled(
            screen_rect.shrink(2.0),
            1.0,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 40),
        );

        // Screen display code bar
        painter.line_segment(
            [
                Pos2::new(screen_rect.left() + 4.0, screen_rect.center().y),
                Pos2::new(screen_rect.right() - 4.0, screen_rect.center().y),
            ],
            Stroke::new(1.0, color),
        );

        // Base / keyboard
        let base_w = half * 1.7;
        let base_y = screen_rect.bottom() + 1.5;
        painter.line_segment(
            [
                Pos2::new(center.x - base_w * 0.5, base_y),
                Pos2::new(center.x + base_w * 0.5, base_y),
            ],
            Stroke::new(2.0, color),
        );
    }

    /// Thermometer sensor icon for Node 03.
    pub fn draw_thermometer(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let bulb_radius = half * 0.38;
        let bulb_center = Pos2::new(center.x, center.y + half * 0.35);

        // Bulb
        painter.circle_filled(bulb_center, bulb_radius, color);

        // Stem tube
        let stem_w = half * 0.32;
        let stem_top = center.y - half * 0.75;
        let stem_rect = Rect::from_min_max(
            Pos2::new(center.x - stem_w * 0.5, stem_top),
            Pos2::new(center.x + stem_w * 0.5, bulb_center.y - bulb_radius * 0.3),
        );
        painter.rect_filled(stem_rect, stem_w * 0.5, color);

        // Inner mercury line
        painter.line_segment(
            [
                Pos2::new(center.x, stem_top + 2.0),
                Pos2::new(center.x, bulb_center.y),
            ],
            Stroke::new(1.5, Color32::from_rgb(255, 255, 255)),
        );

        // Tick marks on right
        let tick_x1 = center.x + stem_w * 0.5 + 1.5;
        let tick_x2 = tick_x1 + half * 0.22;
        for i in 0..3 {
            let y = stem_top + 3.0 + i as f32 * (half * 0.3);
            painter.line_segment(
                [Pos2::new(tick_x1, y), Pos2::new(tick_x2, y)],
                Stroke::new(1.2, color),
            );
        }
    }

    /// Plant / Agriculture icon for Node 04.
    pub fn draw_plant(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let stroke = Stroke::new(1.6, color);

        // Stem
        let root = Pos2::new(center.x, center.y + half * 0.75);
        let sprout = Pos2::new(center.x, center.y - half * 0.6);
        painter.line_segment([root, sprout], stroke);

        // Left leaf (curving up-left)
        let leaf_l_tip = Pos2::new(center.x - half * 0.65, center.y - half * 0.25);
        let leaf_l_base = Pos2::new(center.x, center.y + half * 0.1);
        painter.line_segment([leaf_l_base, leaf_l_tip], stroke);
        painter.line_segment(
            [
                leaf_l_tip,
                Pos2::new(center.x - half * 0.25, center.y - half * 0.45),
            ],
            stroke,
        );

        // Right leaf (curving up-right)
        let leaf_r_tip = Pos2::new(center.x + half * 0.65, center.y - half * 0.05);
        let leaf_r_base = Pos2::new(center.x, center.y + half * 0.3);
        painter.line_segment([leaf_r_base, leaf_r_tip], stroke);
        painter.line_segment(
            [
                leaf_r_tip,
                Pos2::new(center.x + half * 0.3, center.y - half * 0.25),
            ],
            stroke,
        );

        // Top budding leaf
        painter.circle_filled(sprout, 2.0, color);
    }

    /// Water droplet icon for Node 05.
    pub fn draw_droplet(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let bulb_c = Pos2::new(center.x, center.y + half * 0.22);
        let bulb_r = half * 0.52;

        // Bottom round droplet body
        painter.circle_filled(bulb_c, bulb_r, color);

        // Upper triangle forming droplet tip
        let top_point = Pos2::new(center.x, center.y - half * 0.75);
        let left_tangent = Pos2::new(bulb_c.x - bulb_r * 0.88, bulb_c.y - bulb_r * 0.3);
        let right_tangent = Pos2::new(bulb_c.x + bulb_r * 0.88, bulb_c.y - bulb_r * 0.3);

        painter.add(egui::Shape::convex_polygon(
            vec![top_point, left_tangent, bulb_c, right_tangent],
            color,
            Stroke::NONE,
        ));

        // Specular highlight reflection inside droplet
        let hl_center = Pos2::new(center.x - bulb_r * 0.3, bulb_c.y - bulb_r * 0.2);
        painter.circle_filled(hl_center, 1.8, Color32::WHITE);
    }

    /// Network mesh icon (Hero Stat 1: Nodes).
    pub fn draw_network_mesh(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let stroke = Stroke::new(1.3, color);

        let c_node = center;
        let n1 = Pos2::new(center.x, center.y - half * 0.7);
        let n2 = Pos2::new(center.x - half * 0.65, center.y + half * 0.45);
        let n3 = Pos2::new(center.x + half * 0.65, center.y + half * 0.45);
        let n4 = Pos2::new(center.x - half * 0.5, center.y - half * 0.3);
        let n5 = Pos2::new(center.x + half * 0.5, center.y - half * 0.3);

        // Connecting lines
        painter.line_segment([c_node, n1], stroke);
        painter.line_segment([c_node, n2], stroke);
        painter.line_segment([c_node, n3], stroke);
        painter.line_segment([n1, n4], stroke);
        painter.line_segment([n1, n5], stroke);
        painter.line_segment([n4, n2], stroke);
        painter.line_segment([n5, n3], stroke);

        // Nodes
        for pt in [c_node, n1, n2, n3, n4, n5] {
            painter.circle_filled(pt, 2.2, color);
        }
    }

    /// Paper plane send icon (Hero Stat 2: Packets Sent).
    pub fn draw_paper_plane(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let tip = Pos2::new(center.x + half * 0.75, center.y - half * 0.65);
        let tail_l = Pos2::new(center.x - half * 0.7, center.y - half * 0.1);
        let tail_b = Pos2::new(center.x - half * 0.1, center.y + half * 0.7);
        let notch = Pos2::new(center.x + half * 0.05, center.y + half * 0.1);

        // Main wing
        painter.add(egui::Shape::convex_polygon(
            vec![tip, tail_l, notch],
            color,
            Stroke::NONE,
        ));

        // Sub wing
        painter.add(egui::Shape::convex_polygon(
            vec![tip, notch, tail_b],
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 180),
            Stroke::NONE,
        ));
    }

    /// Checkmark in circle (Hero Stat 3: Packets Received).
    pub fn draw_check_circle(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        // Outer circle
        painter.circle_stroke(center, half * 0.8, Stroke::new(1.6, color));

        // Checkmark
        let p1 = Pos2::new(center.x - half * 0.42, center.y - half * 0.05);
        let p2 = Pos2::new(center.x - half * 0.1, center.y + half * 0.35);
        let p3 = Pos2::new(center.x + half * 0.45, center.y - half * 0.35);

        let chk_stroke = Stroke::new(2.0, color);
        painter.line_segment([p1, p2], chk_stroke);
        painter.line_segment([p2, p3], chk_stroke);
    }

    /// Shield icon (Hero Stat 4: Delivery Ratio).
    pub fn draw_shield(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let stroke = Stroke::new(1.6, color);

        let top_l = Pos2::new(center.x - half * 0.65, center.y - half * 0.65);
        let top_r = Pos2::new(center.x + half * 0.65, center.y - half * 0.65);
        let mid_l = Pos2::new(center.x - half * 0.65, center.y + half * 0.1);
        let mid_r = Pos2::new(center.x + half * 0.65, center.y + half * 0.1);
        let bottom = Pos2::new(center.x, center.y + half * 0.75);

        painter.line_segment([top_l, top_r], stroke);
        painter.line_segment([top_l, mid_l], stroke);
        painter.line_segment([top_r, mid_r], stroke);
        painter.line_segment([mid_l, bottom], stroke);
        painter.line_segment([mid_r, bottom], stroke);

        // Inner check
        let p1 = Pos2::new(center.x - half * 0.28, center.y - half * 0.05);
        let p2 = Pos2::new(center.x - half * 0.05, center.y + half * 0.22);
        let p3 = Pos2::new(center.x + half * 0.32, center.y - half * 0.2);
        painter.line_segment([p1, p2], Stroke::new(1.8, color));
        painter.line_segment([p2, p3], Stroke::new(1.8, color));
    }

    /// Clock icon (Hero Stat 5: Avg Latency).
    pub fn draw_clock(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let r = half * 0.78;

        // Dial outline
        painter.circle_stroke(center, r, Stroke::new(1.6, color));
        painter.circle_filled(center, 2.0, color);

        // Hour hand (pointing to 2 o'clock)
        let hour_end = Pos2::new(center.x + r * 0.42, center.y - r * 0.38);
        painter.line_segment([center, hour_end], Stroke::new(1.8, color));

        // Minute hand (pointing to 12 o'clock)
        let min_end = Pos2::new(center.x, center.y - r * 0.68);
        painter.line_segment([center, min_end], Stroke::new(1.5, color));
    }

    /// Home icon for Dashboard in navigation sidebar.
    pub fn draw_home(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let stroke = Stroke::new(1.5, color);

        // Roof triangle
        let roof_top = Pos2::new(center.x, center.y - half * 0.7);
        let roof_l = Pos2::new(center.x - half * 0.75, center.y - half * 0.05);
        let roof_r = Pos2::new(center.x + half * 0.75, center.y - half * 0.05);
        painter.line_segment([roof_l, roof_top], stroke);
        painter.line_segment([roof_top, roof_r], stroke);

        // Walls
        let wall_l = Pos2::new(center.x - half * 0.55, center.y + half * 0.65);
        let wall_r = Pos2::new(center.x + half * 0.55, center.y + half * 0.65);
        painter.line_segment(
            [
                Pos2::new(center.x - half * 0.55, center.y - half * 0.05),
                wall_l,
            ],
            stroke,
        );
        painter.line_segment(
            [
                Pos2::new(center.x + half * 0.55, center.y - half * 0.05),
                wall_r,
            ],
            stroke,
        );
        painter.line_segment([wall_l, wall_r], stroke);

        // Door
        let door_top = center.y + half * 0.15;
        let door_rect = Rect::from_min_max(
            Pos2::new(center.x - half * 0.2, door_top),
            Pos2::new(center.x + half * 0.2, center.y + half * 0.65),
        );
        painter.rect_filled(door_rect, 1.0, color);
    }

    /// Signal bars icon for Packet Analyzer.
    pub fn draw_signal_bars(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let bar_w = half * 0.28;
        let spacing = half * 0.18;
        let base_y = center.y + half * 0.65;

        let heights = [half * 0.4, half * 0.7, half * 1.0, half * 1.3];
        for (i, &h) in heights.iter().enumerate() {
            let x = center.x - half * 0.75 + i as f32 * (bar_w + spacing);
            let rect = Rect::from_min_max(Pos2::new(x, base_y - h), Pos2::new(x + bar_w, base_y));
            painter.rect_filled(rect, 1.0, color);
        }
    }

    /// Hardware chip icon for Hardware section.
    pub fn draw_chip(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let stroke = Stroke::new(1.4, color);

        // Central chip body
        let chip_rect = Rect::from_center_size(center, Vec2::new(half * 1.1, half * 1.1));
        painter.rect_stroke(chip_rect, 2.0, stroke, egui::StrokeKind::Outside);
        painter.rect_filled(
            chip_rect.shrink(2.0),
            1.0,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 50),
        );

        // Pins (2 on each side)
        let pin_len = half * 0.25;
        let pin_stroke = Stroke::new(1.3, color);
        for &offset in &[-half * 0.25, half * 0.25] {
            // Left & Right
            painter.line_segment(
                [
                    Pos2::new(chip_rect.left() - pin_len, center.y + offset),
                    Pos2::new(chip_rect.left(), center.y + offset),
                ],
                pin_stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(chip_rect.right(), center.y + offset),
                    Pos2::new(chip_rect.right() + pin_len, center.y + offset),
                ],
                pin_stroke,
            );
            // Top & Bottom
            painter.line_segment(
                [
                    Pos2::new(center.x + offset, chip_rect.top() - pin_len),
                    Pos2::new(center.x + offset, chip_rect.top()),
                ],
                pin_stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x + offset, chip_rect.bottom()),
                    Pos2::new(center.x + offset, chip_rect.bottom() + pin_len),
                ],
                pin_stroke,
            );
        }
    }

    /// Science flask icon for Experiments.
    pub fn draw_flask(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let stroke = Stroke::new(1.5, color);

        let neck_top_l = Pos2::new(center.x - half * 0.22, center.y - half * 0.7);
        let neck_top_r = Pos2::new(center.x + half * 0.22, center.y - half * 0.7);
        let neck_bot_l = Pos2::new(center.x - half * 0.22, center.y - half * 0.2);
        let neck_bot_r = Pos2::new(center.x + half * 0.22, center.y - half * 0.2);

        let base_l = Pos2::new(center.x - half * 0.7, center.y + half * 0.7);
        let base_r = Pos2::new(center.x + half * 0.7, center.y + half * 0.7);

        // Lip
        painter.line_segment(
            [
                Pos2::new(center.x - half * 0.32, neck_top_l.y),
                Pos2::new(center.x + half * 0.32, neck_top_r.y),
            ],
            stroke,
        );
        // Neck
        painter.line_segment([neck_top_l, neck_bot_l], stroke);
        painter.line_segment([neck_top_r, neck_bot_r], stroke);
        // Cone body
        painter.line_segment([neck_bot_l, base_l], stroke);
        painter.line_segment([neck_bot_r, base_r], stroke);
        // Bottom
        painter.line_segment([base_l, base_r], stroke);

        // Liquid line
        let liq_y = center.y + half * 0.25;
        painter.line_segment(
            [
                Pos2::new(center.x - half * 0.45, liq_y),
                Pos2::new(center.x + half * 0.45, liq_y),
            ],
            Stroke::new(1.2, color),
        );
    }

    /// Lightning bolt icon for Power Analysis.
    pub fn draw_bolt(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let p1 = Pos2::new(center.x + half * 0.25, center.y - half * 0.75);
        let p2 = Pos2::new(center.x - half * 0.45, center.y - half * 0.05);
        let p3 = Pos2::new(center.x - half * 0.05, center.y - half * 0.05);
        let p4 = Pos2::new(center.x - half * 0.25, center.y + half * 0.75);
        let p5 = Pos2::new(center.x + half * 0.45, center.y + half * 0.05);
        let p6 = Pos2::new(center.x + half * 0.05, center.y + half * 0.05);

        painter.add(egui::Shape::convex_polygon(
            vec![p1, p2, p3, p4, p5, p6],
            color,
            Stroke::NONE,
        ));
    }

    /// Document / report icon.
    pub fn draw_document(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let stroke = Stroke::new(1.4, color);

        let doc_rect = Rect::from_center_size(center, Vec2::new(half * 1.1, half * 1.4));
        painter.rect_stroke(doc_rect, 2.0, stroke, egui::StrokeKind::Outside);

        // Content lines inside document
        for i in 0..3 {
            let y = doc_rect.top() + half * 0.35 + i as f32 * (half * 0.32);
            let w = if i == 2 { half * 0.45 } else { half * 0.75 };
            painter.line_segment(
                [
                    Pos2::new(doc_rect.left() + half * 0.2, y),
                    Pos2::new(doc_rect.left() + half * 0.2 + w, y),
                ],
                Stroke::new(1.2, color),
            );
        }
    }

    /// Gear / Settings icon.
    pub fn draw_gear(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let r = half * 0.65;
        let stroke = Stroke::new(1.5, color);

        // Inner circle
        painter.circle_stroke(center, r * 0.5, stroke);
        // Outer circle
        painter.circle_stroke(center, r, stroke);

        // 6 gear cogs
        for i in 0..6 {
            let angle = i as f32 * (std::f32::consts::PI / 3.0);
            let p1 = Pos2::new(
                center.x + (r * 0.8) * angle.cos(),
                center.y + (r * 0.8) * angle.sin(),
            );
            let p2 = Pos2::new(
                center.x + (r * 1.15) * angle.cos(),
                center.y + (r * 1.15) * angle.sin(),
            );
            painter.line_segment([p1, p2], Stroke::new(2.2, color));
        }
    }

    /// Helper to render any named icon inside a designated UI box.
    pub fn show_icon_box(
        ui: &mut Ui,
        icon_type: &str,
        size: f32,
        fg_color: Color32,
        bg_color: Color32,
        corner_radius: u8,
    ) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(size, size), egui::Sense::hover());
        let painter = ui.painter();

        if bg_color != Color32::TRANSPARENT {
            painter.rect_filled(rect, corner_radius as f32, bg_color);
        }

        let c = rect.center();
        let icon_sz = size * 0.55;

        match icon_type {
            "antenna" => Self::draw_antenna(painter, c, icon_sz, fg_color),
            "laptop" => Self::draw_laptop(painter, c, icon_sz, fg_color),
            "thermometer" => Self::draw_thermometer(painter, c, icon_sz, fg_color),
            "plant" => Self::draw_plant(painter, c, icon_sz, fg_color),
            "droplet" => Self::draw_droplet(painter, c, icon_sz, fg_color),
            "mesh" => Self::draw_network_mesh(painter, c, icon_sz, fg_color),
            "send" => Self::draw_paper_plane(painter, c, icon_sz, fg_color),
            "check" => Self::draw_check_circle(painter, c, icon_sz, fg_color),
            "shield" => Self::draw_shield(painter, c, icon_sz, fg_color),
            "clock" => Self::draw_clock(painter, c, icon_sz, fg_color),
            "home" => Self::draw_home(painter, c, icon_sz, fg_color),
            "signal" => Self::draw_signal_bars(painter, c, icon_sz, fg_color),
            "chip" => Self::draw_chip(painter, c, icon_sz, fg_color),
            "flask" => Self::draw_flask(painter, c, icon_sz, fg_color),
            "bolt" => Self::draw_bolt(painter, c, icon_sz, fg_color),
            "doc" => Self::draw_document(painter, c, icon_sz, fg_color),
            "gear" => Self::draw_gear(painter, c, icon_sz, fg_color),
            _ => {
                painter.circle_filled(c, icon_sz * 0.35, fg_color);
            }
        }
    }
}
