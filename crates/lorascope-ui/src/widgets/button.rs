// primary_button  — accent fill, dark text
// secondary_button — raised fill, border stroke
// icon_button     — icon-only small button

use crate::theme::Theme;
use egui::{Response, RichText, Ui, WidgetText};

pub fn primary_button(ui: &mut Ui, label: &str) -> Response {
    let p = Theme::p();
    let btn = egui::Button::new(
        RichText::new(label)
            .size(14.0)
            .strong()
            .color(egui::Color32::from_rgb(5, 10, 16)),
    )
    .fill(p.accent)
    .stroke(egui::Stroke::NONE)
    .corner_radius(6);
    ui.add(btn)
}

pub fn secondary_button(ui: &mut Ui, label: impl Into<WidgetText>) -> Response {
    ui.button(label)
}

pub fn icon_button(ui: &mut Ui, icon: &str, tooltip: &str) -> Response {
    ui.button(RichText::new(icon).size(14.0))
        .on_hover_text(tooltip)
}
