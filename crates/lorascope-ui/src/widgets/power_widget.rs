use crate::icons::Icons;
use crate::theme::Theme;
use crate::widgets::sparkline::draw_sparkline;
use egui::{Color32, CursorIcon, Frame, Margin, RichText, Stroke, Ui};
use lorascope_import::PPK2Dataset;

pub struct PowerWidget;

impl PowerWidget {
    pub fn show(ui: &mut Ui, ppk2_dataset: Option<&PPK2Dataset>, on_view_details: &mut bool) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    Icons::show_icon_box(ui, "bolt", 15.0, p.text_primary, Color32::TRANSPARENT, 0);
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("Power Analysis")
                            .size(13.5)
                            .strong()
                            .color(p.text_primary),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (badge_label, badge_col, badge_bg) = if ppk2_dataset.is_some() {
                            ("PPK2 Loaded", p.ok, Color32::from_rgb(10, 32, 20))
                        } else {
                            ("No PPK2 Data", p.text_secondary, p.bg_raised)
                        };
                        Frame::new()
                            .fill(badge_bg)
                            .stroke(Stroke::new(1.0, badge_col))
                            .corner_radius(4)
                            .inner_margin(Margin::symmetric(6, 2))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(badge_label)
                                        .size(9.5)
                                        .strong()
                                        .color(badge_col),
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
                let current_text = match ppk2_dataset {
                    Some(ds) => format!("{:.2} mA", ds.average_current_ma),
                    None => "— mA".to_string(),
                };
                ui.label(
                    RichText::new(current_text)
                        .size(18.0)
                        .strong()
                        .family(egui::FontFamily::Monospace)
                        .color(p.text_primary),
                );

                ui.add_space(4.0);

                // Sparkline / waveform keeps vivid cyan curve
                if let Some(ds) = ppk2_dataset {
                    let wave = ds.normalized_waveform(24);
                    if wave.len() >= 2 {
                        draw_sparkline(
                            ui,
                            ui.available_width().max(80.0),
                            22.0,
                            p.accent,
                            40,
                            &wave,
                        );
                    }
                } else {
                    let baseline = [0.05_f32; 8];
                    draw_sparkline(
                        ui,
                        ui.available_width().max(80.0),
                        22.0,
                        p.text_disabled,
                        15,
                        &baseline,
                    );
                }

                ui.add_space(4.0);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let link_label = if ppk2_dataset.is_some() {
                        "View Details ->"
                    } else {
                        "Import CSV ->"
                    };
                    if ui
                        .add(
                            egui::Label::new(
                                RichText::new(link_label).size(11.0).color(p.text_primary),
                            )
                            .sense(egui::Sense::click()),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        *on_view_details = true;
                    }
                });
            });
    }
}
