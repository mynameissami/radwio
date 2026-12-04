use crate::icons::Icons;
use crate::theme::Theme;
use egui::{Color32, FontId, Frame, Margin, Pos2, Rect, RichText, Stroke, Ui, Vec2};
use radwio_domain::prelude::*;
use radwio_hardware::HardwareLogEntry;

pub struct PerformanceMetricsChart;

impl PerformanceMetricsChart {
    pub fn show(
        ui: &mut Ui,
        selected_range: &mut usize,
        is_simulation_mode: bool,
        packets: &[Packet],
        virtual_time_ms: u64,
        hardware_logs: &[HardwareLogEntry],
    ) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_min_height(220.0);

                // Header row: require 370px for 1-row side-by-side title and range pills; wrap cleanly to 2 rows if narrower so title never underlaps buttons
                let title = if is_simulation_mode {
                    "Performance Metrics"
                } else {
                    "Hardware I/O Telemetry"
                };

                let avail_w = ui.available_width();
                if avail_w >= 370.0 {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(title)
                                .size(14.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            let ranges = ["24h", "6h", "1h", "15m", "5m", "1m"];
                            let rev_idx = [5, 4, 3, 2, 1, 0];
                            for (label, &idx) in ranges.iter().zip(rev_idx.iter()) {
                                let is_sel = *selected_range == idx;
                                let (bg, border, fg) = if is_sel {
                                    (p.bg_selected, p.text_primary, p.text_primary)
                                } else {
                                    (p.bg_raised, p.border, p.text_secondary)
                                };

                                let resp = ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(*label).size(10.0).color(fg),
                                        )
                                        .fill(bg)
                                        .stroke(Stroke::new(1.0, border))
                                        .corner_radius(4)
                                        .min_size(Vec2::new(22.0, 18.0)),
                                    )
                                    .on_hover_cursor(egui::CursorIcon::PointingHand);

                                if resp.clicked() {
                                    *selected_range = idx;
                                }
                            }
                        });
                    });
                } else {
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(title)
                                .size(14.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            let ranges = ["1m", "5m", "15m", "1h", "6h", "24h"];
                            let fwd_idx = [0, 1, 2, 3, 4, 5];
                            for (label, &idx) in ranges.iter().zip(fwd_idx.iter()) {
                                let is_sel = *selected_range == idx;
                                let (bg, border, fg) = if is_sel {
                                    (p.bg_selected, p.text_primary, p.text_primary)
                                } else {
                                    (p.bg_raised, p.border, p.text_secondary)
                                };

                                let resp = ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(*label).size(10.0).color(fg),
                                        )
                                        .fill(bg)
                                        .stroke(Stroke::new(1.0, border))
                                        .corner_radius(4)
                                        .min_size(Vec2::new(22.0, 18.0)),
                                    )
                                    .on_hover_cursor(egui::CursorIcon::PointingHand);

                                if resp.clicked() {
                                    *selected_range = idx;
                                }
                            }
                        });
                    });
                }

                ui.add_space(4.0);

                // Legend row (honest labels per mode)
                ui.horizontal(|ui| {
                    if is_simulation_mode {
                        Icons::status_dot(ui, p.accent);
                        ui.label(RichText::new("PDR %").size(11.0).color(p.text_secondary));

                        ui.add_space(8.0);
                        Icons::status_dot(ui, p.accent_purple);
                        ui.label(
                            RichText::new("Latency (norm)")
                                .size(11.0)
                                .color(p.text_secondary),
                        );

                        ui.add_space(8.0);
                        Icons::status_dot(ui, p.accent_green);
                        ui.label(
                            RichText::new("Packet Rate")
                                .size(11.0)
                                .color(p.text_secondary),
                        );
                    } else {
                        Icons::status_dot(ui, p.accent);
                        ui.label(
                            RichText::new("TX Commands")
                                .size(11.0)
                                .color(p.text_secondary),
                        );

                        ui.add_space(8.0);
                        Icons::status_dot(ui, p.accent_green);
                        ui.label(
                            RichText::new("RX Responses")
                                .size(11.0)
                                .color(p.text_secondary),
                        );

                        ui.add_space(8.0);
                        Icons::status_dot(ui, p.accent_red);
                        ui.label(RichText::new("Errors").size(11.0).color(p.text_secondary));
                    }
                });

                ui.add_space(6.0);

                let chart_h = if avail_w >= 370.0 { 152.0 } else { 132.0 };
                let (rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), chart_h),
                    egui::Sense::hover(),
                );
                let painter = ui.painter();

                let pad_l = 36.0;
                let pad_r = 26.0;
                let pad_t = 10.0;
                let pad_b = 20.0;

                let plot_rect = Rect::from_min_max(
                    Pos2::new(rect.left() + pad_l, rect.top() + pad_t),
                    Pos2::new(rect.right() - pad_r, rect.bottom() - pad_b),
                );

                let window_ms: u64 = match *selected_range {
                    0 => 60_000,
                    1 => 300_000,
                    2 => 900_000,
                    3 => 3_600_000,
                    4 => 21_600_000,
                    _ => 86_400_000,
                };

                // Gridlines
                let y_levels = [
                    (0.0, "0%"),
                    (0.25, "25%"),
                    (0.50, "50%"),
                    (0.75, "75%"),
                    (1.0, "100%"),
                ];
                for (ratio, l_label) in &y_levels {
                    let y = plot_rect.bottom() - ratio * plot_rect.height();
                    painter.line_segment(
                        [
                            Pos2::new(plot_rect.left(), y),
                            Pos2::new(plot_rect.right(), y),
                        ],
                        Stroke::new(1.0, p.chart_grid),
                    );
                    painter.text(
                        Pos2::new(rect.left() + 2.0, y - 5.0),
                        egui::Align2::LEFT_TOP,
                        if is_simulation_mode { *l_label } else { "" },
                        FontId::proportional(9.5),
                        p.text_disabled,
                    );
                }

                if is_simulation_mode {
                    if packets.is_empty() {
                        painter.text(
                            plot_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "No simulation telemetry yet — click Run Simulation",
                            FontId::proportional(11.5),
                            p.text_disabled,
                        );
                        return;
                    }

                    // Bin real simulation packets into 10 buckets across active window
                    let end_ms = virtual_time_ms
                        .max(packets.last().map(|p| p.created_at_ms).unwrap_or(1000));
                    let span_ms = end_ms.min(window_ms).max(10_000);
                    let start_ms = end_ms.saturating_sub(span_ms);
                    let bins = 10usize;

                    let mut pdr_bins = vec![0.0_f32; bins];
                    let mut lat_bins = vec![0.0_f32; bins];
                    let mut count_bins = vec![0usize; bins];

                    let mut rx_per_bin = vec![0usize; bins];
                    let mut lat_sum_per_bin = vec![0.0_f64; bins];
                    for pk in packets {
                        if pk.created_at_ms < start_ms || pk.created_at_ms > end_ms {
                            continue;
                        }
                        let rel = (pk.created_at_ms - start_ms) as f64 / span_ms as f64;
                        let bi = ((rel * bins as f64).floor() as usize).min(bins - 1);
                        count_bins[bi] += 1;
                        if pk.status == PacketStatus::Delivered {
                            rx_per_bin[bi] += 1;
                            if let (Some(s), Some(e)) =
                                (pk.transmission_start_ms, pk.completed_at_ms)
                            {
                                lat_sum_per_bin[bi] += e.saturating_sub(s) as f64;
                            }
                        }
                    }

                    let max_count = (*count_bins.iter().max().unwrap_or(&1)).max(1) as f32;
                    let mut max_lat = 100.0_f64;
                    for i in 0..bins {
                        if rx_per_bin[i] > 0 {
                            max_lat = max_lat.max(lat_sum_per_bin[i] / rx_per_bin[i] as f64);
                        }
                    }

                    let mut rate_bins = vec![0.0_f32; bins];
                    let mut last_pdr = 0.0_f32;
                    for i in 0..bins {
                        if count_bins[i] > 0 {
                            pdr_bins[i] = rx_per_bin[i] as f32 / count_bins[i] as f32;
                            last_pdr = pdr_bins[i];
                        } else {
                            pdr_bins[i] = last_pdr;
                        }
                        if rx_per_bin[i] > 0 {
                            let avg_l = lat_sum_per_bin[i] / rx_per_bin[i] as f64;
                            lat_bins[i] = (avg_l / max_lat).clamp(0.0, 1.0) as f32;
                        }
                        rate_bins[i] = count_bins[i] as f32 / max_count;
                    }

                    // X-axis real virtual timestamps
                    for i in 0..5 {
                        let ts_ms = start_ms + (span_ms * i as u64) / 4;
                        let secs = ts_ms / 1000;
                        let label = format!("{:02}:{:02}", secs / 60, secs % 60);
                        let x = plot_rect.left() + (i as f32 / 4.0) * plot_rect.width();
                        painter.text(
                            Pos2::new(x, plot_rect.bottom() + 4.0),
                            egui::Align2::CENTER_TOP,
                            label,
                            FontId::proportional(9.5),
                            p.text_disabled,
                        );
                    }

                    Self::draw_series(painter, &plot_rect, &pdr_bins, p.accent);
                    Self::draw_series(painter, &plot_rect, &lat_bins, p.accent_purple);
                    Self::draw_series(painter, &plot_rect, &rate_bins, p.accent_green);
                } else {
                    // Hardware Mode: real serial command/response telemetry only
                    if hardware_logs.is_empty() {
                        painter.text(
                            plot_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "No hardware UART telemetry recorded yet",
                            FontId::proportional(11.5),
                            p.text_disabled,
                        );
                        return;
                    }

                    let bins = 10usize;
                    let mut tx_bins = vec![0.0_f32; bins];
                    let mut rx_bins = vec![0.0_f32; bins];
                    let mut err_bins = vec![0.0_f32; bins];
                    let slice = &hardware_logs[hardware_logs.len().saturating_sub(bins * 4)..];
                    let chunk = (slice.len() / bins).max(1);
                    let mut max_ev = 1.0_f32;
                    for (i, group) in slice.chunks(chunk).take(bins).enumerate() {
                        for e in group {
                            match e.direction.as_str() {
                                "TX" => tx_bins[i] += 1.0,
                                "RX" => rx_bins[i] += 1.0,
                                "ERR" => err_bins[i] += 1.0,
                                _ => {}
                            }
                        }
                        max_ev = max_ev.max(tx_bins[i]).max(rx_bins[i]).max(err_bins[i]);
                    }
                    for i in 0..bins {
                        tx_bins[i] /= max_ev;
                        rx_bins[i] /= max_ev;
                        err_bins[i] /= max_ev;
                    }
                    Self::draw_series(painter, &plot_rect, &tx_bins, p.accent);
                    Self::draw_series(painter, &plot_rect, &rx_bins, p.accent_green);
                    Self::draw_series(painter, &plot_rect, &err_bins, p.accent_red);
                }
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

        for i in 0..points.len() - 1 {
            painter.line_segment([points[i], points[i + 1]], Stroke::new(1.8, color));
        }

        let core_color = Theme::p().chart_point_core;
        for &pt in &points {
            painter.circle_filled(pt, 3.0, color);
            painter.circle_filled(pt, 1.2, core_color);
        }
    }
}
