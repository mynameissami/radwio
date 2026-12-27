// primary_button  — crisp high-contrast monochrome CTA button (with disabled dim state)
// secondary_button — dark obsidian raised fill, 1px hairline border
// icon_button     — icon-only small button

use crate::theme::Theme;
use egui::{CursorIcon, Response, RichText, Ui, WidgetText};

pub fn primary_button(ui: &mut Ui, label: &str) -> Response {
    let p = Theme::p();
    let enabled = ui.is_enabled();
    let (fill, border, text_col) = if enabled {
        (p.text_primary, p.text_primary, p.bg_base)
    } else {
        // egui applies disabled alpha on top of disabled widgets; avoid double-dimming
        (p.bg_raised, p.border_bright, p.text_secondary)
    };
    let btn = egui::Button::new(RichText::new(label).size(13.0).strong().color(text_col))
        .wrap_mode(egui::TextWrapMode::Extend)
        .fill(fill)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(6);
    let resp = ui.add(btn);
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

pub fn secondary_button(ui: &mut Ui, label: impl Into<WidgetText>) -> Response {
    let enabled = ui.is_enabled();
    let resp = ui.add(egui::Button::new(label).wrap_mode(egui::TextWrapMode::Extend));
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

pub fn icon_button(ui: &mut Ui, icon: &str, tooltip: &str) -> Response {
    let enabled = ui.is_enabled();
    let resp = ui
        .add(
            egui::Button::new(RichText::new(icon).size(14.0)).wrap_mode(egui::TextWrapMode::Extend),
        )
        .on_hover_text(tooltip);
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}
