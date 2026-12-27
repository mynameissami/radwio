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

// ─── Semantic Palette Tokens ────────────────────────────────────────────────
// Centralized color system: no raw Color32 literals should live outside this module.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    // 3+ clearly separated surface levels
    pub bg_base: Color32,
    pub bg_panel: Color32,
    pub bg_card: Color32,
    pub bg_card_header: Color32,
    pub bg_raised: Color32,
    pub bg_hover: Color32,
    pub bg_selected: Color32,

    // Borders & Dividers
    pub border: Color32,
    pub border_subtle: Color32,
    pub border_bright: Color32,
    pub border_glow: Color32,

    // Typography (contrast >= 4.5:1 on bg_card/bg_raised)
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub text_disabled: Color32,

    // Single UI Accent + legacy hue aliases backed by series/semantic tokens
    pub accent: Color32,
    pub accent_blue: Color32,
    pub accent_green: Color32,
    pub accent_orange: Color32,
    pub accent_purple: Color32,
    pub accent_red: Color32,

    // Semantic Status Only
    pub ok: Color32,
    pub warn: Color32,
    pub danger: Color32,
    pub err: Color32,

    // Color-blind-safe 6-series palette (Okabe-Ito-inspired)
    pub series: [Color32; 6],

    // Status surfaces (soft tint, non-button appearance)
    pub status_ok_bg: Color32,
    pub status_ok_border: Color32,
    pub status_warn_bg: Color32,
    pub status_warn_border: Color32,
    pub status_err_bg: Color32,
    pub status_err_border: Color32,
    pub status_accent_bg: Color32,
    pub status_accent_border: Color32,

    // Navigation & interactive helpers
    pub nav_active_bg: Color32,
    pub nav_active_fg: Color32,
    pub transparent: Color32,

    // Charts & topology canvas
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
        // Calm "Engineering Instrument" dark palette — 3 separated surface depths
        let ok = Color32::from_rgb(52, 211, 153); // #34D399
        let warn = Color32::from_rgb(251, 191, 36); // #FBBF24
        let danger = Color32::from_rgb(248, 113, 113); // #F87171
        let accent = Color32::from_rgb(56, 189, 248); // #38BDF8 (single UI accent)
        let text_muted = Color32::from_rgb(130, 146, 168); // #8292A8 (>4.6:1 on bg_raised)

        // Okabe-Ito-inspired color-blind-safe series calibrated for dark surfaces
        let series = [
            Color32::from_rgb(86, 180, 233),  // 0: Sky Blue (PDR)
            Color32::from_rgb(230, 159, 0),   // 1: Amber/Orange (Latency)
            Color32::from_rgb(0, 182, 134),   // 2: Teal-Green (Packet Rate)
            Color32::from_rgb(204, 121, 167), // 3: Reddish Purple
            Color32::from_rgb(240, 228, 66),  // 4: Yellow
            Color32::from_rgb(213, 94, 0),    // 5: Vermilion
        ];

        Self {
            bg_base: Color32::from_rgb(11, 14, 20), // #0B0E14 deepest canvas
            bg_panel: Color32::from_rgb(18, 23, 32), // #121720 chrome panels
            bg_card: Color32::from_rgb(22, 28, 39), // #161C27 cards
            bg_card_header: Color32::from_rgb(26, 33, 46), // #1A212E card headers
            bg_raised: Color32::from_rgb(29, 37, 52), // #1D2534 elevated inputs/pills
            bg_hover: Color32::from_rgb(36, 46, 64), // #242E40
            bg_selected: Color32::from_rgb(38, 56, 78), // #26384E

            border: Color32::from_rgb(43, 53, 72), // #2B3548
            border_subtle: Color32::from_rgb(30, 38, 52), // #1E2634
            border_bright: Color32::from_rgb(71, 85, 108), // #47556C
            border_glow: accent,

            text_primary: Color32::from_rgb(230, 237, 243), // #E6EDF3 (>13:1 on bg_card)
            text_secondary: Color32::from_rgb(166, 179, 198), // #A6B3C6 (>7.5:1 on bg_raised)
            text_muted,
            text_disabled: text_muted,

            accent,
            accent_blue: series[0],
            accent_green: ok,
            accent_orange: series[1],
            accent_purple: series[3],
            accent_red: danger,

            ok,
            warn,
            danger,
            err: danger,

            series,

            status_ok_bg: Color32::from_rgba_unmultiplied(52, 211, 153, 28),
            status_ok_border: Color32::from_rgba_unmultiplied(52, 211, 153, 80),
            status_warn_bg: Color32::from_rgba_unmultiplied(251, 191, 36, 28),
            status_warn_border: Color32::from_rgba_unmultiplied(251, 191, 36, 80),
            status_err_bg: Color32::from_rgba_unmultiplied(248, 113, 113, 28),
            status_err_border: Color32::from_rgba_unmultiplied(248, 113, 113, 80),
            status_accent_bg: Color32::from_rgba_unmultiplied(56, 189, 248, 28),
            status_accent_border: Color32::from_rgba_unmultiplied(56, 189, 248, 84),

            nav_active_bg: Color32::from_rgba_unmultiplied(56, 189, 248, 28),
            nav_active_fg: accent,
            transparent: Color32::TRANSPARENT,

            chart_grid: Color32::from_rgb(31, 40, 56),
            chart_point_core: Color32::from_rgb(230, 237, 243),
            chart_selection_bg: Color32::from_rgba_unmultiplied(56, 189, 248, 42),
            track_bg: Color32::from_rgb(34, 43, 60),
            canvas_dot: Color32::from_rgb(38, 48, 66),
            node_gateway_bg: Color32::from_rgb(18, 42, 58),
            node_gateway_ring: Color32::from_rgba_unmultiplied(56, 189, 248, 96),
            node_relay_bg: Color32::from_rgb(26, 36, 56),
            node_sleeping_bg: Color32::from_rgb(48, 40, 18),
            cta_hover_bg: Color32::from_rgb(125, 211, 252),
            cta_pressed_bg: Color32::from_rgb(14, 165, 233),
        }
    }

    pub fn default_light() -> Self {
        let ok = Color32::from_rgb(5, 150, 105);
        let warn = Color32::from_rgb(217, 119, 6);
        let danger = Color32::from_rgb(220, 38, 38);
        let accent = Color32::from_rgb(2, 132, 199);
        let text_muted = Color32::from_rgb(90, 104, 126);

        let series = [
            Color32::from_rgb(0, 114, 178),
            Color32::from_rgb(213, 125, 0),
            Color32::from_rgb(0, 158, 115),
            Color32::from_rgb(174, 88, 136),
            Color32::from_rgb(180, 160, 0),
            Color32::from_rgb(200, 76, 0),
        ];

        Self {
            bg_base: Color32::from_rgb(232, 240, 255),
            bg_panel: Color32::from_rgb(224, 234, 252),
            bg_card: Color32::from_rgb(255, 255, 255),
            bg_card_header: Color32::from_rgb(243, 248, 255),
            bg_raised: Color32::from_rgb(218, 230, 250),
            bg_hover: Color32::from_rgb(208, 224, 250),
            bg_selected: Color32::from_rgb(196, 218, 252),

            border: Color32::from_rgb(176, 194, 232),
            border_subtle: Color32::from_rgb(202, 216, 244),
            border_bright: Color32::from_rgb(30, 110, 240),
            border_glow: accent,

            text_primary: Color32::from_rgb(15, 23, 42),
            text_secondary: Color32::from_rgb(51, 65, 85),
            text_muted,
            text_disabled: text_muted,

            accent,
            accent_blue: series[0],
            accent_green: ok,
            accent_orange: series[1],
            accent_purple: series[3],
            accent_red: danger,

            ok,
            warn,
            danger,
            err: danger,

            series,

            status_ok_bg: Color32::from_rgba_unmultiplied(5, 150, 105, 26),
            status_ok_border: Color32::from_rgba_unmultiplied(5, 150, 105, 76),
            status_warn_bg: Color32::from_rgba_unmultiplied(217, 119, 6, 26),
            status_warn_border: Color32::from_rgba_unmultiplied(217, 119, 6, 76),
            status_err_bg: Color32::from_rgba_unmultiplied(220, 38, 38, 26),
            status_err_border: Color32::from_rgba_unmultiplied(220, 38, 38, 76),
            status_accent_bg: Color32::from_rgba_unmultiplied(2, 132, 199, 26),
            status_accent_border: Color32::from_rgba_unmultiplied(2, 132, 199, 76),

            nav_active_bg: Color32::from_rgb(219, 234, 254),
            nav_active_fg: Color32::from_rgb(29, 78, 216),
            transparent: Color32::TRANSPARENT,

            chart_grid: Color32::from_rgb(198, 216, 242),
            chart_point_core: Color32::WHITE,
            chart_selection_bg: Color32::from_rgba_unmultiplied(2, 132, 199, 46),
            track_bg: Color32::from_rgb(220, 232, 248),
            canvas_dot: Color32::from_rgb(162, 190, 230),
            node_gateway_bg: Color32::from_rgb(204, 236, 255),
            node_gateway_ring: Color32::from_rgba_unmultiplied(2, 132, 199, 90),
            node_relay_bg: Color32::from_rgb(228, 238, 255),
            node_sleeping_bg: Color32::from_rgb(255, 246, 214),
            cta_hover_bg: Color32::from_rgb(3, 105, 161),
            cta_pressed_bg: Color32::from_rgb(7, 89, 133),
        }
    }

    /// Returns a translucent tint of any semantic token (centralized alpha helper).
    #[inline]
    pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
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

    #[inline]
    pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
        Palette::with_alpha(color, alpha)
    }

    #[inline]
    pub fn transparent() -> Color32 {
        Color32::TRANSPARENT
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

        // Primary proportional UI font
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

        // Single consistent icon font family: Phosphor Regular (compatible with egui 0.36)
        egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);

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
        let fonts_id = egui::Id::new("radwio_fonts_ready");
        let mode_id = egui::Id::new("radwio_applied_theme_mode");
        let mode = Self::mode();

        let fonts_ready = ctx.data(|d| d.get_temp::<bool>(fonts_id).unwrap_or(false));
        if !fonts_ready {
            Self::setup_fonts(ctx);
            ctx.data_mut(|d| d.insert_temp(fonts_id, true));
        }

        let last_mode = ctx.data(|d| d.get_temp::<ThemeMode>(mode_id));
        if last_mode == Some(mode) {
            return;
        }
        ctx.data_mut(|d| d.insert_temp(mode_id, mode));

        let p = palette();

        let mut style = Style {
            text_styles: [
                (TextStyle::Heading, FontId::proportional(18.0)),
                (TextStyle::Body, FontId::proportional(13.0)),
                (TextStyle::Button, FontId::proportional(12.5)),
                (TextStyle::Small, FontId::proportional(12.0)),
                (TextStyle::Monospace, FontId::monospace(12.5)),
            ]
            .into(),
            ..Default::default()
        };

        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        style.spacing.interact_size.y = 28.0;
        style.spacing.window_margin = egui::Margin::same(12);
        style.spacing.menu_margin = egui::Margin::same(6);
        style.spacing.indent = 14.0;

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

        v.widgets.noninteractive.bg_fill = p.bg_card;
        v.widgets.noninteractive.weak_bg_fill = p.bg_card;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_secondary);
        v.widgets.noninteractive.corner_radius = r8;

        v.widgets.inactive.bg_fill = p.bg_raised;
        v.widgets.inactive.weak_bg_fill = p.bg_raised;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.inactive.corner_radius = r8;

        v.widgets.hovered.bg_fill = p.bg_hover;
        v.widgets.hovered.weak_bg_fill = p.bg_hover;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.hovered.corner_radius = r8;

        v.widgets.active.bg_fill = p.bg_selected;
        v.widgets.active.weak_bg_fill = p.bg_selected;
        v.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
        v.widgets.active.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.active.corner_radius = r8;

        v.widgets.open.bg_fill = p.bg_hover;
        v.widgets.open.weak_bg_fill = p.bg_hover;
        v.widgets.open.bg_stroke = Stroke::new(1.0, p.accent);
        v.widgets.open.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.open.corner_radius = r8;

        // High-contrast selection state
        v.selection.bg_fill = p.status_accent_bg;
        v.selection.stroke = Stroke::new(1.0, p.text_primary);

        v.hyperlink_color = p.accent;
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
