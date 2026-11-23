// TopToolbar — App bar matching reference design:
// [ 📡 LoRaScope v1.0.0 ⌄ | [ ⛯ Simulation ] [ 🔌 Hardware ] ] ... [ ● Ready | 🕒 14:37:28 | — □ ✕ ]

use crate::icons::Icons;
use crate::theme::Theme;
use egui::{Color32, Frame, Margin, RichText, Stroke, Ui};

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
        _speed_factor: &mut f64,
        virtual_time_str: &str,
        _on_step: &mut bool,
        _on_reset: &mut bool,
        _on_batch_run: &mut bool,
        _on_save_experiment: &mut bool,
        _hardware_connected: bool,
        is_simulation_mode: &mut bool,
    ) {
        let p = Theme::p();
        ui.set_min_height(42.0);

        ui.horizontal(|ui| {
            ui.add_space(8.0);

            // 1. App Logo & Version
            Icons::show_icon_box(ui, "antenna", 22.0, p.accent, Color32::TRANSPARENT, 0);
            ui.add_space(2.0);
            ui.label(
                RichText::new("LoRaScope v1.0.0")
                    .size(13.5)
                    .strong()
                    .color(p.text_primary),
            );
            ui.label(RichText::new("v").size(10.5).color(p.text_secondary));

            ui.add_space(16.0);

            // 2. Mode Switcher: [ ⛯ Simulation ] [ 🔌 Hardware ]
            let sim_bg = if *is_simulation_mode {
                p.accent_blue
            } else {
                Color32::from_rgb(16, 22, 38)
            };
            let sim_fg = if *is_simulation_mode {
                Color32::WHITE
            } else {
                p.text_secondary
            };
            let sim_border = if *is_simulation_mode {
                Stroke::new(1.0, Color32::from_rgb(80, 160, 255))
            } else {
                Stroke::new(1.0, p.border)
            };

            let sim_frame = Frame::new()
                .fill(sim_bg)
                .stroke(sim_border)
                .corner_radius(6)
                .inner_margin(Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        Icons::show_icon_box(ui, "chip", 13.0, sim_fg, Color32::TRANSPARENT, 0);
                        ui.add_space(3.0);
                        ui.label(
                            RichText::new("Simulation")
                                .size(11.5)
                                .strong()
                                .color(sim_fg),
                        );
                    });
                });
            if ui
                .interact(
                    sim_frame.response.rect,
                    sim_frame.response.id,
                    egui::Sense::click(),
                )
                .clicked()
            {
                *is_simulation_mode = true;
            }

            ui.add_space(4.0);

            let hw_bg = if !*is_simulation_mode {
                p.accent_blue
            } else {
                Color32::from_rgb(16, 22, 38)
            };
            let hw_fg = if !*is_simulation_mode {
                Color32::WHITE
            } else {
                p.text_secondary
            };
            let hw_border = if !*is_simulation_mode {
                Stroke::new(1.0, Color32::from_rgb(80, 160, 255))
            } else {
                Stroke::new(1.0, p.border)
            };

            let hw_frame = Frame::new()
                .fill(hw_bg)
                .stroke(hw_border)
                .corner_radius(6)
                .inner_margin(Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        Icons::show_icon_box(ui, "chip", 13.0, hw_fg, Color32::TRANSPARENT, 0);
                        ui.add_space(3.0);
                        ui.label(RichText::new("Hardware").size(11.5).color(hw_fg));
                    });
                });
            if ui
                .interact(
                    hw_frame.response.rect,
                    hw_frame.response.id,
                    egui::Sense::click(),
                )
                .clicked()
            {
                *is_simulation_mode = false;
            }

            // Right side of top bar: [ ● Ready | 🕒 14:37:28 | — □ ✕ ]
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(10.0);

                // Window control buttons: x [ ] _
                ui.label(RichText::new("x").size(11.5).color(p.text_disabled));
                ui.add_space(8.0);
                ui.label(RichText::new("[ ]").size(10.5).color(p.text_disabled));
                ui.add_space(8.0);
                ui.label(RichText::new("_").size(12.0).color(p.text_disabled));
                ui.add_space(16.0);

                // Digital Clock
                ui.horizontal(|ui| {
                    Icons::show_icon_box(
                        ui,
                        "clock",
                        13.0,
                        p.text_secondary,
                        Color32::TRANSPARENT,
                        0,
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(virtual_time_str)
                            .family(egui::FontFamily::Monospace)
                            .size(12.5)
                            .color(p.text_primary),
                    );
                });

                ui.add_space(16.0);

                // Status dot: ● Ready
                ui.horizontal(|ui| {
                    let (status_text, status_col) = if *playback == PlaybackState::Running {
                        ("Running", p.accent_blue)
                    } else {
                        ("Ready", p.accent_green)
                    };
                    Icons::status_dot(ui, status_col);
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(status_text)
                            .size(11.5)
                            .strong()
                            .color(status_col),
                    );
                });
            });
        });
    }
}
