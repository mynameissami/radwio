use crate::icons::Icons;
use crate::theme::Theme;
use crate::widgets::sparkline::draw_sparkline;
use egui::{Color32, Frame, Margin, RichText, Stroke, Ui};

pub struct PowerWidget;

impl PowerWidget {
    pub fn show(ui: &mut Ui, on_view_details: &mut bool) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    Icons::show_icon_box(ui, "bolt", 16.0, p.accent_blue, Color32::TRANSPARENT, 0);
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("Power Analysis")
                            .size(13.5)
                            .strong()
                            .color(p.text_primary),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        Frame::new()
                            .fill(Color32::from_rgb(14, 40, 26))
                            .stroke(Stroke::new(1.0, p.accent_green))
                            .corner_radius(4)
                            .inner_margin(Margin::symmetric(6, 2))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("PPK2 Data Loaded")
                                        .size(9.5)
                                        .strong()
                                        .color(p.accent_green),
                                );
                            });
                    });
                });

                ui.add_space(4.0);

                ui.label(
                    RichText::new("Avg Current")
                        .size(10.5)
                        .color(p.text_secondary),
                );
                ui.label(
                    RichText::new("12.4 mA")
                        .size(18.0)
                        .strong()
                        .color(p.text_primary),
                );

                ui.add_space(4.0);

                // Waveform sparkline in cyan
                let wave_data = [0.2, 0.4, 0.3, 0.7, 0.5, 0.9, 0.6, 0.85, 0.4, 0.6, 0.3, 0.5];
                draw_sparkline(
                    ui,
                    ui.available_width().max(80.0),
                    22.0,
                    p.accent,
                    40,
                    &wave_data,
                );

                ui.add_space(4.0);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Label::new(
                                RichText::new("View Details ->")
                                    .size(11.0)
                                    .color(p.accent_blue),
                            )
                            .sense(egui::Sense::click()),
                        )
                        .clicked()
                    {
                        *on_view_details = true;
                    }
                });
            });
    }
}
