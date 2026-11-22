use crate::theme::Theme;
use egui::{Color32, Rect, RichText, Stroke, Ui, Vec2};

pub struct MetricTile;

impl MetricTile {
    pub fn show(
        ui: &mut Ui,
        title: &str,
        value: &str,
        subtitle: &str,
        accent: Color32,
        progress: Option<f32>,
    ) {
        egui::Frame::new()
            .fill(Theme::BG_CARD)
            .stroke(Stroke::new(1.0, Theme::BORDER_COLOR))
            .corner_radius(8)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(title.to_uppercase())
                            .size(9.5)
                            .strong()
                            .color(Theme::TEXT_MUTED),
                    );
                    ui.add_space(2.0);
                    ui.label(RichText::new(value).size(24.0).strong().color(accent));

                    if let Some(ratio) = progress {
                        ui.add_space(4.0);
                        let bar_height = 4.0;
                        let bar_width = ui.available_width().max(40.0);
                        let (rect, _) = ui.allocate_exact_size(
                            Vec2::new(bar_width, bar_height),
                            egui::Sense::hover(),
                        );
                        let painter = ui.painter();

                        // Background track
                        painter.rect_filled(rect, 2.0, Color32::from_rgb(30, 36, 48));

                        // Foreground progress
                        let filled_width = (bar_width * ratio.clamp(0.0, 1.0)).max(2.0);
                        let fill_rect =
                            Rect::from_min_size(rect.min, Vec2::new(filled_width, bar_height));
                        painter.rect_filled(fill_rect, 2.0, accent);
                    }

                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(subtitle)
                            .size(10.5)
                            .color(Theme::TEXT_SECONDARY),
                    );
                });
            });
    }
}
