// TopToolbar — Breathable dark-black app bar with monochrome icons,
// single Mode Switcher (Simulation vs Hardware), tight non-stretching right chips, and button states.

use crate::icons::Icons;
use crate::theme::Theme;
use egui::{Align, Color32, CursorIcon, Layout, Margin, RichText, Sense, Stroke, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Paused,
    Running,
}

pub struct TopToolbar;

impl TopToolbar {
    pub fn show(
        ui: &mut Ui,
        playback: &mut PlaybackState,
        clock_str: &str,
        hardware_connected: bool,
        is_simulation_mode: &mut bool,
        show_left_panel: &mut bool,
        show_right_panel: &mut bool,
    ) {
        let p = Theme::p();

        // Explicit horizontal centered layout inside padded top frame guarantees equal top/bottom space
        ui.horizontal_centered(|ui| {
            // 1. Monochrome Brand Logo & Version
            Icons::show_icon_box(ui, "antenna", 22.0, p.text_primary, Color32::TRANSPARENT, 0);
            ui.add_space(4.0);
            ui.label(
                RichText::new("radwio")
                    .size(15.0)
                    .strong()
                    .color(p.text_primary),
            );
            ui.label(
                RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                    .size(11.0)
                    .family(egui::FontFamily::Monospace)
                    .color(p.text_disabled),
            );

            ui.add_space(18.0);

            // 2. Single Global Mode Switcher (Simulation vs Hardware) with real hover/active states
            Self::mode_pill(ui, "Simulation", "chip", *is_simulation_mode, || {
                *is_simulation_mode = true;
            });

            ui.add_space(6.0);

            Self::mode_pill(ui, "Hardware", "plug", !*is_simulation_mode, || {
                *is_simulation_mode = false;
            });

            ui.add_space(12.0);

            // Panel visibility toggles (left sidebar & right inspector)
            Self::panel_toggle_btn(
                ui,
                "sidebar",
                *show_left_panel,
                "Toggle Left Navigation Panel",
                || *show_left_panel = !*show_left_panel,
            );
            ui.add_space(4.0);
            Self::panel_toggle_btn(
                ui,
                "panel_right",
                *show_right_panel,
                "Toggle Right Inspector Panel",
                || *show_right_panel = !*show_right_panel,
            );

            // 3. Right side: never nest `with_layout` inside `Frame` inside `right_to_left`
            // (nested `with_layout` expands `Frame` across the entire remaining toolbar width).
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (status_text, dot_col) = if *is_simulation_mode {
                    if *playback == PlaybackState::Running {
                        ("Sim Running", p.accent)
                    } else {
                        ("Sim Ready", p.ok)
                    }
                } else if hardware_connected {
                    ("Wio-E5 Connected", p.ok)
                } else {
                    ("Hardware Offline", p.text_secondary)
                };

                // Rightmost pill (added first in RTL; inner widgets added right-to-left => [dot] label)
                egui::Frame::new()
                    .fill(p.bg_raised)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(6)
                    .inner_margin(Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(status_text)
                                .size(11.5)
                                .strong()
                                .color(p.text_primary),
                        );
                        ui.add_space(4.0);
                        Icons::status_dot(ui, dot_col);
                    });

                ui.add_space(8.0);

                // Clock pill (second in RTL; inner widgets right-to-left => [clock] LOCAL HH:MM:SS)
                egui::Frame::new()
                    .fill(p.bg_raised)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(6)
                    .inner_margin(Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(clock_str)
                                .family(egui::FontFamily::Monospace)
                                .size(11.5)
                                .color(p.text_primary),
                        );
                        ui.add_space(4.0);
                        Icons::show_icon_box(
                            ui,
                            "clock",
                            14.0,
                            p.text_secondary,
                            Color32::TRANSPARENT,
                            0,
                        );
                    });
            });
        });
    }

    fn mode_pill(ui: &mut Ui, label: &str, icon: &str, selected: bool, on_click: impl FnOnce()) {
        let p = Theme::p();
        let desired_size = Vec2::new(108.0, 30.0);
        let (rect, resp) = ui.allocate_exact_size(desired_size, Sense::click());
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

        let (bg, border, fg) = if selected {
            (
                if resp.hovered() {
                    p.bg_hover
                } else {
                    p.bg_selected
                },
                Stroke::new(1.2, p.text_primary),
                p.text_primary,
            )
        } else if resp.is_pointer_button_down_on() {
            (
                p.bg_selected,
                Stroke::new(1.0, p.border_bright),
                p.text_primary,
            )
        } else if resp.hovered() {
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

        let icon_center = egui::Pos2::new(rect.left() + 20.0, rect.center().y);
        match icon {
            "chip" => Icons::draw_chip(painter, icon_center, 15.0, fg),
            "plug" => Icons::draw_plug(painter, icon_center, 15.0, fg),
            _ => {}
        }
        painter.text(
            egui::Pos2::new(rect.left() + 34.0, rect.center().y),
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
        icon: &str,
        active: bool,
        tooltip: &str,
        on_click: impl FnOnce(),
    ) {
        let p = Theme::p();
        let size = Vec2::new(30.0, 30.0);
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
            (p.bg_card, Stroke::new(1.0, p.border), p.text_disabled)
        };

        let painter = ui.painter();
        painter.rect_filled(rect, 6.0, bg);
        painter.rect_stroke(rect, 6.0, border, egui::StrokeKind::Outside);

        match icon {
            "sidebar" => Icons::draw_sidebar_toggle(painter, rect.center(), 15.0, fg),
            "panel_right" => Icons::draw_panel_right(painter, rect.center(), 15.0, fg),
            _ => {}
        }

        let resp = resp.on_hover_text(tooltip);
        if resp.clicked() {
            on_click();
        }
    }
}
