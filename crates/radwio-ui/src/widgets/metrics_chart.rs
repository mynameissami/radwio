// PerformanceMetricsChart — stacked single-unit plots sharing X-axis with real units,
// color-blind-safe palette (p.series[0..3]), and hover crosshair tooltip.

use crate::theme::Theme;
use crate::widgets::card::{dashboard_card, SP_12, SP_4, SP_8};
use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Stroke, Ui, Vec2};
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
        card_height: f32,
    ) {
        let p = Theme::p();
        let title = if is_simulation_mode {
            "Performance Metrics"
        } else {
            "Hardware I/O Telemetry"
        };

        let draw_range_pills = |ui: &mut Ui, selected_range: &mut usize, rev: bool| {
            let labels = if rev {
                ["24h", "6h", "1h", "15m", "5m", "1m"]
            } else {
                ["1m", "5m", "15m", "1h", "6h", "24h"]
            };
            let idxs = if rev {
                [5, 4, 3, 2, 1, 0]
            } else {
                [0, 1, 2, 3, 4, 5]
            };
            ui.spacing_mut().item_spacing.x = SP_4;
            for (label, idx) in labels.iter().zip(idxs.iter()) {
                let is_sel = *selected_range == *idx;
                let (bg, border, fg) = if is_sel {
                    (p.nav_active_bg, p.accent, p.text_primary)
                } else {
                    (p.bg_raised, p.border, p.text_secondary)
                };
                let resp = ui
                    .add(
                        egui::Button::new(RichText::new(*label).size(11.0).color(fg))
                            .wrap_mode(egui::TextWrapMode::Extend)
                            .fill(bg)
                            .stroke(Stroke::new(1.0, border))
                            .corner_radius(4)
                            .min_size(Vec2::new(26.0, 20.0)),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if resp.clicked() {
                    *selected_range = *idx;
                }
            }
        };

        let put_pills_in_header = ui.available_width() >= 380.0;
        let initial_range = *selected_range;
        let mut hdr_range = initial_range;
        let mut body_range = initial_range;
        let mut header_right = |ui: &mut Ui| {
            draw_range_pills(ui, &mut hdr_range, true);
        };
        let right_slot: Option<&mut dyn FnMut(&mut Ui)> = if put_pills_in_header {
            Some(&mut header_right)
        } else {
            None
        };

        dashboard_card(ui, title, card_height, right_slot, |ui| {
            if !put_pills_in_header {
                ui.horizontal_wrapped(|ui| {
                    draw_range_pills(ui, &mut body_range, false);
                });
                ui.add_space(SP_8);
            }
            let active_range = if put_pills_in_header {
                initial_range
            } else {
                body_range
            };

            let window_ms: u64 = match active_range {
                0 => 60_000,
                1 => 300_000,
                2 => 900_000,
                3 => 3_600_000,
                4 => 21_600_000,
                _ => 86_400_000,
            };

            let total_h = ui.available_height().max(150.0);
            let is_empty = if is_simulation_mode {
                packets.is_empty()
            } else {
                hardware_logs.is_empty()
            };

            if is_empty {
                let (box_rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width().max(80.0), total_h),
                    egui::Sense::hover(),
                );
                ui.painter().rect_filled(box_rect, 6.0, p.bg_base);
                ui.painter().rect_stroke(
                    box_rect,
                    6.0,
                    Stroke::new(1.0, p.border_subtle),
                    egui::StrokeKind::Inside,
                );
                let msg = if is_simulation_mode {
                    "No telemetry yet. Press Run."
                } else {
                    "No hardware telemetry yet."
                };
                let text_rect = box_rect.shrink(SP_12);
                ui.scope_builder(egui::UiBuilder::new().max_rect(text_rect), |ui| {
                    ui.centered_and_justified(|ui| {
                        ui.add(
                            egui::Label::new(RichText::new(msg).size(12.0).color(p.text_muted))
                                .wrap(),
                        );
                    });
                });
                return;
            }

            let (rect, resp) = ui.allocate_exact_size(
                Vec2::new(ui.available_width().max(120.0), total_h),
                egui::Sense::hover(),
            );
            let painter = ui.painter();

            let pad_l = 72.0;
            let pad_r = SP_8;
            let pad_b = 18.0;
            let gap = SP_8;
            let sub_h = ((rect.height() - pad_b - gap * 2.0) / 3.0).max(28.0);

            let plot_w = (rect.width() - pad_l - pad_r).max(40.0);
            let sub_rects = [
                Rect::from_min_size(
                    Pos2::new(rect.left() + pad_l, rect.top()),
                    Vec2::new(plot_w, sub_h),
                ),
                Rect::from_min_size(
                    Pos2::new(rect.left() + pad_l, rect.top() + sub_h + gap),
                    Vec2::new(plot_w, sub_h),
                ),
                Rect::from_min_size(
                    Pos2::new(rect.left() + pad_l, rect.top() + (sub_h + gap) * 2.0),
                    Vec2::new(plot_w, sub_h),
                ),
            ];

            if is_simulation_mode {
                let bins = 12usize;
                let end_ms =
                    virtual_time_ms.max(packets.last().map(|pk| pk.created_at_ms).unwrap_or(1000));
                let span_ms = end_ms.min(window_ms).max(10_000);
                let start_ms = end_ms.saturating_sub(span_ms);

                let mut count_bins = [0usize; 12];
                let mut rx_bins = [0usize; 12];
                let mut lat_sum = [0.0_f64; 12];

                for pk in packets {
                    if pk.created_at_ms < start_ms || pk.created_at_ms > end_ms {
                        continue;
                    }
                    let rel = (pk.created_at_ms - start_ms) as f64 / span_ms as f64;
                    let bi = ((rel * bins as f64).floor() as usize).min(bins - 1);
                    count_bins[bi] += 1;
                    if pk.status == PacketStatus::Delivered {
                        rx_bins[bi] += 1;
                        if let (Some(s), Some(e)) = (pk.transmission_start_ms, pk.completed_at_ms) {
                            lat_sum[bi] += e.saturating_sub(s) as f64;
                        }
                    }
                }

                let mut pdr_vals = [0.0_f32; 12];
                let mut lat_vals = [0.0_f32; 12];
                let mut rate_vals = [0.0_f32; 12];
                let mut last_pdr = 0.0_f32;
                let mut max_lat = 10.0_f32;
                let mut max_rate = 1.0_f32;

                for i in 0..bins {
                    if count_bins[i] > 0 {
                        pdr_vals[i] = (rx_bins[i] as f32 / count_bins[i] as f32) * 100.0;
                        last_pdr = pdr_vals[i];
                    } else {
                        pdr_vals[i] = last_pdr;
                    }
                    if rx_bins[i] > 0 {
                        lat_vals[i] = (lat_sum[i] / rx_bins[i] as f64) as f32;
                        max_lat = max_lat.max(lat_vals[i]);
                    }
                    rate_vals[i] = count_bins[i] as f32;
                    max_rate = max_rate.max(rate_vals[i]);
                }
                let lat_ceil = (max_lat * 1.15).ceil();
                let rate_ceil = (max_rate.max(1.0)).ceil();

                Self::draw_subplot(
                    painter,
                    &sub_rects[0],
                    rect.left(),
                    "PDR",
                    "100%",
                    "0%",
                    &pdr_vals,
                    100.0,
                    p.series[0],
                );
                Self::draw_subplot(
                    painter,
                    &sub_rects[1],
                    rect.left(),
                    "Latency",
                    &format!("{lat_ceil:.0}ms"),
                    "0ms",
                    &lat_vals,
                    lat_ceil,
                    p.series[1],
                );
                Self::draw_subplot(
                    painter,
                    &sub_rects[2],
                    rect.left(),
                    "Pkts/bin",
                    &format!("{rate_ceil:.0}"),
                    "0",
                    &rate_vals,
                    rate_ceil,
                    p.series[2],
                );

                // Shared X-axis virtual timestamps
                for i in 0..5 {
                    let ts_ms = start_ms + (span_ms * i as u64) / 4;
                    let secs = ts_ms / 1000;
                    let label = format!("{:02}:{:02}", secs / 60, secs % 60);
                    let x = sub_rects[2].left() + (i as f32 / 4.0) * sub_rects[2].width();
                    painter.text(
                        Pos2::new(x, sub_rects[2].bottom() + 4.0),
                        if i == 0 {
                            Align2::LEFT_TOP
                        } else if i == 4 {
                            Align2::RIGHT_TOP
                        } else {
                            Align2::CENTER_TOP
                        },
                        label,
                        FontId::monospace(10.5),
                        p.text_muted,
                    );
                }

                // Hover crosshair + raw-unit tooltip
                if let Some(hp) = resp.hover_pos() {
                    if hp.x >= sub_rects[0].left()
                        && hp.x <= sub_rects[0].right()
                        && hp.y >= sub_rects[0].top()
                        && hp.y <= sub_rects[2].bottom()
                    {
                        let t =
                            ((hp.x - sub_rects[0].left()) / sub_rects[0].width()).clamp(0.0, 1.0);
                        let idx = ((t * (bins - 1) as f32).round() as usize).min(bins - 1);
                        let cx = sub_rects[0].left()
                            + (idx as f32 / (bins - 1) as f32) * sub_rects[0].width();
                        painter.line_segment(
                            [
                                Pos2::new(cx, sub_rects[0].top()),
                                Pos2::new(cx, sub_rects[2].bottom()),
                            ],
                            Stroke::new(1.0, Theme::with_alpha(p.text_secondary, 110)),
                        );
                        let bin_ts = start_ms + (span_ms * idx as u64) / (bins as u64 - 1);
                        let secs = bin_ts / 1000;
                        let tip = format!(
                            "t={:02}:{:02}  |  PDR: {:.1}%  |  Latency: {:.1} ms  |  Packets: {}",
                            secs / 60,
                            secs % 60,
                            pdr_vals[idx],
                            lat_vals[idx],
                            count_bins[idx]
                        );
                        resp.on_hover_text(tip);
                    }
                }
            } else {
                let bins = 12usize;
                let mut tx_bins = [0.0_f32; 12];
                let mut rx_bins = [0.0_f32; 12];
                let mut err_bins = [0.0_f32; 12];
                let slice = &hardware_logs[hardware_logs.len().saturating_sub(bins * 4)..];
                let chunk = (slice.len() / bins).max(1);
                let mut max_tx = 1.0_f32;
                let mut max_rx = 1.0_f32;
                let mut max_err = 1.0_f32;
                for (i, group) in slice.chunks(chunk).take(bins).enumerate() {
                    for e in group {
                        match e.direction.as_str() {
                            "TX" => tx_bins[i] += 1.0,
                            "RX" => rx_bins[i] += 1.0,
                            "ERR" => err_bins[i] += 1.0,
                            _ => {}
                        }
                    }
                    max_tx = max_tx.max(tx_bins[i]);
                    max_rx = max_rx.max(rx_bins[i]);
                    max_err = max_err.max(err_bins[i]);
                }
                Self::draw_subplot(
                    painter,
                    &sub_rects[0],
                    rect.left(),
                    "TX Cmds",
                    &format!("{max_tx:.0}"),
                    "0",
                    &tx_bins,
                    max_tx,
                    p.series[0],
                );
                Self::draw_subplot(
                    painter,
                    &sub_rects[1],
                    rect.left(),
                    "RX Resp",
                    &format!("{max_rx:.0}"),
                    "0",
                    &rx_bins,
                    max_rx,
                    p.series[2],
                );
                Self::draw_subplot(
                    painter,
                    &sub_rects[2],
                    rect.left(),
                    "Errors",
                    &format!("{max_err:.0}"),
                    "0",
                    &err_bins,
                    max_err,
                    p.danger,
                );

                // Shared X-axis labels for Hardware I/O Telemetry (oldest -> newest)
                if let (Some(first), Some(last)) = (slice.first(), slice.last()) {
                    let axis_y = sub_rects[2].bottom() + 4.0;
                    let font = FontId::monospace(10.5);
                    painter.text(
                        Pos2::new(sub_rects[2].left(), axis_y),
                        Align2::LEFT_TOP,
                        first.timestamp.format("%H:%M:%S").to_string(),
                        font.clone(),
                        p.text_muted,
                    );
                    painter.text(
                        Pos2::new(sub_rects[2].right(), axis_y),
                        Align2::RIGHT_TOP,
                        last.timestamp.format("%H:%M:%S").to_string(),
                        font,
                        p.text_muted,
                    );
                }
            }
        });
        *selected_range = if put_pills_in_header {
            hdr_range
        } else {
            body_range
        };
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_subplot(
        painter: &egui::Painter,
        rect: &Rect,
        label_left_x: f32,
        title: &str,
        max_label: &str,
        min_label: &str,
        values: &[f32],
        y_max: f32,
        color: Color32,
    ) {
        let p = Theme::p();
        let y_max = y_max.max(0.001);

        // Background strip + baseline
        painter.rect_filled(*rect, 3.0, p.bg_base);
        painter.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0, p.chart_grid),
        );
        painter.line_segment(
            [rect.left_top(), rect.right_top()],
            Stroke::new(0.75, p.chart_grid),
        );

        // Series label and Y-axis bounds live cleanly in the left gutter (never overlapping plotted lines).
        let mono_sm = FontId::monospace(10.0);
        painter.text(
            Pos2::new(label_left_x, rect.center().y),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(10.5),
            color,
        );
        let bound_x = rect.left() - 6.0;
        painter.text(
            Pos2::new(bound_x, rect.top()),
            Align2::RIGHT_TOP,
            max_label,
            mono_sm.clone(),
            p.text_muted,
        );
        painter.text(
            Pos2::new(bound_x, rect.bottom()),
            Align2::RIGHT_BOTTOM,
            min_label,
            mono_sm,
            p.text_muted,
        );

        if values.len() < 2 {
            return;
        }
        let step_x = rect.width() / (values.len() - 1) as f32;
        let pad_y = 3.0;
        let usable_h = (rect.height() - pad_y * 2.0).max(4.0);

        let mut prev: Option<Pos2> = None;
        for (i, &v) in values.iter().enumerate() {
            let norm = (v / y_max).clamp(0.0, 1.0);
            let pt = Pos2::new(
                rect.left() + i as f32 * step_x,
                rect.bottom() - pad_y - norm * usable_h,
            );
            if let Some(p0) = prev {
                painter.line_segment([p0, pt], Stroke::new(1.8, color));
            }
            prev = Some(pt);
        }
    }
}
