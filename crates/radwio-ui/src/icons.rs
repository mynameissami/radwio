// Centralized Phosphor Regular icon module + crisp painter-drawn topology role markers.
// Standard icon size scale: 16.0 (inline/controls), 20.0 (KPI/headers), 24.0 (brand/featured).

use crate::theme::Theme;
use egui::{Align2, Color32, FontId, Pos2, RichText, Stroke, Ui, Vec2};
use egui_phosphor::regular as ph;

pub const SIZE_SM: f32 = 16.0;
pub const SIZE_MD: f32 = 20.0;
pub const SIZE_LG: f32 = 24.0;

// Semantic named constants (no raw codepoints at call sites)
pub const DASHBOARD: &str = ph::HOUSE;
pub const TOPOLOGY: &str = ph::SHARE_NETWORK;
pub const SIMULATOR: &str = ph::PLAY;
pub const ANALYZER: &str = ph::CHART_BAR;
pub const EXPERIMENTS: &str = ph::FLASK;
pub const POWER: &str = ph::LIGHTNING;
pub const DEVICES: &str = ph::CPU;
pub const REPORTS: &str = ph::FILE_TEXT;
pub const SETTINGS: &str = ph::GEAR;

pub const ANTENNA: &str = ph::BROADCAST;
pub const PLAY: &str = ph::PLAY;
pub const PAUSE: &str = ph::PAUSE;
pub const STOP: &str = ph::STOP;
pub const RESET: &str = ph::ARROWS_CLOCKWISE;
pub const PLUS: &str = ph::PLUS;
pub const MINUS: &str = ph::MINUS;
pub const PLUG: &str = ph::PLUG;
pub const SCAN: &str = ph::MAGNIFYING_GLASS;
pub const CHECK: &str = ph::CHECK_CIRCLE;
pub const SEND: &str = ph::PAPER_PLANE_TILT;
pub const SHIELD: &str = ph::SHIELD_CHECK;
pub const CLOCK: &str = ph::CLOCK;
pub const WARNING: &str = ph::WARNING;
pub const LOSS: &str = ph::WARNING_CIRCLE;
pub const ERROR: &str = ph::X_CIRCLE;
pub const GAUGE: &str = ph::GAUGE;
pub const NODES: &str = ph::SHARE_NETWORK;
pub const EXPAND: &str = ph::ARROWS_OUT;
pub const DOWNLOAD: &str = ph::DOWNLOAD_SIMPLE;
pub const SIGNAL: &str = ph::CELL_SIGNAL_HIGH;
pub const SIDEBAR_LEFT: &str = ph::SIDEBAR_SIMPLE;
pub const PANEL_RIGHT: &str = ph::SQUARE_HALF;
pub const PANEL_BOTTOM: &str = ph::SQUARE_HALF_BOTTOM;
pub const CARET_DOWN: &str = ph::CARET_DOWN;
pub const ARROW_UP: &str = ph::ARROW_UP;
pub const ARROW_DOWN: &str = ph::ARROW_DOWN;
pub const USB: &str = ph::USB;
pub const CHART: &str = ph::CHART_LINE;
pub const SUN: &str = ph::SUN;
pub const MOON: &str = ph::MOON;
pub const MONITOR: &str = ph::MONITOR;

pub struct Icons;

impl Icons {
    pub fn glyph_for_key(key: &str) -> &'static str {
        match key {
            "home" => DASHBOARD,
            "mesh" => TOPOLOGY,
            "play" => PLAY,
            "pause" => PAUSE,
            "stop" => STOP,
            "reload" => RESET,
            "plus" => PLUS,
            "minus" => MINUS,
            "signal" => ANALYZER,
            "chip" => DEVICES,
            "flask" => EXPERIMENTS,
            "bolt" => POWER,
            "doc" => REPORTS,
            "gear" => SETTINGS,
            "plug" => PLUG,
            "antenna" => ANTENNA,
            "send" => SEND,
            "check" => CHECK,
            "shield" => SHIELD,
            "clock" => CLOCK,
            "download" => DOWNLOAD,
            "loss" => LOSS,
            "gauge" => GAUGE,
            "scan" => SCAN,
            "expand" => EXPAND,
            "warning" => WARNING,
            "error" => ERROR,
            _ => CHART,
        }
    }

    pub fn draw_glyph(
        painter: &egui::Painter,
        center: Pos2,
        glyph: &str,
        size: f32,
        color: Color32,
    ) {
        painter.text(
            center,
            Align2::CENTER_CENTER,
            glyph,
            FontId::proportional(size),
            color,
        );
    }

    pub fn show(ui: &mut Ui, glyph: &str, size: f32, color: Color32) {
        ui.label(RichText::new(glyph).size(size).color(color));
    }

    /// Renders a small glowing status dot using theme alpha helper.
    pub fn status_dot(ui: &mut Ui, color: Color32) {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), egui::Sense::hover());
        let painter = ui.painter();
        let center = rect.center();
        painter.circle_stroke(center, 4.5, Stroke::new(1.0, Theme::with_alpha(color, 70)));
        painter.circle_filled(center, 3.0, color);
    }

    pub fn show_icon_box(
        ui: &mut Ui,
        key: &str,
        size: f32,
        fg_color: Color32,
        bg_color: Color32,
        rounding: u8,
    ) {
        let glyph = Self::glyph_for_key(key);
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
        let painter = ui.painter();
        if bg_color.a() > 0 {
            painter.rect_filled(rect, rounding, bg_color);
        }
        let icon_sz = if bg_color.a() == 0 { size } else { size * 0.72 };
        Self::draw_glyph(painter, rect.center(), glyph, icon_sz, fg_color);
    }

    pub fn draw_delta_arrow(ui: &mut Ui, is_positive: bool, color: Color32) {
        let glyph = if is_positive { ARROW_UP } else { ARROW_DOWN };
        ui.label(RichText::new(glyph).size(12.0).color(color));
    }

    /// Crisp painter-drawn radio tower marker for Topology Gateway nodes (scales sharply at any zoom).
    pub fn draw_antenna(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let half = size * 0.5;
        let stroke = Stroke::new(1.5, color);

        let top = Pos2::new(center.x, center.y - half * 0.72);
        let bottom = Pos2::new(center.x, center.y + half * 0.78);
        painter.line_segment([top, bottom], stroke);

        let left_foot = Pos2::new(center.x - half * 0.5, center.y + half * 0.8);
        let right_foot = Pos2::new(center.x + half * 0.5, center.y + half * 0.8);
        let mast_mid = Pos2::new(center.x, center.y - half * 0.05);
        painter.line_segment([mast_mid, left_foot], stroke);
        painter.line_segment([mast_mid, right_foot], stroke);

        let bar_y = center.y + half * 0.42;
        painter.line_segment(
            [
                Pos2::new(center.x - half * 0.36, bar_y),
                Pos2::new(center.x + half * 0.36, bar_y),
            ],
            stroke,
        );
        painter.circle_filled(top, (size * 0.09).max(1.6), color);

        let wave_stroke = Stroke::new(1.2, Theme::with_alpha(color, 210));
        for &r in &[half * 0.36, half * 0.64] {
            painter.line_segment(
                [
                    Pos2::new(top.x - r * 0.8, top.y - r * 0.48),
                    Pos2::new(top.x - r, top.y),
                ],
                wave_stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(top.x - r, top.y),
                    Pos2::new(top.x - r * 0.8, top.y + r * 0.48),
                ],
                wave_stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(top.x + r * 0.8, top.y - r * 0.48),
                    Pos2::new(top.x + r, top.y),
                ],
                wave_stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(top.x + r, top.y),
                    Pos2::new(top.x + r * 0.8, top.y + r * 0.48),
                ],
                wave_stroke,
            );
        }
    }

    /// Crisp painter-drawn Relay diamond marker glyph.
    pub fn draw_relay_marker(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let h = size * 0.45;
        let pts = vec![
            Pos2::new(center.x, center.y - h),
            Pos2::new(center.x + h, center.y),
            Pos2::new(center.x, center.y + h),
            Pos2::new(center.x - h, center.y),
        ];
        painter.add(egui::Shape::closed_line(pts, Stroke::new(1.5, color)));
        painter.circle_filled(center, (size * 0.1).max(1.8), color);
    }

    /// Crisp painter-drawn End Node dot-and-ring marker glyph.
    pub fn draw_end_node_marker(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        let r = size * 0.34;
        painter.circle_stroke(center, r, Stroke::new(1.4, color));
        painter.circle_filled(center, r * 0.42, color);
    }

    // Compact glyph wrappers for remaining legacy callers
    pub fn draw_expand(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, EXPAND, size, color);
    }
    pub fn draw_chip(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, DEVICES, size, color);
    }
    pub fn draw_plug(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, PLUG, size, color);
    }
    pub fn draw_play(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, PLAY, size, color);
    }
    pub fn draw_pause(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, PAUSE, size, color);
    }
    pub fn draw_stop(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, STOP, size, color);
    }
    pub fn draw_reload(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, RESET, size, color);
    }
    pub fn draw_plus(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, PLUS, size, color);
    }
    pub fn draw_minus(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, MINUS, size, color);
    }
    pub fn draw_gear(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, SETTINGS, size, color);
    }
    pub fn draw_download(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, DOWNLOAD, size, color);
    }
    pub fn draw_signal_bars(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, SIGNAL, size, color);
    }
    pub fn draw_bolt(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, POWER, size, color);
    }
    pub fn draw_home(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, DASHBOARD, size, color);
    }
    pub fn draw_network_mesh(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, TOPOLOGY, size, color);
    }
    pub fn draw_flask(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, EXPERIMENTS, size, color);
    }
    pub fn draw_document(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, REPORTS, size, color);
    }
    pub fn draw_sidebar_toggle(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, SIDEBAR_LEFT, size, color);
    }
    pub fn draw_panel_right(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, PANEL_RIGHT, size, color);
    }
    pub fn draw_panel_bottom(painter: &egui::Painter, center: Pos2, size: f32, color: Color32) {
        Self::draw_glyph(painter, center, PANEL_BOTTOM, size, color);
    }
}
