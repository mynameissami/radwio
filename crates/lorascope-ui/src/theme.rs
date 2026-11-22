use egui::{Color32, Stroke, Style, Visuals};

pub struct Theme;

impl Theme {
    pub const BG_DARK: Color32 = Color32::from_rgb(15, 18, 24);
    pub const BG_PANEL: Color32 = Color32::from_rgb(22, 27, 34);
    pub const BG_CARD: Color32 = Color32::from_rgb(28, 34, 44);
    pub const BG_HOVER: Color32 = Color32::from_rgb(38, 46, 59);

    pub const ACCENT_CYAN: Color32 = Color32::from_rgb(0, 229, 255);
    pub const ACCENT_BLUE: Color32 = Color32::from_rgb(41, 121, 255);
    pub const ACCENT_GREEN: Color32 = Color32::from_rgb(0, 230, 118);
    pub const ACCENT_AMBER: Color32 = Color32::from_rgb(255, 179, 0);
    pub const ACCENT_RED: Color32 = Color32::from_rgb(255, 23, 68);
    pub const ACCENT_PURPLE: Color32 = Color32::from_rgb(179, 136, 255);

    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(228, 235, 243);
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(144, 164, 174);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(90, 107, 124);

    pub const BORDER_COLOR: Color32 = Color32::from_rgb(45, 55, 72);

    pub fn apply_to_ctx(ctx: &egui::Context) {
        let mut visuals = Visuals::dark();
        visuals.panel_fill = Self::BG_PANEL;
        visuals.window_fill = Self::BG_DARK;
        visuals.faint_bg_color = Self::BG_CARD;
        visuals.extreme_bg_color = Color32::from_rgb(11, 14, 19);

        visuals.widgets.noninteractive.bg_fill = Self::BG_CARD;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Self::BORDER_COLOR);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Self::TEXT_PRIMARY);

        visuals.widgets.inactive.bg_fill = Self::BG_PANEL;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, Self::BORDER_COLOR);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, Self::TEXT_PRIMARY);

        visuals.widgets.hovered.bg_fill = Self::BG_HOVER;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Self::ACCENT_CYAN);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);

        visuals.widgets.active.bg_fill = Self::ACCENT_BLUE;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, Self::ACCENT_CYAN);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);

        let mut style = Style {
            visuals,
            ..Default::default()
        };
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        ctx.set_style_of(egui::Theme::Dark, style);
    }
}
