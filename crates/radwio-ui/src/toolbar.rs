// TopToolbar — single home for branding, active experiment, mode switcher, primary CTA,
// clock, panel toggles (with tooltips), and connection/sim status.

use crate::icons::{self, Icons};
use crate::theme::Theme;
use crate::widgets::{status_chip, Status};
use egui::{Align, CursorIcon, Layout, RichText, Sense, Stroke, Ui, Vec2};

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
        clock_str: &str,
        hardware_connected: bool,
        is_simulation_mode: &mut bool,
        active_experiment: &str,
        can_connect_hardware: bool,
        has_sim_activity: bool,
        on_primary_action: &mut bool,
        on_stop: &mut bool,
        on_reset: &mut bool,
        on_open_experiments: &mut bool,
        show_left_panel: &mut bool,
        show_right_panel: &mut bool,
        show_bottom_panel: &mut bool,
    ) {
        let p = Theme::p();

        ui.horizontal_centered(|ui| {
            // 1. Brand Logo & Version
            Icons::show(ui, icons::ANTENNA, icons::SIZE_MD, p.text_primary);
            ui.add_space(4.0);
            ui.label(
                RichText::new("radwio")
                    .size(15.0)
                    .strong()
                    .color(p.text_primary),
            );
            ui.label(
                RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .size(12.0)
                    .family(egui::FontFamily::Monospace)
                    .color(p.text_muted),
            );

            ui.add_space(12.0);

            // 2. Single Global Mode Switcher (Simulation vs Hardware)
            Self::mode_pill(
                ui,
                "Simulation",
                icons::SIMULATOR,
                *is_simulation_mode,
                || {
                    *is_simulation_mode = true;
                },
            );
            ui.add_space(4.0);
            Self::mode_pill(ui, "Hardware", icons::PLUG, !*is_simulation_mode, || {
                *is_simulation_mode = false;
            });

            ui.add_space(10.0);

            // 3. Merged Primary Controls (sole home for Run/Pause, Stop, Reset in Simulation Mode)
            if *is_simulation_mode {
                let is_running = *playback == PlaybackState::Running;
                let (icon, label) = if is_running {
                    (icons::PAUSE, "Pause")
                } else {
                    (icons::PLAY, "Run")
                };
                if Self::primary_cta(ui, icon, label, true) {
                    *on_primary_action = true;
                }
                ui.add_space(4.0);
                if Self::secondary_cta(ui, icons::STOP, "Stop", is_running) {
                    *on_stop = true;
                }
                ui.add_space(4.0);
                if Self::secondary_cta(ui, icons::RESET, "Reset", has_sim_activity) {
                    *on_reset = true;
                }
            } else if hardware_connected {
                if Self::danger_cta(ui, icons::PLUG, "Disconnect", true) {
                    *on_primary_action = true;
                }
            } else if Self::primary_cta(ui, icons::PLUG, "Connect", can_connect_hardware) {
                *on_primary_action = true;
            }

            // 4. Active Experiment selector dropdown (clearly interactive with chevron & hover state)
            if *is_simulation_mode && !active_experiment.trim().is_empty() {
                ui.add_space(8.0);
                let btn = egui::Button::new(
                    RichText::new(format!("{active_experiment}  {}", icons::CARET_DOWN))
                        .size(12.0)
                        .color(p.text_primary),
                )
                .wrap_mode(egui::TextWrapMode::Extend)
                .fill(p.bg_raised)
                .stroke(Stroke::new(1.0, p.border))
                .corner_radius(6);
                if ui
                    .add(btn)
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text("Switch active experiment")
                    .clicked()
                {
                    *on_open_experiments = true;
                }
            }

            // 5. Right side: non-button status chip, clock readout, theme toggle, and layout panel toggles
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (status_text, status_kind) = if *is_simulation_mode {
                    if *playback == PlaybackState::Running {
                        ("Running", Status::Accent)
                    } else {
                        ("Ready", Status::Ok)
                    }
                } else if hardware_connected {
                    ("Connected", Status::Ok)
                } else {
                    ("Offline", Status::Neutral)
                };

                status_chip(ui, status_text, status_kind);

                ui.add_space(10.0);

                // Clock readout (sole home for VIRT / LOCAL clock)
                ui.label(
                    RichText::new(clock_str)
                        .family(egui::FontFamily::Monospace)
                        .size(12.0)
                        .color(p.text_secondary),
                );
                ui.add_space(4.0);
                Icons::show(ui, icons::CLOCK, icons::SIZE_SM, p.text_secondary);

                ui.add_space(10.0);

                // Quick theme cycle button (Dark -> Light -> System)
                let (theme_icon, theme_tip) = match Theme::mode() {
                    crate::theme::ThemeMode::Dark => (
                        icons::MOON,
                        "Theme: Dark Instrument (click to switch to Light Paper)",
                    ),
                    crate::theme::ThemeMode::Light => {
                        (icons::SUN, "Theme: Light Paper (click to switch to System)")
                    }
                    crate::theme::ThemeMode::System => (
                        icons::MONITOR,
                        "Theme: System (click to switch to Dark Instrument)",
                    ),
                };
                Self::panel_toggle_btn(ui, theme_icon, false, theme_tip, || {
                    Theme::set_mode(Theme::mode().cycle());
                });
                ui.add_space(4.0);

                // Panel visibility toggles (visual L→R: left sidebar, right inspector, bottom panel)
                Self::panel_toggle_btn(
                    ui,
                    icons::PANEL_BOTTOM,
                    *show_bottom_panel,
                    "Toggle bottom panel",
                    || *show_bottom_panel = !*show_bottom_panel,
                );
                ui.add_space(4.0);
                Self::panel_toggle_btn(
                    ui,
                    icons::PANEL_RIGHT,
                    *show_right_panel,
                    "Toggle inspector",
                    || *show_right_panel = !*show_right_panel,
                );
                ui.add_space(4.0);
                Self::panel_toggle_btn(
                    ui,
                    icons::SIDEBAR_LEFT,
                    *show_left_panel,
                    "Toggle sidebar",
                    || *show_left_panel = !*show_left_panel,
                );
            });
        });
    }

    fn primary_cta(ui: &mut Ui, glyph: &str, label: &str, enabled: bool) -> bool {
        let p = Theme::p();
        let text = RichText::new(format!("{glyph}  {label}"))
            .size(12.5)
            .strong()
            .color(if enabled { p.on_accent } else { p.text_muted });
        let btn = egui::Button::new(text)
            .wrap_mode(egui::TextWrapMode::Extend)
            .fill(if enabled { p.accent } else { p.bg_raised })
            .stroke(Stroke::new(1.0, if enabled { p.accent } else { p.border }))
            .corner_radius(6)
            .min_size(Vec2::new(82.0, 28.0));
        let mut resp = ui.add_enabled(enabled, btn);
        if enabled {
            resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        }
        resp.clicked()
    }

    fn danger_cta(ui: &mut Ui, glyph: &str, label: &str, enabled: bool) -> bool {
        let p = Theme::p();
        let text = RichText::new(format!("{glyph}  {label}"))
            .size(12.5)
            .strong()
            .color(if enabled { p.danger } else { p.text_muted });
        let btn = egui::Button::new(text)
            .wrap_mode(egui::TextWrapMode::Extend)
            .fill(if enabled { p.status_err_bg } else { p.bg_card })
            .stroke(Stroke::new(
                1.0,
                if enabled {
                    p.status_err_border
                } else {
                    p.border_subtle
                },
            ))
            .corner_radius(6)
            .min_size(Vec2::new(82.0, 28.0));
        let mut resp = ui.add_enabled(enabled, btn);
        if enabled {
            resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        }
        resp.clicked()
    }

    fn secondary_cta(ui: &mut Ui, glyph: &str, label: &str, enabled: bool) -> bool {
        let p = Theme::p();
        let text = RichText::new(format!("{glyph}  {label}"))
            .size(12.0)
            .color(if enabled {
                p.text_primary
            } else {
                p.text_muted
            });
        let btn = egui::Button::new(text)
            .wrap_mode(egui::TextWrapMode::Extend)
            .fill(if enabled { p.bg_raised } else { p.bg_card })
            .stroke(Stroke::new(
                1.0,
                if enabled { p.border } else { p.border_subtle },
            ))
            .corner_radius(6)
            .min_size(Vec2::new(62.0, 28.0));
        let mut resp = ui.add_enabled(enabled, btn);
        if enabled {
            resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        }
        resp.clicked()
    }

    fn mode_pill(ui: &mut Ui, label: &str, glyph: &str, selected: bool, on_click: impl FnOnce()) {
        let p = Theme::p();
        let desired_size = Vec2::new(104.0, 28.0);
        let (rect, resp) = ui.allocate_exact_size(desired_size, Sense::click());
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

        let (bg, border, fg) = if selected {
            (
                if resp.hovered() {
                    p.bg_hover
                } else {
                    p.nav_active_bg
                },
                Stroke::new(1.0, p.accent),
                p.text_primary,
            )
        } else if resp.hovered() || resp.is_pointer_button_down_on() {
            (
                p.bg_hover,
                Stroke::new(1.0, p.border_bright),
                p.text_primary,
            )
        } else {
            (p.bg_card, Stroke::new(1.0, p.border), p.text_secondary)
        };

        let painter = ui.painter();
        painter.rect_filled(rect, 6.0, bg);
        painter.rect_stroke(rect, 6.0, border, egui::StrokeKind::Outside);

        Icons::draw_glyph(
            painter,
            egui::Pos2::new(rect.left() + 18.0, rect.center().y),
            glyph,
            icons::SIZE_SM,
            if selected { p.accent } else { fg },
        );
        painter.text(
            egui::Pos2::new(rect.left() + 32.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(12.5),
            fg,
        );

        if resp.clicked() {
            on_click();
        }
    }

    fn panel_toggle_btn(
        ui: &mut Ui,
        glyph: &str,
        active: bool,
        tooltip: &str,
        on_click: impl FnOnce(),
    ) {
        let p = Theme::p();
        let size = Vec2::new(28.0, 28.0);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

        let (bg, border, fg) = if active {
            (
                if resp.hovered() {
                    p.bg_hover
                } else {
                    p.bg_raised
                },
                Stroke::new(1.0, p.border_bright),
                p.text_primary,
            )
        } else if resp.hovered() {
            (
                p.bg_hover,
                Stroke::new(1.0, p.border_bright),
                p.text_secondary,
            )
        } else {
            (p.bg_card, Stroke::new(1.0, p.border), p.text_muted)
        };

        let painter = ui.painter();
        painter.rect_filled(rect, 6.0, bg);
        painter.rect_stroke(rect, 6.0, border, egui::StrokeKind::Outside);

        Icons::draw_glyph(painter, rect.center(), glyph, icons::SIZE_SM, fg);

        let resp = resp.on_hover_text(tooltip);
        if resp.clicked() {
            on_click();
        }
    }
}
