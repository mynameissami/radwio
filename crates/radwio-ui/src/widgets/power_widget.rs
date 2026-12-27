use crate::theme::Theme;
use crate::widgets::card::{dashboard_card, SP_4, SP_8};
use crate::widgets::sparkline::draw_labeled_sparkline;
use crate::widgets::{status_pill, Status};
use egui::{CursorIcon, RichText, Ui};
use radwio_import::PPK2Dataset;

pub struct PowerWidget;

impl PowerWidget {
    pub fn show(
        ui: &mut Ui,
        ppk2_dataset: Option<&PPK2Dataset>,
        card_height: f32,
        on_view_details: &mut bool,
    ) {
        let p = Theme::p();
        let (badge_label, badge_status) = if ppk2_dataset.is_some() {
            ("PPK2 Loaded", Status::Ok)
        } else {
            ("No Data", Status::Neutral)
        };

        let mut badge_slot = |ui: &mut Ui| {
            status_pill(ui, badge_label, badge_status);
        };

        dashboard_card(
            ui,
            "Power Analysis",
            card_height,
            Some(&mut badge_slot),
            |ui| {
                ui.label(
                    RichText::new("Avg Current")
                        .size(12.0)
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

                ui.add_space(SP_4);

                if let Some(ds) = ppk2_dataset {
                    let wave = ds.normalized_waveform(24);
                    if wave.len() >= 2 {
                        let min_ma = ds.min_current_ma as f32;
                        let max_ma = ds.max_current_ma as f32;
                        let last_ma = ds
                            .samples
                            .last()
                            .map(|s| s.current_ma as f32)
                            .unwrap_or(ds.average_current_ma as f32);
                        draw_labeled_sparkline(
                            ui,
                            ui.available_width().max(80.0),
                            24.0,
                            p.series[0],
                            &wave,
                            &format!("{min_ma:.1}"),
                            &format!("{max_ma:.1}"),
                            &format!("{last_ma:.1} mA"),
                        );
                    }
                } else {
                    ui.add(
                        egui::Label::new(
                            RichText::new("Import a Nordic PPK2 CSV capture to analyze current.")
                                .size(12.0)
                                .color(p.text_muted),
                        )
                        .wrap(),
                    );
                }

                ui.add_space(SP_8);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let link_label = if ppk2_dataset.is_some() {
                        "View Details →"
                    } else {
                        "Import CSV →"
                    };
                    if ui
                        .add(
                            egui::Label::new(RichText::new(link_label).size(12.0).color(p.accent))
                                .sense(egui::Sense::click()),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        *on_view_details = true;
                    }
                });
            },
        );
    }
}
