use crate::theme::Theme;
use egui::{Color32, RichText, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Paused,
    Running,
}

pub struct TopToolbar;

impl TopToolbar {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        playback: &mut PlaybackState,
        speed_factor: &mut f64,
        virtual_time_str: &str,
        on_step: &mut bool,
        on_reset: &mut bool,
        on_batch_run: &mut bool,
        on_save_experiment: &mut bool,
        hardware_connected: bool,
    ) {
        ui.horizontal(|ui| {
            // Mode Indicator
            egui::Frame::new()
                .fill(Theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(4)
                .inner_margin(egui::Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("MODE:")
                            .size(11.0)
                            .color(Theme::TEXT_MUTED)
                            .strong(),
                    );
                    ui.label(
                        RichText::new("Simulation")
                            .size(11.0)
                            .color(Theme::ACCENT_CYAN)
                            .strong(),
                    );
                });

            // Hardware Connection Status Pill
            egui::Frame::new()
                .fill(if hardware_connected {
                    Color32::from_rgb(18, 48, 30)
                } else {
                    Color32::from_rgb(45, 24, 28)
                })
                .stroke(egui::Stroke::new(
                    1.0,
                    if hardware_connected {
                        Theme::ACCENT_GREEN
                    } else {
                        Theme::BORDER_COLOR
                    },
                ))
                .corner_radius(4)
                .inner_margin(egui::Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    let text = if hardware_connected {
                        "● Wio-E5: Connected"
                    } else {
                        "○ Hardware: Disconnected"
                    };
                    let color = if hardware_connected {
                        Theme::ACCENT_GREEN
                    } else {
                        Theme::TEXT_MUTED
                    };
                    ui.label(RichText::new(text).size(11.0).color(color));
                });

            ui.separator();

            // Simulation Playback Controls
            let play_btn_text = if *playback == PlaybackState::Running {
                "⏸ Pause"
            } else {
                "▶ Run"
            };
            let play_btn_color = if *playback == PlaybackState::Running {
                Theme::ACCENT_AMBER
            } else {
                Theme::ACCENT_GREEN
            };

            if ui
                .button(RichText::new(play_btn_text).color(play_btn_color).strong())
                .clicked()
            {
                *playback = match *playback {
                    PlaybackState::Paused => PlaybackState::Running,
                    PlaybackState::Running => PlaybackState::Paused,
                };
            }

            if ui
                .add_enabled(
                    *playback == PlaybackState::Paused,
                    egui::Button::new("⏭ Step"),
                )
                .clicked()
            {
                *on_step = true;
            }

            if ui.button("⏹ Reset").clicked() {
                *on_reset = true;
                *playback = PlaybackState::Paused;
            }

            ui.separator();

            // Playback Speed Selector
            ui.label(RichText::new("Speed:").size(11.0).color(Theme::TEXT_MUTED));
            for &s in &[1.0, 2.0, 5.0, 10.0] {
                let is_current = (*speed_factor - s).abs() < 0.1;
                let text = format!("{:.0}x", s);
                let btn = egui::Button::new(RichText::new(text).color(if is_current {
                    Theme::ACCENT_CYAN
                } else {
                    Theme::TEXT_SECONDARY
                }));
                if ui.add(btn).clicked() {
                    *speed_factor = s;
                }
            }

            // Batch Run Fast-Forward
            if ui
                .button(RichText::new("⚡ Batch Run (100 ev)").color(Theme::ACCENT_PURPLE))
                .clicked()
            {
                *on_batch_run = true;
            }

            ui.separator();

            // Virtual Time Display
            egui::Frame::new()
                .fill(Theme::BG_DARK)
                .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(4)
                .inner_margin(egui::Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("VIRTUAL TIME:")
                            .size(10.0)
                            .color(Theme::TEXT_MUTED),
                    );
                    ui.label(
                        RichText::new(virtual_time_str)
                            .family(egui::FontFamily::Monospace)
                            .size(12.0)
                            .color(Theme::ACCENT_CYAN)
                            .strong(),
                    );
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .button(RichText::new("💾 Save Experiment").color(Theme::TEXT_PRIMARY))
                    .clicked()
                {
                    *on_save_experiment = true;
                }
            });
        });
    }
}
