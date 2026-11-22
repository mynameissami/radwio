use crate::components::{Badge, BadgeKind};
use crate::theme::Theme;
use egui::{RichText, Stroke, Ui};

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
            // Mode Status Badge
            Badge::dot(ui, "Simulation Mode", BadgeKind::Info);

            // Hardware Connection Status Badge
            if hardware_connected {
                Badge::dot(ui, "Wio-E5: Connected", BadgeKind::Success);
            } else {
                Badge::dot(ui, "Hardware: Disconnected", BadgeKind::Neutral);
            }

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            // Simulation Playback Controls
            let (play_btn_text, play_btn_color) = if *playback == PlaybackState::Running {
                ("⏸  Pause", Theme::ACCENT_AMBER)
            } else {
                ("▶  Run", Theme::ACCENT_GREEN)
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
                    egui::Button::new("⏭  Step"),
                )
                .clicked()
            {
                *on_step = true;
            }

            if ui.button("⏹  Reset").clicked() {
                *on_reset = true;
                *playback = PlaybackState::Paused;
            }

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            // Playback Speed Selector Pills
            ui.label(
                RichText::new("SPEED:")
                    .size(10.0)
                    .strong()
                    .color(Theme::TEXT_MUTED),
            );
            for &s in &[1.0, 2.0, 5.0, 10.0] {
                let is_current = (*speed_factor - s).abs() < 0.1;
                let text = format!("{:.0}x", s);
                let btn = egui::Button::new(RichText::new(text).size(11.0).color(if is_current {
                    Theme::ACCENT_CYAN
                } else {
                    Theme::TEXT_SECONDARY
                }));
                if ui.add(btn).clicked() {
                    *speed_factor = s;
                }
            }

            ui.add_space(4.0);
            // Batch Run Fast-Forward
            if ui
                .button(RichText::new("⚡ Batch (100 ev)").color(Theme::ACCENT_PURPLE))
                .clicked()
            {
                *on_batch_run = true;
            }

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            // Flat virtual clock — inline label, no border frame
            egui::Frame::new()
                .fill(Theme::BG_CARD)
                .stroke(Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(0)
                .inner_margin(egui::Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("CLOCK:")
                            .size(9.5)
                            .strong()
                            .color(Theme::TEXT_MUTED),
                    );
                    ui.label(
                        RichText::new(virtual_time_str)
                            .family(egui::FontFamily::Monospace)
                            .size(12.5)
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
