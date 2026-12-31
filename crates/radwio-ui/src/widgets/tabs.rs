// Shared UI controls: `tabs`, `segmented`, `toggle_checkbox`, and `format_timestamp_ms`.

use crate::theme::Theme;
use crate::widgets::card::{SP_4, SP_8};
use egui::{CursorIcon, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};

/// Unified underline-accent tab bar for both page-level and panel-level tabs.
pub fn tabs<T: Copy + PartialEq>(ui: &mut Ui, current: &mut T, items: &[(T, &str)]) {
    let p = Theme::p();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = SP_8;
        for &(value, label) in items {
            let selected = *current == value;
            let text_col = if selected {
                p.text_primary
            } else {
                p.text_secondary
            };
            let galley = ui.painter().layout_no_wrap(
                label.to_string(),
                egui::FontId::proportional(12.5),
                text_col,
            );
            let pad_x = SP_8;
            let desired = Vec2::new(galley.size().x + pad_x * 2.0, 28.0);
            let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
            let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

            if resp.hovered() && !selected {
                ui.painter().rect_filled(rect, 5.0, p.bg_hover);
            }
            ui.painter().galley(
                Pos2::new(
                    rect.center().x - galley.size().x * 0.5,
                    rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                text_col,
            );
            if selected {
                let bar = Rect::from_min_max(
                    Pos2::new(rect.left() + SP_4, rect.bottom() - 2.0),
                    Pos2::new(rect.right() - SP_4, rect.bottom()),
                );
                ui.painter().rect_filled(bar, 1.0, p.accent);
            }
            if resp.clicked() {
                *current = value;
            }
        }
    });
}

/// Unified segmented filter control with optional numeric counts and clear selected state.
pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, current: &mut T, items: &[(T, String)]) {
    let p = Theme::p();
    Frame::new()
        .fill(p.bg_base)
        .stroke(Stroke::new(1.0, p.border_subtle))
        .corner_radius(6)
        .inner_margin(Margin::same(2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (value, label) in items {
                    let selected = *current == *value;
                    let (bg, border, fg) = if selected {
                        (p.nav_active_bg, Stroke::new(1.0, p.accent), p.text_primary)
                    } else {
                        (p.transparent, Stroke::NONE, p.text_secondary)
                    };
                    let btn = egui::Button::new(RichText::new(label).size(12.0).strong().color(fg))
                        .wrap_mode(egui::TextWrapMode::Extend)
                        .fill(bg)
                        .stroke(border)
                        .corner_radius(4);
                    let resp = ui.add(btn).on_hover_cursor(CursorIcon::PointingHand);
                    if resp.clicked() {
                        *current = *value;
                    }
                }
            });
        });
}

/// Consistent checkbox with an unmistakable visible box in both checked and unchecked states.
pub fn toggle_checkbox(ui: &mut Ui, checked: &mut bool, label: &str) -> egui::Response {
    let p = Theme::p();
    let box_sz = 15.0;
    let label_galley = ui.painter().layout_no_wrap(
        label.to_string(),
        egui::FontId::proportional(12.5),
        p.text_primary,
    );
    let total_w = box_sz + SP_8 + label_galley.size().x;
    let total_h = box_sz.max(label_galley.size().y).max(20.0);
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(total_w, total_h), Sense::click());
    resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }

    let box_rect = Rect::from_min_size(
        Pos2::new(rect.left(), rect.center().y - box_sz * 0.5),
        Vec2::splat(box_sz),
    );
    let (fill, stroke) = if *checked {
        (p.accent, Stroke::new(1.0, p.accent))
    } else if resp.hovered() {
        (p.bg_hover, Stroke::new(1.2, p.border_bright))
    } else {
        (p.bg_base, Stroke::new(1.2, p.border_bright))
    };
    let painter = ui.painter();
    painter.rect_filled(box_rect, 3.0, fill);
    painter.rect_stroke(box_rect, 3.0, stroke, egui::StrokeKind::Inside);

    if *checked {
        // Crisp checkmark stroke inside box
        let c = box_rect.center();
        let check_stroke = Stroke::new(1.8, p.bg_base);
        painter.line_segment(
            [
                Pos2::new(c.x - 4.0, c.y + 0.2),
                Pos2::new(c.x - 1.2, c.y + 3.0),
            ],
            check_stroke,
        );
        painter.line_segment(
            [
                Pos2::new(c.x - 1.2, c.y + 3.0),
                Pos2::new(c.x + 4.2, c.y - 3.0),
            ],
            check_stroke,
        );
    }

    painter.galley(
        Pos2::new(
            box_rect.right() + SP_8,
            rect.center().y - label_galley.size().y * 0.5,
        ),
        label_galley,
        p.text_primary,
    );
    resp
}

/// Format a packet timestamp safely:
/// - Unix epoch millis (`>= 1_000_000_000_000`) -> local `HH:MM:SS.mmm`
/// - Simulation virtual millis -> `MM:SS.mmm`
pub fn format_timestamp_ms(ts_ms: u64) -> String {
    if ts_ms >= 1_000_000_000_000 {
        if let Some(dt) = chrono::DateTime::from_timestamp_millis(ts_ms as i64) {
            return dt
                .with_timezone(&chrono::Local)
                .format("%H:%M:%S%.3f")
                .to_string();
        }
    }
    let total_secs = ts_ms / 1000;
    let ms = ts_ms % 1000;
    let mins = (total_secs / 60) % 60;
    let secs = total_secs % 60;
    let hours = total_secs / 3600;
    if hours > 0 {
        format!("{hours:02}:{mins:02}:{secs:02}.{ms:03}")
    } else {
        format!("{mins:02}:{secs:02}.{ms:03}")
    }
}
