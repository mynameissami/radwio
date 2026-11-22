use egui::{Color32, CornerRadius, FontId, Shadow, Stroke, Style, TextStyle, Visuals};

// ─── Palette ────────────────────────────────────────────────────────────────
// Single source of truth. No Color32 literals anywhere else in lorascope-ui.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    // Surfaces
    pub bg_base: Color32,
    pub bg_panel: Color32,
    pub bg_raised: Color32,
    pub bg_hover: Color32,
    pub bg_selected: Color32,
    // Borders
    pub border: Color32,
    // Typography
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_disabled: Color32,
    // Accent (THE single accent)
    pub accent: Color32,
    // Status — only on status elements
    pub ok: Color32,
    pub warn: Color32,
    pub err: Color32,
}

impl Palette {
    pub const fn default_dark() -> Self {
        Self {
            bg_base: Color32::from_rgb(11, 14, 19),
            bg_panel: Color32::from_rgb(15, 18, 24),
            bg_raised: Color32::from_rgb(21, 26, 34),
            bg_hover: Color32::from_rgb(28, 35, 48),
            bg_selected: Color32::from_rgb(18, 48, 58),
            border: Color32::from_rgb(34, 43, 56),
            text_primary: Color32::from_rgb(230, 234, 240),
            text_secondary: Color32::from_rgb(154, 166, 181),
            text_disabled: Color32::from_rgb(91, 102, 118),
            accent: Color32::from_rgb(0, 229, 255),
            ok: Color32::from_rgb(0, 230, 118),
            warn: Color32::from_rgb(255, 179, 0),
            err: Color32::from_rgb(255, 82, 82),
        }
    }
}

// Global palette accessor — only place that constructs Color32 literals
pub fn palette() -> Palette {
    Palette::default_dark()
}

// ─── Theme ──────────────────────────────────────────────────────────────────
// Kept for backward-compat references; delegates to palette().
pub struct Theme;

impl Theme {
    pub fn p() -> Palette {
        palette()
    }

    // Convenience shortcuts used across the codebase
    #[inline]
    pub fn accent() -> Color32 {
        palette().accent
    }
    #[inline]
    pub fn ok() -> Color32 {
        palette().ok
    }
    #[inline]
    pub fn warn() -> Color32 {
        palette().warn
    }
    #[inline]
    pub fn err() -> Color32 {
        palette().err
    }
    #[inline]
    pub fn bg_base() -> Color32 {
        palette().bg_base
    }
    #[inline]
    pub fn bg_panel() -> Color32 {
        palette().bg_panel
    }
    #[inline]
    pub fn bg_raised() -> Color32 {
        palette().bg_raised
    }
    #[inline]
    pub fn bg_hover() -> Color32 {
        palette().bg_hover
    }
    #[inline]
    pub fn bg_selected() -> Color32 {
        palette().bg_selected
    }
    #[inline]
    pub fn border() -> Color32 {
        palette().border
    }
    #[inline]
    pub fn text_primary() -> Color32 {
        palette().text_primary
    }
    #[inline]
    pub fn text_secondary() -> Color32 {
        palette().text_secondary
    }
    #[inline]
    pub fn text_disabled() -> Color32 {
        palette().text_disabled
    }

    // Legacy compat aliases — map to the new palette
    pub const BG_VOID: Color32 = Color32::from_rgb(11, 14, 19);
    pub const BG_PANEL: Color32 = Color32::from_rgb(15, 18, 24);
    pub const BG_CARD: Color32 = Color32::from_rgb(21, 26, 34);
    pub const BG_CARD_HOVER: Color32 = Color32::from_rgb(28, 35, 48);
    pub const ACCENT_CYAN: Color32 = Color32::from_rgb(0, 229, 255);
    pub const ACCENT_BLUE: Color32 = Color32::from_rgb(58, 130, 246);
    pub const ACCENT_GREEN: Color32 = Color32::from_rgb(0, 230, 118);
    pub const ACCENT_AMBER: Color32 = Color32::from_rgb(255, 179, 0);
    pub const ACCENT_RED: Color32 = Color32::from_rgb(255, 82, 82);
    pub const ACCENT_PURPLE: Color32 = Color32::from_rgb(139, 92, 246);
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(230, 234, 240);
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(154, 166, 181);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(91, 102, 118);
    pub const BORDER_COLOR: Color32 = Color32::from_rgb(34, 43, 56);
    pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(24, 30, 42);

    pub fn apply_to_ctx(ctx: &egui::Context) {
        let p = palette();

        // ── Text styles ──────────────────────────────────────────────────
        let mut style = Style {
            text_styles: [
                (TextStyle::Heading, FontId::proportional(20.0)),
                (TextStyle::Body, FontId::proportional(14.0)),
                (TextStyle::Button, FontId::proportional(14.0)),
                (TextStyle::Small, FontId::proportional(12.0)),
                (TextStyle::Monospace, FontId::monospace(13.0)),
            ]
            .into(),
            ..Default::default()
        };

        // ── Spacing ──────────────────────────────────────────────────────
        // Scale: 4 / 8 / 12 / 16 / 24
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = 28.0;
        style.spacing.window_margin = egui::Margin::same(16);
        style.spacing.menu_margin = egui::Margin::same(8);
        style.spacing.indent = 16.0;

        // ── Visuals ──────────────────────────────────────────────────────
        let mut v = Visuals::dark();
        v.window_fill = p.bg_base;
        v.panel_fill = p.bg_panel;
        v.faint_bg_color = p.bg_raised;
        v.extreme_bg_color = p.bg_base;
        v.window_stroke = Stroke::new(1.0, p.border);
        v.window_shadow = Shadow::NONE;
        v.popup_shadow = Shadow::NONE;

        let r6 = CornerRadius::same(6);
        let r10 = CornerRadius::same(10);

        // noninteractive: labels, separators, frames
        v.widgets.noninteractive.bg_fill = p.bg_raised;
        v.widgets.noninteractive.weak_bg_fill = p.bg_raised;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_secondary);
        v.widgets.noninteractive.corner_radius = r6;

        // inactive: buttons at rest
        v.widgets.inactive.bg_fill = p.bg_raised;
        v.widgets.inactive.weak_bg_fill = p.bg_raised;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.inactive.corner_radius = r6;

        // hovered
        v.widgets.hovered.bg_fill = p.bg_hover;
        v.widgets.hovered.weak_bg_fill = p.bg_hover;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        v.widgets.hovered.corner_radius = r6;

        // active (pressed)
        v.widgets.active.bg_fill = p.bg_selected;
        v.widgets.active.weak_bg_fill = p.bg_selected;
        v.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
        v.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        v.widgets.active.corner_radius = r6;

        // open (comboboxes etc.)
        v.widgets.open.bg_fill = p.bg_hover;
        v.widgets.open.weak_bg_fill = p.bg_hover;
        v.widgets.open.bg_stroke = Stroke::new(1.0, p.accent);
        v.widgets.open.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.open.corner_radius = r6;

        // selection
        v.selection.bg_fill = p.bg_selected;
        v.selection.stroke = Stroke::new(1.0, p.accent);

        // hyperlinks: use accent
        v.hyperlink_color = p.accent;

        // slider + progress: use accent
        v.slider_trailing_fill = true;

        // override for pills (used in status_pill helper)
        let _ = r10; // consumed in widget helpers, not globally

        style.visuals = v;
        ctx.set_style_of(egui::Theme::Dark, style);
    }
}
