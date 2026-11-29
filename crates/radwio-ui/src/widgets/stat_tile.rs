// stat_tile(ui, label, value, delta) — large monospace value with label and optional delta

use crate::theme::Theme;
use egui::{Color32, RichText, Ui};

pub fn stat_tile(ui: &mut Ui, label: &str, value: &str, delta: Option<&str>) {
    let p = Theme::p();
    crate::widgets::card::card(ui, |ui| {
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(label.to_uppercase())
                    .size(11.0)
                    .strong()
                    .color(p.text_secondary),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(value)
                    .size(24.0)
                    .strong()
                    .color(p.text_primary)
                    .family(egui::FontFamily::Monospace),
            );
            if let Some(d) = delta {
                ui.add_space(2.0);
                let color = if d.starts_with('+') {
                    p.ok
                } else if d.starts_with('-') {
                    p.err
                } else {
                    Color32::from_rgb(154, 166, 181)
                };
                ui.label(RichText::new(d).size(12.0).color(color));
            }
        });
    });
}
