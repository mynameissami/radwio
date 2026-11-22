use egui::{Color32, CornerRadius, Stroke, Style, Visuals};

pub struct Theme;

impl Theme {
    // Backgrounds - Sophisticated dark space tones
    pub const BG_VOID: Color32 = Color32::from_rgb(11, 14, 20);
    pub const BG_PANEL: Color32 = Color32::from_rgb(17, 22, 32);
    pub const BG_CARD: Color32 = Color32::from_rgb(24, 30, 43);
    pub const BG_CARD_HOVER: Color32 = Color32::from_rgb(33, 42, 60);

    // Modern Neon Engineering Accents
    pub const ACCENT_CYAN: Color32 = Color32::from_rgb(0, 240, 255);
    pub const ACCENT_BLUE: Color32 = Color32::from_rgb(41, 121, 255);
    pub const ACCENT_GREEN: Color32 = Color32::from_rgb(0, 230, 118);
    pub const ACCENT_AMBER: Color32 = Color32::from_rgb(255, 179, 0);
    pub const ACCENT_RED: Color32 = Color32::from_rgb(255, 42, 85);
    pub const ACCENT_PURPLE: Color32 = Color32::from_rgb(179, 136, 255);

    // Typography
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(238, 242, 248);
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(155, 172, 192);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(98, 114, 134);

    // Borders
    pub const BORDER_COLOR: Color32 = Color32::from_rgb(38, 48, 66);
    pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(28, 35, 48);

    pub fn apply_to_ctx(ctx: &egui::Context) {
        let mut visuals = Visuals::dark();
        visuals.panel_fill = Self::BG_PANEL;
        visuals.window_fill = Self::BG_VOID;
        visuals.faint_bg_color = Self::BG_CARD;
        visuals.extreme_bg_color = Self::BG_VOID;

        visuals.widgets.noninteractive.bg_fill = Self::BG_CARD;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Self::BORDER_COLOR);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Self::TEXT_PRIMARY);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

        visuals.widgets.inactive.bg_fill = Self::BG_CARD;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, Self::BORDER_COLOR);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, Self::TEXT_PRIMARY);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

        visuals.widgets.hovered.bg_fill = Self::BG_CARD_HOVER;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Self::ACCENT_CYAN);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

        visuals.widgets.active.bg_fill = Color32::from_rgba_unmultiplied(0, 240, 255, 40);
        visuals.widgets.active.bg_stroke = Stroke::new(1.5, Self::ACCENT_CYAN);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        visuals.widgets.active.corner_radius = CornerRadius::same(6);

        visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0, 240, 255, 60);
        visuals.selection.stroke = Stroke::new(1.0, Self::ACCENT_CYAN);

        let mut style = Style {
            visuals,
            ..Default::default()
        };
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        ctx.set_style_of(egui::Theme::Dark, style);
    }
}
