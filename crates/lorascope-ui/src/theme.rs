use egui::{Color32, CornerRadius, FontId, Shadow, Stroke, Style, TextStyle, Visuals};

// ─── Palette ────────────────────────────────────────────────────────────────
// Vibrant cyber-engineering dark glowing palette matching the reference UI.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    // Surfaces
    pub bg_base: Color32,
    pub bg_panel: Color32,
    pub bg_raised: Color32,
    pub bg_hover: Color32,
    pub bg_selected: Color32,
    pub bg_card: Color32,
    pub bg_card_header: Color32,

    // Borders & Dividers
    pub border: Color32,
    pub border_subtle: Color32,
    pub border_bright: Color32,
    pub border_glow: Color32,

    // Typography
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_disabled: Color32,

    // Core Accents
    pub accent: Color32,        // Electric cyan (#00E5FF)
    pub accent_blue: Color32,   // Electric vibrant blue (#1E6BFF)
    pub accent_green: Color32,  // Emerald green (#00E676)
    pub accent_orange: Color32, // Vibrant amber/orange (#FF9100)
    pub accent_purple: Color32, // Vibrant purple (#B388FF)
    pub accent_red: Color32,    // Error red (#FF5252)

    // Status helpers
    pub ok: Color32,
    pub warn: Color32,
    pub err: Color32,
}

impl Palette {
    pub const fn default_cyber_dark() -> Self {
        Self {
            bg_base: Color32::from_rgb(9, 12, 21),         // #090C15
            bg_panel: Color32::from_rgb(12, 16, 28),       // #0C101C
            bg_raised: Color32::from_rgb(16, 22, 38),      // #101626
            bg_card: Color32::from_rgb(14, 19, 34),        // #0E1322
            bg_card_header: Color32::from_rgb(18, 25, 44), // #12192C
            bg_hover: Color32::from_rgb(24, 34, 60),       // #18223C
            bg_selected: Color32::from_rgb(26, 68, 120),   // #1A4478

            border: Color32::from_rgb(28, 38, 64), // #1C2640
            border_subtle: Color32::from_rgb(20, 28, 48), // #141C30
            border_bright: Color32::from_rgb(42, 58, 96), // #2A3A60
            border_glow: Color32::from_rgb(0, 180, 240), // Cyan glow stroke

            text_primary: Color32::from_rgb(248, 250, 252),
            text_secondary: Color32::from_rgb(148, 163, 184),
            text_disabled: Color32::from_rgb(71, 85, 105),

            accent: Color32::from_rgb(0, 229, 255), // Cyan
            accent_blue: Color32::from_rgb(30, 115, 255), // Electric blue
            accent_green: Color32::from_rgb(0, 230, 118), // Emerald green
            accent_orange: Color32::from_rgb(255, 145, 0), // Amber / orange
            accent_purple: Color32::from_rgb(179, 136, 255), // Purple
            accent_red: Color32::from_rgb(255, 82, 82),

            ok: Color32::from_rgb(0, 230, 118),
            warn: Color32::from_rgb(255, 145, 0),
            err: Color32::from_rgb(255, 82, 82),
        }
    }
}

pub fn palette() -> Palette {
    Palette::default_cyber_dark()
}

pub struct Theme;

impl Theme {
    #[inline]
    pub fn p() -> Palette {
        palette()
    }

    // Direct accessors
    #[inline]
    pub fn accent() -> Color32 {
        palette().accent
    }
    #[inline]
    pub fn accent_blue() -> Color32 {
        palette().accent_blue
    }
    #[inline]
    pub fn accent_green() -> Color32 {
        palette().accent_green
    }
    #[inline]
    pub fn accent_orange() -> Color32 {
        palette().accent_orange
    }
    #[inline]
    pub fn accent_purple() -> Color32 {
        palette().accent_purple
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
    pub fn bg_card() -> Color32 {
        palette().bg_card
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

    // Legacy compat constants
    pub const BG_VOID: Color32 = Color32::from_rgb(9, 12, 21);
    pub const BG_PANEL: Color32 = Color32::from_rgb(12, 16, 28);
    pub const BG_CARD: Color32 = Color32::from_rgb(14, 19, 34);
    pub const BG_CARD_HOVER: Color32 = Color32::from_rgb(24, 34, 60);
    pub const ACCENT_CYAN: Color32 = Color32::from_rgb(0, 229, 255);
    pub const ACCENT_BLUE: Color32 = Color32::from_rgb(30, 115, 255);
    pub const ACCENT_GREEN: Color32 = Color32::from_rgb(0, 230, 118);
    pub const ACCENT_AMBER: Color32 = Color32::from_rgb(255, 145, 0);
    pub const ACCENT_RED: Color32 = Color32::from_rgb(255, 82, 82);
    pub const ACCENT_PURPLE: Color32 = Color32::from_rgb(179, 136, 255);
    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(248, 250, 252);
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(148, 163, 184);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(71, 85, 105);
    pub const BORDER_COLOR: Color32 = Color32::from_rgb(28, 38, 64);
    pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(20, 28, 48);

    pub fn setup_fonts(ctx: &egui::Context) {
        let mut fonts = egui::FontDefinitions::default();
        let font_candidates = [
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/noto/NotoSansSymbols2-Regular.ttf",
            "/usr/share/fonts/noto/NotoSansSymbols-Regular.ttf",
            "/usr/share/fonts/TTF/CaskaydiaCoveNerdFontMono-Regular.ttf",
        ];

        for path in &font_candidates {
            if let Ok(data) = std::fs::read(path) {
                let name = std::path::Path::new(path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("custom");
                fonts.font_data.insert(
                    name.to_owned(),
                    std::sync::Arc::new(egui::FontData::from_owned(data)),
                );
                fonts
                    .families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .push(name.to_owned());
                fonts
                    .families
                    .entry(egui::FontFamily::Monospace)
                    .or_default()
                    .push(name.to_owned());
            }
        }
        ctx.set_fonts(fonts);
    }

    pub fn apply_to_ctx(ctx: &egui::Context) {
        static FONTS_INITIALIZED: std::sync::atomic::AtomicBool =
            std::sync::atomic::AtomicBool::new(false);
        if !FONTS_INITIALIZED.swap(true, std::sync::atomic::Ordering::Relaxed) {
            Self::setup_fonts(ctx);
        }

        let p = palette();

        let mut style = Style {
            text_styles: [
                (TextStyle::Heading, FontId::proportional(18.0)),
                (TextStyle::Body, FontId::proportional(13.0)),
                (TextStyle::Button, FontId::proportional(13.0)),
                (TextStyle::Small, FontId::proportional(11.0)),
                (TextStyle::Monospace, FontId::monospace(12.5)),
            ]
            .into(),
            ..Default::default()
        };

        // Smooth spacing scale
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
        style.spacing.interact_size.y = 28.0;
        style.spacing.window_margin = egui::Margin::same(12);
        style.spacing.menu_margin = egui::Margin::same(6);
        style.spacing.indent = 14.0;

        // Visuals
        let mut v = Visuals::dark();
        v.window_fill = p.bg_base;
        v.panel_fill = p.bg_panel;
        v.faint_bg_color = p.bg_card;
        v.extreme_bg_color = p.bg_base;
        v.window_stroke = Stroke::new(1.0, p.border);
        v.window_shadow = Shadow::NONE;
        v.popup_shadow = Shadow::NONE;

        let r8 = CornerRadius::same(8);

        // noninteractive: labels, frames
        v.widgets.noninteractive.bg_fill = p.bg_card;
        v.widgets.noninteractive.weak_bg_fill = p.bg_card;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_secondary);
        v.widgets.noninteractive.corner_radius = r8;

        // inactive: buttons at rest
        v.widgets.inactive.bg_fill = p.bg_card;
        v.widgets.inactive.weak_bg_fill = p.bg_card;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.inactive.corner_radius = r8;

        // hovered
        v.widgets.hovered.bg_fill = p.bg_hover;
        v.widgets.hovered.weak_bg_fill = p.bg_hover;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent_blue);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        v.widgets.hovered.corner_radius = r8;

        // active
        v.widgets.active.bg_fill = p.bg_selected;
        v.widgets.active.weak_bg_fill = p.bg_selected;
        v.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
        v.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        v.widgets.active.corner_radius = r8;

        // open
        v.widgets.open.bg_fill = p.bg_hover;
        v.widgets.open.weak_bg_fill = p.bg_hover;
        v.widgets.open.bg_stroke = Stroke::new(1.0, p.accent_blue);
        v.widgets.open.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.open.corner_radius = r8;

        // selection
        v.selection.bg_fill = p.bg_selected;
        v.selection.stroke = Stroke::new(1.0, p.accent);

        v.hyperlink_color = p.accent;
        v.slider_trailing_fill = true;

        style.visuals = v;
        ctx.set_style_of(egui::Theme::Dark, style);
    }
}
