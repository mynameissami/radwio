// TopToolbar — height ~48, thin bottom border only.
// Layout: [mode pill | hw pill] | [Run | Step | Reset] | [speed segment] | [Batch] || [clock chip] | [Save]

use crate::theme::Theme;
use crate::widgets::{primary_button, provenance_badge, secondary_button, Provenance};
use egui::{Frame, Margin, RichText, Stroke, Ui};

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
        let p = Theme::p();
        ui.set_min_height(48.0);
        ui.horizontal(|ui| {
            // Mode pill + hardware pill
            provenance_badge(ui, Provenance::Simulation);
            ui.add_space(4.0);
            if hardware_connected {
                crate::widgets::status_pill(ui, "Wio-E5 Connected", crate::widgets::Status::Ok);
            } else {
                crate::widgets::status_pill(
                    ui,
                    "Hardware: Offline",
                    crate::widgets::Status::Neutral,
                );
            }

            ui.separator();

            // Playback controls — primary/secondary buttons
            let run_label = if *playback == PlaybackState::Running {
                "Pause"
            } else {
                "Run"
            };
            if primary_button(ui, run_label).clicked() {
                *playback = match *playback {
                    PlaybackState::Paused => PlaybackState::Running,
                    PlaybackState::Running => PlaybackState::Paused,
                };
            }
            if ui
                .add_enabled(
                    *playback == PlaybackState::Paused,
                    egui::Button::new("Step"),
                )
                .clicked()
            {
                *on_step = true;
            }
            if secondary_button(ui, "Reset").clicked() {
                *on_reset = true;
                *playback = PlaybackState::Paused;
            }

            ui.separator();

            // Speed segmented control
            ui.label(RichText::new("Speed").size(12.0).color(p.text_secondary));
            for &s in &[1.0_f64, 2.0, 5.0, 10.0] {
                let selected = (*speed_factor - s).abs() < 0.1;
                let bg = if selected { p.bg_selected } else { p.bg_raised };
                let fg = if selected { p.accent } else { p.text_secondary };
                let resp = Frame::new()
                    .fill(bg)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(4)
                    .inner_margin(Margin::symmetric(10, 4))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("{:.0}x", s))
                                .size(13.0)
                                .color(fg)
                                .strong(),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                    })
                    .inner;
                if resp.clicked() {
                    *speed_factor = s;
                }
            }

            ui.add_space(4.0);
            if secondary_button(ui, "Batch (100 ev)").clicked() {
                *on_batch_run = true;
            }

            ui.separator();

            // Virtual clock chip — monospace, right-aligned group
            Frame::new()
                .fill(p.bg_base)
                .stroke(Stroke::new(1.0, p.border))
                .corner_radius(4)
                .inner_margin(Margin::symmetric(10, 4))
                .show(ui, |ui| {
                    ui.label(RichText::new("CLOCK").size(10.0).color(p.text_disabled));
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(virtual_time_str)
                            .family(egui::FontFamily::Monospace)
                            .size(13.0)
                            .strong()
                            .color(p.accent),
                    );
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if secondary_button(ui, "Save Experiment").clicked() {
                    *on_save_experiment = true;
                }
            });
        });
    }
}
