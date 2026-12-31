// Loss & Duty-Cycle Widget — consumes radwio_analytics::NetworkAnalytics directly (no engine edits).

use crate::theme::Theme;
use crate::widgets::card::{dashboard_card, SP_4, SP_8};
use crate::widgets::{status_pill, Status};
use egui::{Align2, FontId, Pos2, Rect, RichText, Stroke, Ui, Vec2};
use radwio_analytics::NetworkAnalytics;
use radwio_domain::prelude::*;

pub struct LossDutyWidget;

impl LossDutyWidget {
    pub fn show(
        ui: &mut Ui,
        analytics: &NetworkAnalytics,
        regional_band: RegionalBand,
        enforce_duty_cycle: bool,
        card_height: f32,
    ) {
        let p = Theme::p();
        let lb = &analytics.loss_breakdown;
        let total_lost = lb.total();

        let mut right_slot = |ui: &mut Ui| {
            status_pill(
                ui,
                &format!("{total_lost} lost"),
                if total_lost == 0 {
                    Status::Ok
                } else {
                    Status::Warn
                },
            );
        };

        dashboard_card(
            ui,
            "Loss & Duty Cycle",
            card_height,
            Some(&mut right_slot),
            |ui| {
                // ── Section 1: Packet Loss Breakdown by Cause ──
                ui.label(
                    RichText::new("Loss Cause Breakdown")
                        .size(12.0)
                        .strong()
                        .color(p.text_secondary),
                );
                ui.add_space(SP_4);

                let rows = [
                    ("Collision (Co-SF)", lb.collision, p.danger),
                    ("Below Sensitivity / SNR", lb.sensitivity_or_snr, p.warn),
                    ("Duty-Cycle Blocked", lb.duty_cycle_exceeded, p.series[3]),
                    ("Routing / Hop Limit", lb.routing_or_hop_limit, p.series[0]),
                    ("ACK Timeout", lb.ack_timeout, p.series[1]),
                    ("Channel Loss", lb.channel_loss, p.text_muted),
                ];

                let denom = total_lost.max(1) as f32;
                let bar_total_w = ui.available_width().max(80.0);
                if total_lost == 0 {
                    ui.label(
                        RichText::new("No packet losses recorded in this run.")
                            .size(12.0)
                            .color(p.text_muted),
                    );
                } else {
                    for (label, count, color) in rows {
                        let frac = (count as f32 / denom).clamp(0.0, 1.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(label).size(12.0).color(p.text_secondary));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(format!("{count}"))
                                            .size(12.0)
                                            .family(egui::FontFamily::Monospace)
                                            .color(if count > 0 {
                                                p.text_primary
                                            } else {
                                                p.text_muted
                                            }),
                                    );
                                },
                            );
                        });
                        let (bar_rect, _) = ui
                            .allocate_exact_size(Vec2::new(bar_total_w, 5.0), egui::Sense::hover());
                        ui.painter().rect_filled(bar_rect, 2.5, p.track_bg);
                        if count > 0 {
                            let fill_r = Rect::from_min_size(
                                bar_rect.min,
                                Vec2::new((bar_rect.width() * frac).max(3.0), bar_rect.height()),
                            );
                            ui.painter().rect_filled(fill_r, 2.5, color);
                        }
                        ui.add_space(SP_4);
                    }
                }

                ui.add_space(SP_8);
                ui.separator();
                ui.add_space(SP_8);

                // ── Section 2: Duty-Cycle Utilization Gauge (explicit 0% / cap / full-scale labels) ──
                let (peak_name, peak_dc) = analytics
                    .per_node
                    .iter()
                    .max_by(|a, b| {
                        a.duty_cycle_pct
                            .partial_cmp(&b.duty_cycle_pct)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|n| (n.name.as_str(), n.duty_cycle_pct))
                    .unwrap_or(("—", 0.0));

                let cap_pct = regional_band.duty_cycle_limit().map(|f| f * 100.0);

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(regional_band.label())
                            .size(12.0)
                            .strong()
                            .color(p.text_secondary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let dc_color = match cap_pct {
                            Some(cap) if peak_dc >= cap => p.danger,
                            Some(cap) if peak_dc >= cap * 0.75 => p.warn,
                            _ => p.ok,
                        };
                        ui.label(
                            RichText::new(format!("{peak_dc:.2}%"))
                                .size(12.0)
                                .strong()
                                .family(egui::FontFamily::Monospace)
                                .color(dc_color),
                        );
                    });
                });

                ui.add_space(SP_4);

                let gauge_w = ui.available_width().max(80.0);
                let (g_rect, g_resp) =
                    ui.allocate_exact_size(Vec2::new(gauge_w, 10.0), egui::Sense::hover());
                let painter = ui.painter();
                painter.rect_filled(g_rect, 4.0, p.track_bg);

                if let Some(cap) = cap_pct {
                    let full_scale = cap * 1.25;
                    let ratio = (peak_dc / full_scale).clamp(0.0, 1.0) as f32;
                    let fill_col = if peak_dc >= cap {
                        p.danger
                    } else if peak_dc >= cap * 0.75 {
                        p.warn
                    } else {
                        p.ok
                    };
                    if ratio > 0.0 {
                        let fill_r = Rect::from_min_size(
                            g_rect.min,
                            Vec2::new((g_rect.width() * ratio).max(4.0), g_rect.height()),
                        );
                        painter.rect_filled(fill_r, 4.0, fill_col);
                    }
                    // Regulatory cap marker tick at 80% of track width (cap / full_scale)
                    let cap_x = g_rect.left() + g_rect.width() * 0.8;
                    painter.line_segment(
                        [
                            Pos2::new(cap_x, g_rect.top() - 2.0),
                            Pos2::new(cap_x, g_rect.bottom() + 2.0),
                        ],
                        Stroke::new(1.5, p.text_primary),
                    );
                    g_resp.on_hover_text(format!(
                        "Peak node: {peak_name} ({peak_dc:.2}% airtime vs {cap:.1}% cap; full scale {full_scale:.2}%)"
                    ));

                    // Explicit readable scale row directly beneath the gauge bar
                    let (scale_rect, _) =
                        ui.allocate_exact_size(Vec2::new(gauge_w, 16.0), egui::Sense::hover());
                    let scale_font = FontId::monospace(10.5);
                    let painter = ui.painter();
                    painter.text(
                        Pos2::new(scale_rect.left(), scale_rect.top() + 2.0),
                        Align2::LEFT_TOP,
                        "0%",
                        scale_font.clone(),
                        p.text_muted,
                    );
                    painter.text(
                        Pos2::new(
                            cap_x.clamp(scale_rect.left() + 48.0, scale_rect.right() - 80.0),
                            scale_rect.top() + 2.0,
                        ),
                        Align2::CENTER_TOP,
                        format!("{cap:.1}% cap"),
                        scale_font.clone(),
                        p.text_primary,
                    );
                    painter.text(
                        Pos2::new(scale_rect.right(), scale_rect.top() + 2.0),
                        Align2::RIGHT_TOP,
                        format!("{full_scale:.2}%"),
                        scale_font,
                        p.text_muted,
                    );

                    ui.add_space(SP_4);
                    let enforce_lbl = if enforce_duty_cycle {
                        "Enforced"
                    } else {
                        "Advisory"
                    };
                    ui.label(
                        RichText::new(format!(
                            "Peak: {peak_name} · Limit: {cap:.1}% ({enforce_lbl})"
                        ))
                        .size(12.0)
                        .color(p.text_muted),
                    );
                } else {
                    g_resp.on_hover_text(format!(
                        "Peak node: {peak_name} ({peak_dc:.2}% airtime; dwell-time regulated band)"
                    ));
                    ui.add_space(SP_4);
                    ui.label(
                        RichText::new(format!("Peak: {peak_name} · No % DC cap"))
                            .size(12.0)
                            .color(p.text_muted),
                    );
                }
            },
        );
    }
}
