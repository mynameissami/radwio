use crate::icons::Icons;
use crate::theme::Theme;
use crate::widgets::sparkline::draw_sparkline;
use egui::{Color32, Frame, Margin, RichText, Stroke, Ui};

pub struct HeroStatTile;

impl HeroStatTile {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        icon: &str,
        label: &str,
        value: &str,
        delta_text: &str,
        delta_direction: Option<bool>,
        sparkline_color: Color32,
        sparkline_data: &[f32],
    ) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        // Monochrome dark-black framed icon tile
                        Frame::new()
                            .fill(p.bg_raised)
                            .stroke(Stroke::new(1.0, p.border))
                            .corner_radius(7)
                            .inner_margin(Margin::same(6))
                            .show(ui, |ui| {
                                Icons::show_icon_box(
                                    ui,
                                    icon,
                                    18.0,
                                    p.text_primary,
                                    Color32::TRANSPARENT,
                                    0,
                                );
                            });
                        ui.add_space(4.0);

                        ui.vertical(|ui| {
                            ui.label(RichText::new(label).size(11.0).color(p.text_secondary));
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(value)
                                        .size(19.0)
                                        .strong()
                                        .family(egui::FontFamily::Monospace)
                                        .color(p.text_primary),
                                );
                                ui.add_space(3.0);
                                let delta_col = match delta_direction {
                                    Some(true) => {
                                        Icons::draw_delta_arrow(ui, true, p.accent_green);
                                        p.accent_green
                                    }
                                    Some(false) => {
                                        Icons::draw_delta_arrow(ui, false, p.accent_purple);
                                        p.accent_purple
                                    }
                                    None => p.text_secondary,
                                };
                                if !delta_text.is_empty() {
                                    ui.label(RichText::new(delta_text).size(10.5).color(delta_col));
                                }
                            });
                        });
                    });

                    ui.add_space(4.0);

                    // Sparkline wave graphs retain their distinct series colors
                    let w = ui.available_width().max(60.0);
                    draw_sparkline(ui, w, 18.0, sparkline_color, 35, sparkline_data);
                });
            });
    }
}
