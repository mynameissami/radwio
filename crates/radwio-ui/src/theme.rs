use egui::{Color32, CornerRadius, FontId, Shadow, Stroke, Style, TextStyle, Visuals};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub fn from_str_lossy(raw: &str) -> Self {
        if raw.trim().eq_ignore_ascii_case("light") {
            Self::Light
        } else {
            Self::Dark
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark Instrument",
            Self::Light => "Light Daylight",
        }
    }
}

static ACTIVE_THEME: AtomicU8 = AtomicU8::new(0);

// ─── Palette ────────────────────────────────────────────────────────────────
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
    pub accent: Color32,
    pub accent_blue: Color32,
    pub accent_green: Color32,
    pub accent_orange: Color32,
    pub accent_purple: Color32,
    pub accent_red: Color32,

    // Status helpers
    pub ok: Color32,
    pub warn: Color32,
    pub err: Color32,

    // Semantic surface, chart, and canvas tokens
    pub status_ok_bg: Color32,
    pub status_ok_border: Color32,
    pub status_warn_bg: Color32,
    pub status_warn_border: Color32,
    pub status_err_bg: Color32,
    pub status_err_border: Color32,
    pub status_accent_bg: Color32,
    pub status_accent_border: Color32,
    pub chart_grid: Color32,
    pub chart_point_core: Color32,
    pub chart_selection_bg: Color32,
    pub track_bg: Color32,
    pub canvas_dot: Color32,
    pub node_gateway_bg: Color32,
    pub node_gateway_ring: Color32,
    pub node_relay_bg: Color32,
    pub node_sleeping_bg: Color32,
    pub cta_hover_bg: Color32,
    pub cta_pressed_bg: Color32,
}

impl Palette {
    pub fn default_cyber_dark() -> Self {
        Self {
            // Pure OLED / Obsidian Dark Black surfaces
            bg_base: Color32::from_rgb(5, 5, 7),      // #050507
            bg_panel: Color32::from_rgb(9, 10, 12),   // #090A0C
            bg_raised: Color32::from_rgb(18, 20, 24), // #121418
            bg_card: Color32::from_rgb(12, 13, 16),   // #0C0D10
            bg_card_header: Color32::from_rgb(19, 21, 26), // #13151A
            bg_hover: Color32::from_rgb(28, 31, 38),  // #1C1F26
            bg_selected: Color32::from_rgb(34, 38, 46), // #22262E

            border: Color32::from_rgb(34, 37, 45), // #22252D
            border_subtle: Color32::from_rgb(22, 24, 30), // #16181E
            border_bright: Color32::from_rgb(70, 76, 90), // #464C5A
            border_glow: Color32::from_rgb(215, 220, 230), // Monochrome crisp border

            text_primary: Color32::from_rgb(242, 244, 248),
            text_secondary: Color32::from_rgb(162, 170, 184),
            text_disabled: Color32::from_rgb(115, 122, 138),

            // Preserved vibrant colors exclusively for charts/graphs and semantic status
            accent: Color32::from_rgb(0, 229, 255),
            accent_blue: Color32::from_rgb(59, 130, 246),
            accent_green: Color32::from_rgb(0, 230, 118),
            accent_orange: Color32::from_rgb(255, 145, 0),
            accent_purple: Color32::from_rgb(179, 136, 255),
            accent_red: Color32::from_rgb(255, 82, 82),

            ok: Color32::from_rgb(0, 230, 118),
            warn: Color32::from_rgb(255, 145, 0),
            err: Color32::from_rgb(255, 82, 82),

            status_ok_bg: Color32::from_rgb(10, 42, 24),
            status_ok_border: Color32::from_rgb(34, 100, 58),
            status_warn_bg: Color32::from_rgb(48, 36, 10),
            status_warn_border: Color32::from_rgb(100, 80, 16),
            status_err_bg: Color32::from_rgb(48, 18, 18),
            status_err_border: Color32::from_rgb(100, 40, 40),
            status_accent_bg: Color32::from_rgb(10, 44, 56),
            status_accent_border: Color32::from_rgb(26, 80, 110),
            chart_grid: Color32::from_rgb(20, 28, 48),
            chart_point_core: Color32::WHITE,
            chart_selection_bg: Color32::from_rgba_unmultiplied(47, 129, 247, 45),
            track_bg: Color32::from_rgb(26, 33, 46),
            canvas_dot: Color32::from_rgb(28, 36, 50),
            node_gateway_bg: Color32::from_rgb(10, 36, 50),
            node_gateway_ring: Color32::from_rgb(0, 90, 110),
            node_relay_bg: Color32::from_rgb(18, 28, 42),
            node_sleeping_bg: Color32::from_rgb(40, 34, 12),
            cta_hover_bg: Color32::WHITE,
            cta_pressed_bg: Color32::from_rgb(200, 205, 214),
        }
    }

    pub fn default_light() -> Self {
        Self {
            // Vibrant daylight surfaces — off-white cards with cool tint, not pure white
            bg_base: Color32::from_rgb(232, 240, 255), // #E8F0FF soft sky tint
            bg_panel: Color32::from_rgb(224, 234, 252), // #E0EAFC panel tint
            bg_raised: Color32::from_rgb(215, 228, 250), // #D7E4FA raised surface
            bg_card: Color32::from_rgb(255, 255, 255), // #FFFFFF crisp card white (deliberately bright for readability)
            bg_card_header: Color32::from_rgb(243, 248, 255), // #F3F8FF card header
            bg_hover: Color32::from_rgb(223, 236, 255), // #DFFCFF hover tint
            bg_selected: Color32::from_rgb(200, 224, 255), // #C8E0FF selected state

            border: Color32::from_rgb(176, 194, 232), // #B0C2E8 subtle border
            border_subtle: Color32::from_rgb(200, 215, 245), // #C8D7F5 subtle divider
            border_bright: Color32::from_rgb(30, 110, 240), // #1E6EFC vivid cobalt accent
            border_glow: Color32::from_rgb(10, 150, 220), // #0696DC bright sky accent

            text_primary: Color32::from_rgb(10, 22, 45), // #0A162D high-contrast primary
            text_secondary: Color32::from_rgb(40, 55, 80), // #283750 secondary text
            text_disabled: Color32::from_rgb(80, 95, 120), // #505F78 disabled state

            // Vibrant & colorful accents calibrated for Light Mode — saturated engineering palette
            accent: Color32::from_rgb(0, 180, 220), // #00B4DC vibrant electric turquoise
            accent_blue: Color32::from_rgb(28, 120, 240), // #1C78F0 bright cobalt blue
            accent_green: Color32::from_rgb(5, 200, 120), // #05C878 vivid emerald green
            accent_orange: Color32::from_rgb(251, 132, 32), // #FB8420 vivid tangerine-orange
            accent_purple: Color32::from_rgb(147, 95, 240), // #935FF6 rich violet purple
            accent_red: Color32::from_rgb(244, 57, 65), // #F43941 bright crimson red

            ok: Color32::from_rgb(5, 180, 106), // #05B46A status ok green
            warn: Color32::from_rgb(242, 118, 26), // #FA761C status warn amber
            err: Color32::from_rgb(244, 57, 65), // #F43941 status err crimson

            status_ok_bg: Color32::from_rgb(225, 255, 235), // #E1FFF5 light ok green bg
            status_ok_border: Color32::from_rgb(50, 220, 140), // #32DCD4 ok border
            status_warn_bg: Color32::from_rgb(255, 247, 225), // #FFF7E1 light warn amber bg
            status_warn_border: Color32::from_rgb(251, 180, 60), // #FBA43C warn border
            status_err_bg: Color32::from_rgb(255, 230, 230), // #FFE6E2 light err bg
            status_err_border: Color32::from_rgb(240, 80, 80), // #F05050 err border
            status_accent_bg: Color32::from_rgb(210, 245, 255), // #D6F5FF accent bg
            status_accent_border: Color32::from_rgb(30, 160, 220), // #1EB0DC accent border
            chart_grid: Color32::from_rgb(194, 220, 247),   // #C2D8F7 chart grid lines
            chart_point_core: Color32::WHITE,
            chart_selection_bg: Color32::from_rgba_unmultiplied(28, 120, 240, 52), // #1C78F2 selection
            track_bg: Color32::from_rgb(225, 238, 250), // #E7EEFA track background
            canvas_dot: Color32::from_rgb(158, 190, 235), // #9EBEE3 canvas dots
            node_gateway_bg: Color32::from_rgb(200, 235, 255), // #C8E9FF gateway bg
            node_gateway_ring: Color32::from_rgb(18, 170, 225), // #12AAE1 gateway ring
            node_relay_bg: Color32::from_rgb(230, 238, 255), // #E6EEFF relay bg
            node_sleeping_bg: Color32::from_rgb(255, 250, 225), // #FFF AFAF sleeping bg
            cta_hover_bg: Color32::from_rgb(38, 140, 220), // #268CFC hover CTA
            cta_pressed_bg: Color32::from_rgb(28, 110, 200), // #1C6ECC pressed CTA
        }
    }
}

pub fn palette() -> Palette {
    match Theme::mode() {
        ThemeMode::Dark => Palette::default_cyber_dark(),
        ThemeMode::Light => Palette::default_light(),
    }
}

pub struct Theme;

impl Theme {
    #[inline]
    pub fn mode() -> ThemeMode {
        if ACTIVE_THEME.load(Ordering::Relaxed) == 1 {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        }
    }

    #[inline]
    pub fn set_mode(mode: ThemeMode) {
        let code = match mode {
            ThemeMode::Dark => 0,
            ThemeMode::Light => 1,
        };
        ACTIVE_THEME.store(code, Ordering::Relaxed);
    }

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

    pub fn build_font_definitions() -> egui::FontDefinitions {
        let mut fonts = egui::FontDefinitions::default();

        // Bundle Lexend-Regular directly so it serves as the primary UI font portably.
        const LEXEND_BYTES: &[u8] = include_bytes!("../assets/fonts/Lexend-Regular.ttf");
        fonts.font_data.insert(
            "Lexend-Regular".to_owned(),
            std::sync::Arc::new(egui::FontData::from_static(LEXEND_BYTES)),
        );
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "Lexend-Regular".to_owned());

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
        fonts
    }

    pub fn setup_fonts(ctx: &egui::Context) {
        ctx.set_fonts(Self::build_font_definitions());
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
        let mode = Self::mode();
        let mut v = match mode {
            ThemeMode::Dark => Visuals::dark(),
            ThemeMode::Light => Visuals::light(),
        };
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
        v.widgets.inactive.bg_fill = p.bg_raised;
        v.widgets.inactive.weak_bg_fill = p.bg_raised;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.inactive.corner_radius = r8;

        // hovered
        v.widgets.hovered.bg_fill = p.bg_hover;
        v.widgets.hovered.weak_bg_fill = p.bg_hover;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.border_bright);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.hovered.corner_radius = r8;

        // active
        v.widgets.active.bg_fill = p.bg_selected;
        v.widgets.active.weak_bg_fill = p.bg_selected;
        v.widgets.active.bg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.active.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.active.corner_radius = r8;

        // open
        v.widgets.open.bg_fill = p.bg_hover;
        v.widgets.open.weak_bg_fill = p.bg_hover;
        v.widgets.open.bg_stroke = Stroke::new(1.0, p.border_bright);
        v.widgets.open.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.open.corner_radius = r8;

        // selection
        v.selection.bg_fill = p.bg_selected;
        v.selection.stroke = Stroke::new(1.0, p.border_bright);

        v.hyperlink_color = p.accent_blue;
        v.slider_trailing_fill = true;

        style.visuals = v;
        match mode {
            ThemeMode::Dark => {
                ctx.set_style_of(egui::Theme::Dark, style);
                ctx.set_theme(egui::ThemePreference::Dark);
            }
            ThemeMode::Light => {
                ctx.set_style_of(egui::Theme::Light, style);
                ctx.set_theme(egui::ThemePreference::Light);
            }
        }
    }
}
