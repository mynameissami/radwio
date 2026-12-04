use crate::icons::Icons;
use crate::theme::Theme;
use egui::{CursorIcon, Frame, Margin, Pos2, RichText, Sense, Stroke, Ui, Vec2};

pub struct QuickControlsGrid;

impl QuickControlsGrid {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        is_simulation_mode: bool,
        is_running: bool,
        has_sim_activity: bool,
        hardware_connected: bool,
        has_port_configured: bool,
        on_primary_toggle: &mut bool,
        on_secondary_1: &mut bool,
        on_secondary_2: &mut bool,
        on_tile_4: &mut bool,
        on_tile_5: &mut bool,
        on_tile_6: &mut bool,
        on_export: &mut bool,
    ) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Quick Controls")
                        .size(14.0)
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(8.0);

                let tile_h = 54.0;

                if is_simulation_mode {
                    // Row 1: Run/Pause Simulation | Stop | Reset
                    let spacing = 8.0;
                    let avail = ui.available_width().max(120.0);
                    let col_w = ((avail - 2.0 * spacing) / 3.0).max(80.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = spacing;
                        ui.spacing_mut().item_spacing.y = spacing;
                        let (run_icon, run_label) = if is_running {
                            ("pause", "Pause Sim")
                        } else {
                            ("play", "Run Sim")
                        };
                        Self::tile(
                            ui,
                            tile_h,
                            run_icon,
                            run_label,
                            true,
                            true,
                            on_primary_toggle,
                            col_w,
                        );
                        Self::tile(
                            ui,
                            tile_h,
                            "stop",
                            "Stop",
                            false,
                            is_running,
                            on_secondary_1,
                            col_w,
                        );
                        Self::tile(
                            ui,
                            tile_h,
                            "reload",
                            "Reset",
                            false,
                            has_sim_activity,
                            on_secondary_2,
                            col_w,
                        );
                    });

                    ui.add_space(6.0);

                    // Row 2: Add Node | Remove Node | Configure | Export
                    let avail2 = ui.available_width().max(120.0);
                    let col_w4 = if avail2 < 420.0 {
                        ((avail2 - spacing) / 2.0).max(90.0)
                    } else {
                        ((avail2 - 3.0 * spacing) / 4.0).max(80.0)
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = spacing;
                        ui.spacing_mut().item_spacing.y = spacing;
                        Self::tile(
                            ui, tile_h, "plus", "Add Node", false, true, on_tile_4, col_w4,
                        );
                        Self::tile(
                            ui,
                            tile_h,
                            "minus",
                            "Remove Node",
                            false,
                            true,
                            on_tile_5,
                            col_w4,
                        );
                        Self::tile(
                            ui,
                            tile_h,
                            "gear",
                            "Configure",
                            false,
                            true,
                            on_tile_6,
                            col_w4,
                        );
                        Self::tile(
                            ui, tile_h, "download", "Export", false, true, on_export, col_w4,
                        );
                    });
                } else {
                    // Hardware Mode: real device controls
                    let spacing = 8.0;
                    let avail = ui.available_width().max(120.0);
                    let col_w = ((avail - 2.0 * spacing) / 3.0).max(90.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = spacing;
                        ui.spacing_mut().item_spacing.y = spacing;
                        let conn_label = if hardware_connected {
                            "Disconnect"
                        } else {
                            "Connect"
                        };
                        let can_conn = hardware_connected || has_port_configured;
                        Self::tile(
                            ui,
                            tile_h,
                            "plug",
                            conn_label,
                            !hardware_connected && can_conn,
                            can_conn,
                            on_primary_toggle,
                            col_w,
                        );
                        Self::tile(
                            ui,
                            tile_h,
                            "reload",
                            "Scan Ports",
                            false,
                            true,
                            on_secondary_1,
                            col_w,
                        );
                        Self::tile(
                            ui,
                            tile_h,
                            "chip",
                            "Query Info",
                            false,
                            hardware_connected,
                            on_secondary_2,
                            col_w,
                        );

                        ui.add_space(0.0); // keep wrapping behavior predictable
                        Self::tile(
                            ui, tile_h, "signal", "Terminal", false, true, on_tile_4, col_w,
                        );
                        Self::tile(
                            ui,
                            tile_h,
                            "bolt",
                            "Power PPK2",
                            false,
                            true,
                            on_tile_5,
                            col_w,
                        );
                        Self::tile(
                            ui, tile_h, "download", "Export", false, true, on_export, col_w,
                        );
                    });
                }
            });
    }

    #[allow(clippy::too_many_arguments)]
    fn tile(
        ui: &mut Ui,
        tile_h: f32,
        icon: &str,
        label: &str,
        primary: bool,
        enabled: bool,
        triggered: &mut bool,
        col_w: f32,
    ) {
        let p = Theme::p();
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(col_w, tile_h), sense);
        if enabled {
            resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        }

        let (bg, border, fg) = if !enabled {
            (
                p.bg_card,
                Stroke::new(1.0, p.border_subtle),
                p.text_disabled,
            )
        } else if primary {
            if resp.is_pointer_button_down_on() {
                (
                    p.cta_pressed_bg,
                    Stroke::new(1.0, p.text_primary),
                    p.bg_base,
                )
            } else if resp.hovered() {
                (p.cta_hover_bg, Stroke::new(1.0, p.cta_hover_bg), p.bg_base)
            } else {
                (p.text_primary, Stroke::new(1.0, p.text_primary), p.bg_base)
            }
        } else if resp.is_pointer_button_down_on() {
            (
                p.bg_selected,
                Stroke::new(1.0, p.text_primary),
                p.text_primary,
            )
        } else if resp.hovered() {
            (
                p.bg_hover,
                Stroke::new(1.0, p.border_bright),
                p.text_primary,
            )
        } else {
            (p.bg_raised, Stroke::new(1.0, p.border), p.text_secondary)
        };

        let painter = ui.painter();
        painter.rect_filled(rect, 8.0, bg);
        painter.rect_stroke(rect, 8.0, border, egui::StrokeKind::Outside);

        let icon_center = Pos2::new(rect.center().x, rect.center().y - 9.0);
        match icon {
            "play" => Icons::draw_play(painter, icon_center, 15.0, fg),
            "pause" => Icons::draw_pause(painter, icon_center, 15.0, fg),
            "stop" => Icons::draw_stop(painter, icon_center, 14.0, fg),
            "reload" => Icons::draw_reload(painter, icon_center, 15.0, fg),
            "plus" => Icons::draw_plus(painter, icon_center, 15.0, fg),
            "minus" => Icons::draw_minus(painter, icon_center, 15.0, fg),
            "gear" => Icons::draw_gear(painter, icon_center, 15.0, fg),
            "download" => Icons::draw_download(painter, icon_center, 15.0, fg),
            "plug" => Icons::draw_plug(painter, icon_center, 15.0, fg),
            "chip" => Icons::draw_chip(painter, icon_center, 15.0, fg),
            "signal" => Icons::draw_signal_bars(painter, icon_center, 15.0, fg),
            "bolt" => Icons::draw_bolt(painter, icon_center, 15.0, fg),
            _ => {}
        }

        painter.text(
            Pos2::new(rect.center().x, rect.center().y + 11.0),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(11.0),
            fg,
        );

        if enabled && resp.clicked() {
            *triggered = true;
        }
    }
}
