// Unified button hierarchy:
//   primary_button   — single main CTA per view
//   secondary_button — default raised outlined button
//   danger_button    — destructive / disconnect action
//   ghost_button     — subtle borderless action
//   icon_button      — icon-only button with tooltip

use crate::theme::Theme;
use egui::{CursorIcon, Response, RichText, Ui, WidgetText};

pub fn primary_button(ui: &mut Ui, label: &str) -> Response {
    let p = Theme::p();
    let enabled = ui.is_enabled();
    let (fill, border, text_col) = if enabled {
        (p.accent, p.accent, p.on_accent)
    } else {
        (p.bg_raised, p.border_subtle, p.text_muted)
    };
    let btn = egui::Button::new(RichText::new(label).size(12.5).strong().color(text_col))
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
    let p = Theme::p();
    let enabled = ui.is_enabled();
    let btn = egui::Button::new(label)
        .wrap_mode(egui::TextWrapMode::Extend)
        .fill(p.bg_raised)
        .stroke(egui::Stroke::new(
            1.0,
            if enabled { p.border } else { p.border_subtle },
        ))
        .corner_radius(6);
    let resp = ui.add(btn);
    if enabled {
        resp.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        resp
    }
}

#[allow(dead_code)]
pub fn danger_button(ui: &mut Ui, label: &str) -> Response {
    let p = Theme::p();
    let enabled = ui.is_enabled();
    let (fill, border, text_col) = if enabled {
        (p.status_err_bg, p.status_err_border, p.danger)
    } else {
        (p.bg_card, p.border_subtle, p.text_muted)
    };
    let btn = egui::Button::new(RichText::new(label).size(12.5).strong().color(text_col))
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

#[allow(dead_code)]
pub fn ghost_button(ui: &mut Ui, label: impl Into<WidgetText>) -> Response {
    let p = Theme::p();
    let enabled = ui.is_enabled();
    let btn = egui::Button::new(label)
        .wrap_mode(egui::TextWrapMode::Extend)
        .fill(p.transparent)
        .stroke(egui::Stroke::NONE)
        .corner_radius(6);
    let resp = ui.add(btn);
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
