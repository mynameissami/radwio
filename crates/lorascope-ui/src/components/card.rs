use crate::theme::Theme;
use egui::{Color32, RichText, Stroke, Ui};

pub struct Card;

impl Card {
    pub fn show<R>(
        ui: &mut Ui,
        title: &str,
        icon: &str,
        accent: Option<Color32>,
        content: impl FnOnce(&mut Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let border_color = accent.unwrap_or(Theme::BORDER_COLOR);
        egui::Frame::new()
            .fill(Theme::BG_CARD)
            .stroke(Stroke::new(1.0, border_color))
            .corner_radius(8)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if !icon.is_empty() {
                        ui.label(RichText::new(icon).size(13.0));
                    }
                    let header_color = accent.unwrap_or(Theme::TEXT_PRIMARY);
                    ui.label(RichText::new(title).size(12.5).strong().color(header_color));
                });
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(6.0);
                content(ui)
            })
    }
}
