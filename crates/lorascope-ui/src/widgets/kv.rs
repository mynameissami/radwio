// kv_row(ui, key, value) — left label, right monospace value; use inside a Grid

use crate::theme::Theme;
use egui::{RichText, Ui};

pub fn kv_row(ui: &mut Ui, key: &str, value: &str) {
    let p = Theme::p();
    ui.label(RichText::new(key).size(13.0).color(p.text_secondary));
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.label(
            RichText::new(value)
                .size(13.0)
                .color(p.text_primary)
                .family(egui::FontFamily::Monospace),
        );
    });
    ui.end_row();
}
