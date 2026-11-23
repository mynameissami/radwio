use crate::theme::Theme;
use egui::{Color32, Frame, Margin, RichText, Stroke, Ui};

pub struct DeviceStatusWidget;

impl DeviceStatusWidget {
    pub fn show(ui: &mut Ui, is_connected: &mut bool) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Device Status")
                            .size(14.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("✕").size(12.0).color(p.text_disabled));
                    });
                });

                ui.add_space(8.0);

                // Device Title with green checkmark
                ui.horizontal(|ui| {
                    ui.label(RichText::new("✔").size(12.0).color(p.accent_green));
                    ui.label(
                        RichText::new("Wio-E5 Development Kit")
                            .size(13.0)
                            .strong()
                            .color(p.text_primary),
                    );
                });

                ui.add_space(4.0);

                // Connected status pill
                let (badge_text, badge_col, badge_bg) = if *is_connected {
                    ("Connected", p.accent_green, Color32::from_rgb(16, 44, 30))
                } else {
                    (
                        "Disconnected",
                        p.text_secondary,
                        Color32::from_rgb(26, 32, 44),
                    )
                };

                Frame::new()
                    .fill(badge_bg)
                    .stroke(Stroke::new(1.0, badge_col))
                    .corner_radius(4)
                    .inner_margin(Margin::symmetric(8, 2))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(badge_text)
                                .size(10.5)
                                .strong()
                                .color(badge_col),
                        );
                    });

                ui.add_space(8.0);

                // Specs Key-Value Grid
                egui::Grid::new("device_specs_grid")
                    .num_columns(2)
                    .spacing([24.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("Firmware").size(11.0).color(p.text_secondary));
                        ui.label(RichText::new("4.0.11").size(11.0).color(p.text_primary));
                        ui.end_row();

                        ui.label(RichText::new("Mode").size(11.0).color(p.text_secondary));
                        ui.label(RichText::new("LWABP").size(11.0).color(p.text_primary));
                        ui.end_row();

                        ui.label(RichText::new("Region").size(11.0).color(p.text_secondary));
                        ui.label(RichText::new("EU868").size(11.0).color(p.text_primary));
                        ui.end_row();

                        ui.label(
                            RichText::new("Data Rate")
                                .size(11.0)
                                .color(p.text_secondary),
                        );
                        ui.label(
                            RichText::new("DR0 (SF12/BW125)")
                                .size(11.0)
                                .color(p.text_primary),
                        );
                        ui.end_row();
                    });

                ui.add_space(10.0);

                // Disconnect / Connect button
                let btn_text = if *is_connected {
                    "Disconnect"
                } else {
                    "Connect Device"
                };
                let btn_f = Frame::new()
                    .fill(p.bg_raised)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(6)
                    .inner_margin(Margin::symmetric(14, 5))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width() - 8.0);
                        ui.vertical_centered(|ui| {
                            ui.label(RichText::new(btn_text).size(11.5).color(p.text_secondary));
                        });
                    });

                if ui
                    .interact(btn_f.response.rect, btn_f.response.id, egui::Sense::click())
                    .clicked()
                {
                    *is_connected = !*is_connected;
                }
            });
    }
}
