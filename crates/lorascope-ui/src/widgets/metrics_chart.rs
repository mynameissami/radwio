use crate::theme::Theme;
use egui::{Color32, FontId, Frame, Margin, Pos2, Rect, RichText, Stroke, Ui, Vec2};

pub struct PerformanceMetricsChart;

impl PerformanceMetricsChart {
    pub fn show(ui: &mut Ui, selected_range: &mut usize) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                // Header row with time range pills
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Performance Metrics")
                            .size(14.0)
                            .strong()
                            .color(p.text_primary),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let ranges = ["24h", "6h", "1h", "15m", "5m", "1m"];
                        let rev_idx = [5, 4, 3, 2, 1, 0];
                        for (label, &idx) in ranges.iter().zip(rev_idx.iter()) {
                            let is_sel = *selected_range == idx;
                            let (bg, fg) = if is_sel {
                                (p.accent_blue, Color32::WHITE)
                            } else {
                                (Color32::TRANSPARENT, p.text_secondary)
                            };

                            let resp = Frame::new()
                                .fill(bg)
                                .corner_radius(4)
                                .inner_margin(Margin::symmetric(6, 2))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(*label).size(11.0).color(fg));
                                });

                            if ui
                                .interact(
                                    resp.response.rect,
                                    resp.response.id,
                                    egui::Sense::click(),
                                )
                                .clicked()
                            {
                                *selected_range = idx;
                            }
                        }
                    });
                });

                ui.add_space(4.0);

                // Legend row
                ui.horizontal(|ui| {
                    ui.label(RichText::new("●").size(10.0).color(p.accent));
                    ui.label(RichText::new("PDR").size(11.0).color(p.text_secondary));

                    ui.add_space(8.0);
                    ui.label(RichText::new("●").size(10.0).color(p.accent_purple));
                    ui.label(RichText::new("Latency").size(11.0).color(p.text_secondary));

                    ui.add_space(8.0);
                    ui.label(RichText::new("●").size(10.0).color(p.accent_green));
                    ui.label(
                        RichText::new("Throughput")
                            .size(11.0)
                            .color(p.text_secondary),
                    );
                });

                ui.add_space(6.0);

                // Chart Canvas
                let chart_h = 160.0;
                let (rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), chart_h),
                    egui::Sense::hover(),
                );
                let painter = ui.painter();

                // Axis margins
                let pad_l = 36.0;
                let pad_r = 30.0;
                let pad_t = 10.0;
                let pad_b = 22.0;

                let plot_rect = Rect::from_min_max(
                    Pos2::new(rect.left() + pad_l, rect.top() + pad_t),
                    Pos2::new(rect.right() - pad_r, rect.bottom() - pad_b),
                );

                // Left Y-axis labels (0%, 25%, 50%, 75%, 100%)
                // Right Y-axis labels (0, 100, 200, 300, 400)
                let y_levels = [
                    (0.0, "0%", "0"),
                    (0.25, "25%", "100"),
                    (0.50, "50%", "200"),
                    (0.75, "75%", "300"),
                    (1.0, "100%", "400"),
                ];

                for (ratio, l_label, r_label) in &y_levels {
                    let y = plot_rect.bottom() - ratio * plot_rect.height();

                    // Dashed or subtle horizontal grid line
                    painter.line_segment(
                        [
                            Pos2::new(plot_rect.left(), y),
                            Pos2::new(plot_rect.right(), y),
                        ],
                        Stroke::new(1.0, Color32::from_rgb(20, 28, 48)),
                    );

                    // Left Y-axis text
                    painter.text(
                        Pos2::new(rect.left() + 2.0, y - 5.0),
                        egui::Align2::LEFT_TOP,
                        *l_label,
                        FontId::proportional(10.0),
                        p.text_disabled,
                    );

                    // Right Y-axis text
                    painter.text(
                        Pos2::new(rect.right() - 2.0, y - 5.0),
                        egui::Align2::RIGHT_TOP,
                        *r_label,
                        FontId::proportional(10.0),
                        p.text_disabled,
                    );
                }

                // X-axis timestamps
                let x_timestamps = ["14:36", "14:36:15", "14:36:30", "14:36:45", "14:37"];
                for (i, &ts) in x_timestamps.iter().enumerate() {
                    let x = plot_rect.left() + (i as f32 / 4.0) * plot_rect.width();
                    painter.text(
                        Pos2::new(x, plot_rect.bottom() + 4.0),
                        egui::Align2::CENTER_TOP,
                        ts,
                        FontId::proportional(9.5),
                        p.text_disabled,
                    );
                }

                // Curve 1: PDR (Cyan near top ~94% to 98%)
                let pdr_data = [
                    0.96, 0.97, 0.95, 0.98, 0.96, 0.97, 0.95, 0.97, 0.96, 0.98, 0.97,
                ];
                Self::draw_series(painter, &plot_rect, &pdr_data, p.accent);

                // Curve 2: Latency (Purple in middle ~50% to 68%)
                let latency_data = [
                    0.52, 0.58, 0.64, 0.60, 0.50, 0.55, 0.65, 0.62, 0.60, 0.58, 0.55,
                ];
                Self::draw_series(painter, &plot_rect, &latency_data, p.accent_purple);

                // Curve 3: Throughput (Green starting 12%, peaking at 38% in center, descending to 12%)
                let throughput_data = [
                    0.12, 0.18, 0.25, 0.32, 0.36, 0.38, 0.35, 0.30, 0.22, 0.16, 0.12,
                ];
                Self::draw_series(painter, &plot_rect, &throughput_data, p.accent_green);
            });
    }

    fn draw_series(painter: &egui::Painter, plot_rect: &Rect, data: &[f32], color: Color32) {
        if data.len() < 2 {
            return;
        }

        let step_x = plot_rect.width() / (data.len() - 1) as f32;
        let mut points = Vec::with_capacity(data.len());

        for (i, &val) in data.iter().enumerate() {
            let x = plot_rect.left() + i as f32 * step_x;
            let y = plot_rect.bottom() - val.clamp(0.0, 1.0) * plot_rect.height();
            points.push(Pos2::new(x, y));
        }

        // Draw line segments
        for i in 0..points.len() - 1 {
            painter.line_segment([points[i], points[i + 1]], Stroke::new(1.8, color));
        }

        // Draw circular dots with halo
        for &pt in &points {
            painter.circle_filled(pt, 3.5, color);
            painter.circle_filled(pt, 1.5, Color32::WHITE);
        }
    }
}
