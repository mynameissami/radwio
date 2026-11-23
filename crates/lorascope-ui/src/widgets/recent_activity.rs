use crate::icons::Icons;
use crate::theme::Theme;
use egui::{Frame, Margin, RichText, Stroke, Ui};

pub struct RecentActivityWidget;

impl RecentActivityWidget {
    pub fn show(ui: &mut Ui) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Recent Activity")
                        .size(14.0)
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(8.0);

                let activities = [
                    ("Packet Received", "14:37:27", p.accent_green),
                    ("Packet Sent", "14:37:27", p.accent_orange),
                    ("Simulation Step", "14:37:26", p.accent_blue),
                    ("Node Online", "14:37:20", p.accent_green),
                ];

                for &(title, time, dot_col) in &activities {
                    ui.horizontal(|ui| {
                        Icons::status_dot(ui, dot_col);
                        ui.add_space(2.0);
                        ui.label(RichText::new(title).size(11.5).color(p.text_primary));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(time)
                                    .size(11.0)
                                    .family(egui::FontFamily::Monospace)
                                    .color(p.text_disabled),
                            );
                        });
                    });
                    ui.add_space(4.0);
                }
            });
    }
}
