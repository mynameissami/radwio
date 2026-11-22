use egui::{Color32, CornerRadius, Stroke, Style, Visuals};

pub struct Theme;

impl Theme {
    // Backgrounds — flat, clearly separated layers with no gradient
    pub const BG_VOID: Color32 = Color32::from_rgb(14, 17, 23);
    pub const BG_PANEL: Color32 = Color32::from_rgb(20, 25, 34);
    pub const BG_CARD: Color32 = Color32::from_rgb(26, 32, 44);
    pub const BG_CARD_HOVER: Color32 = Color32::from_rgb(32, 40, 54);

    // Flat accent colors — solid, no neon glow
    pub const ACCENT_CYAN: Color32 = Color32::from_rgb(32, 178, 210);
    pub const ACCENT_BLUE: Color32 = Color32::from_rgb(58, 130, 246);
    pub const ACCENT_GREEN: Color32 = Color32::from_rgb(34, 197, 94);
    pub const ACCENT_AMBER: Color32 = Color32::from_rgb(234, 179, 8);
    pub const ACCENT_RED: Color32 = Color32::from_rgb(239, 68, 68);
    pub const ACCENT_PURPLE: Color32 = Color32::from_rgb(139, 92, 246);

    // Typography
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(228, 234, 242);
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(140, 158, 180);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(88, 104, 124);

    // Borders — single-pixel, flat dividers
    pub const BORDER_COLOR: Color32 = Color32::from_rgb(36, 46, 62);
    pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(26, 33, 46);

    pub fn apply_to_ctx(ctx: &egui::Context) {
        let mut visuals = Visuals::dark();
        visuals.panel_fill = Self::BG_PANEL;
        visuals.window_fill = Self::BG_VOID;
        visuals.faint_bg_color = Self::BG_CARD;
        visuals.extreme_bg_color = Self::BG_VOID;

        // Flat widgets — no corner radius, no shadows
        visuals.widgets.noninteractive.bg_fill = Self::BG_CARD;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Self::BORDER_COLOR);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Self::TEXT_PRIMARY);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::ZERO;

        visuals.widgets.inactive.bg_fill = Self::BG_CARD;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, Self::BORDER_COLOR);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, Self::TEXT_PRIMARY);
        visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;

        visuals.widgets.hovered.bg_fill = Self::BG_CARD_HOVER;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Self::ACCENT_CYAN);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;

        visuals.widgets.active.bg_fill = Self::BG_CARD_HOVER;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, Self::ACCENT_CYAN);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        visuals.widgets.active.corner_radius = CornerRadius::ZERO;

        visuals.selection.bg_fill = Color32::from_rgb(32, 60, 90);
        visuals.selection.stroke = Stroke::new(1.0, Self::ACCENT_CYAN);

        // No window shadows
        visuals.window_shadow = egui::Shadow::NONE;
        visuals.popup_shadow = egui::Shadow::NONE;

        let mut style = Style {
            visuals,
            ..Default::default()
        };
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        ctx.set_style_of(egui::Theme::Dark, style);
    }
}
