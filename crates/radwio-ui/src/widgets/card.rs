// card(ui, |ui| …) — bg_raised fill, 1px border, r10, 16px padding
// section_header(ui, icon, title, subtitle) — uppercase label row

use crate::theme::Theme;
use egui::{Frame, Margin, RichText, Stroke, Ui};

pub fn card<R>(ui: &mut Ui, content: impl FnOnce(&mut Ui) -> R) -> egui::InnerResponse<R> {
    let p = Theme::p();
    Frame::new()
        .fill(p.bg_raised)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(10)
        .inner_margin(Margin::same(16))
        .show(ui, content)
}

pub fn section_header(ui: &mut Ui, icon: &str, title: &str, subtitle: Option<&str>) {
    let p = Theme::p();
    ui.horizontal(|ui| {
        if !icon.is_empty() {
            ui.label(RichText::new(icon).size(14.0).color(p.text_primary));
        }
        ui.vertical(|ui| {
            ui.label(
                RichText::new(title)
                    .size(14.0)
                    .strong()
                    .color(p.text_primary),
            );
            if let Some(sub) = subtitle {
                ui.label(RichText::new(sub).size(12.0).color(p.text_secondary));
            }
        });
    });
    ui.add_space(8.0);
    ui.separator();
    ui.add_space(8.0);
}
