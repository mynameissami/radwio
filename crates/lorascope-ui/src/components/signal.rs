use crate::theme::Theme;
use egui::{Color32, Pos2, Rect, RichText, Ui, Vec2};

pub struct SignalMeter;

impl SignalMeter {
    /// Renders a modern 4-bar RSSI signal icon with text value.
    pub fn show(ui: &mut Ui, rssi_dbm: Option<f32>, snr_db: Option<f32>) {
        ui.horizontal(|ui| {
            if let Some(rssi) = rssi_dbm {
                let bar_count = if rssi >= -70.0 {
                    4
                } else if rssi >= -90.0 {
                    3
                } else if rssi >= -110.0 {
                    2
                } else {
                    1
                };

                let active_color = if bar_count >= 3 {
                    Theme::ACCENT_GREEN
                } else if bar_count == 2 {
                    Theme::ACCENT_AMBER
                } else {
                    Theme::ACCENT_RED
                };

                // Draw 4 mini signal bars
                let (rect, _) = ui.allocate_exact_size(Vec2::new(16.0, 12.0), egui::Sense::hover());
                let painter = ui.painter();
                let bar_width = 3.0;
                let gap = 1.0;

                for i in 0..4 {
                    let h = 3.0 + (i as f32) * 3.0;
                    let x = rect.left() + (i as f32) * (bar_width + gap);
                    let y = rect.bottom() - h;
                    let bar_rect = Rect::from_min_size(Pos2::new(x, y), Vec2::new(bar_width, h));

                    let color = if i < bar_count {
                        active_color
                    } else {
                        Color32::from_rgb(45, 55, 70)
                    };
                    painter.rect_filled(bar_rect, 1.0, color);
                }

                ui.add_space(2.0);
                ui.label(
                    RichText::new(format!("{:.0} dBm", rssi))
                        .size(10.5)
                        .color(active_color),
                );

                if let Some(snr) = snr_db {
                    ui.label(
                        RichText::new(format!("({:+.1} dB)", snr))
                            .size(9.5)
                            .color(Theme::TEXT_MUTED),
                    );
                }
            } else {
                ui.label(RichText::new("—").size(11.0).color(Theme::TEXT_MUTED));
            }
        });
    }
}
