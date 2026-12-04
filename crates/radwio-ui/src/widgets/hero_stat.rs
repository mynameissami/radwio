use crate::icons::Icons;
use crate::theme::{Theme, ThemeMode};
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
        let is_light = Theme::mode() == ThemeMode::Light;
        let (tile_bg, tile_border, icon_tint) = if is_light {
            (
                Color32::from_rgba_unmultiplied(
                    sparkline_color.r(),
                    sparkline_color.g(),
                    sparkline_color.b(),
                    28,
                ),
                Color32::from_rgba_unmultiplied(
                    sparkline_color.r(),
                    sparkline_color.g(),
                    sparkline_color.b(),
                    110,
                ),
                sparkline_color,
            )
        } else {
            (p.bg_raised, p.border, p.text_primary)
        };

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                // Consistent card height keeps hero tiles aligned across a row.
                ui.set_min_size(egui::Vec2::new(ui.available_width(), 104.0));

                ui.horizontal(|ui| {
                    // Monochrome dark-black in Dark Mode; vibrant tinted accent tile in Light Mode
                    Frame::new()
                        .fill(tile_bg)
                        .stroke(Stroke::new(1.0, tile_border))
                        .corner_radius(7)
                        .inner_margin(Margin::same(5))
                        .show(ui, |ui| {
                            Icons::show_icon_box(
                                ui,
                                icon,
                                16.0,
                                icon_tint,
                                Color32::TRANSPARENT,
                                0,
                            );
                        });
                    ui.add_space(6.0);

                    ui.vertical(|ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(label).size(10.5).color(p.text_secondary),
                            )
                            .truncate(),
                        );
                        ui.label(
                            RichText::new(value)
                                .size(18.0)
                                .strong()
                                .family(egui::FontFamily::Monospace)
                                .color(p.text_primary),
                        );
                    });
                });

                ui.add_space(4.0);

                // Delta + subtitle below the value (reserve line for alignment)
                ui.horizontal(|ui| {
                    ui.set_min_height(14.0);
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
                        ui.add(
                            egui::Label::new(RichText::new(delta_text).size(10.0).color(delta_col))
                                .truncate(),
                        );
                    } else {
                        ui.label(RichText::new(" ").size(10.0).color(p.text_secondary));
                    }
                });

                ui.add_space(6.0);

                // Sparkline wave graphs retain their distinct series colors
                let w = ui.available_width().max(60.0);
                draw_sparkline(ui, w, 18.0, sparkline_color, 35, sparkline_data);
            });
    }
}
