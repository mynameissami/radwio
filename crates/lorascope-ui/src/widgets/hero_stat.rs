use crate::theme::Theme;
use crate::widgets::sparkline::draw_sparkline;
use egui::{Color32, Frame, Margin, RichText, Stroke, Ui};

pub struct HeroStatTile;

impl HeroStatTile {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        icon: &str,
        icon_color: Color32,
        icon_bg: Color32,
        label: &str,
        value: &str,
        delta_text: &str,
        is_positive: bool,
        sparkline_color: Color32,
        sparkline_data: &[f32],
    ) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        // Icon square box
                        Frame::new()
                            .fill(icon_bg)
                            .stroke(Stroke::new(1.0, icon_color))
                            .corner_radius(6)
                            .inner_margin(Margin::same(6))
                            .show(ui, |ui| {
                                ui.label(RichText::new(icon).size(14.0).color(icon_color));
                            });

                        ui.add_space(4.0);

                        ui.vertical(|ui| {
                            ui.label(RichText::new(label).size(11.0).color(p.text_secondary));
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(value)
                                        .size(20.0)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                ui.add_space(2.0);
                                let delta_col = if is_positive {
                                    p.accent_green
                                } else {
                                    p.accent_purple
                                };
                                ui.label(
                                    RichText::new(delta_text)
                                        .size(10.5)
                                        .strong()
                                        .color(delta_col),
                                );
                            });
                        });
                    });

                    ui.add_space(6.0);

                    // Wave sparkline at the bottom
                    let w = ui.available_width().max(60.0);
                    draw_sparkline(ui, w, 22.0, sparkline_color, 35, sparkline_data);
                });
            });
    }
}
