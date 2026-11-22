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
        // Flat card: left accent bar + flat fill, no rounded corners
        let left_bar_color = accent.unwrap_or(Theme::BORDER_COLOR);
        egui::Frame::new()
            .fill(Theme::BG_CARD)
            .stroke(Stroke::new(1.0, Theme::BORDER_COLOR))
            .corner_radius(0)
            .inner_margin(egui::Margin {
                left: 10,
                right: 12,
                top: 10,
                bottom: 10,
            })
            .show(ui, |ui| {
                // Left accent stripe
                let full_rect = ui.available_rect_before_wrap();
                let stripe = egui::Rect::from_min_size(
                    full_rect.min - egui::vec2(10.0, 0.0),
                    egui::vec2(3.0, full_rect.height()),
                );
                ui.painter().rect_filled(stripe, 0.0, left_bar_color);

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
