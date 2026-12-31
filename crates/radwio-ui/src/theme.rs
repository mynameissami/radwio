use egui::{Color32, CornerRadius, FontId, Shadow, Stroke, Style, TextStyle, Visuals};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

impl ThemeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::System => "system",
        }
    }

    pub fn from_str_lossy(raw: &str) -> Self {
        let lower = raw.trim().to_ascii_lowercase();
        if lower == "light" {
            Self::Light
        } else if lower == "system" {
            Self::System
        } else {
            Self::Dark
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark Instrument",
            Self::Light => "Light Paper",
            Self::System => "System",
        }
    }

    pub fn cycle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::System,
            Self::System => Self::Dark,
        }
    }
}

/// 0 = Dark, 1 = Light, 2 = System
static ACTIVE_THEME: AtomicU8 = AtomicU8::new(0);
/// Tracks the concrete resolved polarity when `ThemeMode::System` is active.
static RESOLVED_LIGHT: AtomicBool = AtomicBool::new(false);

// ─── Semantic Palette Tokens ────────────────────────────────────────────────
// Centralized color system: no raw Color32 literals may live outside this module.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    // 3+ clearly separated surface levels
    pub bg_base: Color32,
    pub bg_panel: Color32,
    pub bg_sidebar: Color32,
    pub bg_card: Color32,
    pub bg_card_header: Color32,
    pub bg_raised: Color32,
    pub bg_input: Color32,
    pub bg_hover: Color32,
    pub hover_bg: Color32,
    pub bg_selected: Color32,
    pub selection_bg: Color32,

    // Borders & Dividers
    pub border: Color32,
    pub border_subtle: Color32,
    pub border_bright: Color32,
    pub border_strong: Color32,
    pub border_glow: Color32,
    pub focus_ring: Color32,

    // Typography (WCAG AA >= 4.5:1 for body text)
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub text_disabled: Color32,

    // Single UI Accent + accessible text/on-accent variants
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_text: Color32,
    pub on_accent: Color32,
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
    pub info: Color32,

    // Color-blind-safe 6-series chart palette (Okabe-Ito-inspired)
    pub series: [Color32; 6],

    // Status surfaces (soft tint, non-button appearance)
    pub ok_bg: Color32,
    pub warn_bg: Color32,
    pub danger_bg: Color32,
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
    pub fn dark() -> Self {
        Self::default_cyber_dark()
    }

    pub fn light() -> Self {
        Self::default_light()
    }

    pub fn default_cyber_dark() -> Self {
        // Calm "Engineering Instrument" dark palette — preserved verbatim as reference.
        let bg_base = Color32::from_rgb(11, 14, 20); // #0B0E14 deepest canvas
        let bg_panel = Color32::from_rgb(18, 23, 32); // #121720 chrome panels / sidebar
        let bg_card = Color32::from_rgb(22, 28, 39); // #161C27 cards
        let bg_card_header = Color32::from_rgb(26, 33, 46); // #1A212E card headers
        let bg_raised = Color32::from_rgb(29, 37, 52); // #1D2534 elevated inputs/pills
        let bg_hover = Color32::from_rgb(36, 46, 64); // #242E40
        let bg_selected = Color32::from_rgb(38, 56, 78); // #26384E

        let border = Color32::from_rgb(43, 53, 72); // #2B3548
        let border_subtle = Color32::from_rgb(30, 38, 52); // #1E2634
        let border_bright = Color32::from_rgb(71, 85, 108); // #47556C
        let border_strong = Color32::from_rgb(100, 116, 139); // #64748B (>=3.5:1 on bg_card)

        let ok = Color32::from_rgb(52, 211, 153); // #34D399
        let warn = Color32::from_rgb(251, 191, 36); // #FBBF24
        let danger = Color32::from_rgb(248, 113, 113); // #F87171
        let accent = Color32::from_rgb(56, 189, 248); // #38BDF8 (single UI accent)
        let accent_hover = Color32::from_rgb(125, 211, 252); // #7DD3FC
        let text_muted = Color32::from_rgb(130, 146, 168); // #8292A8 (>4.6:1 on bg_raised)

        let ok_bg = Color32::from_rgba_unmultiplied(52, 211, 153, 28);
        let warn_bg = Color32::from_rgba_unmultiplied(251, 191, 36, 28);
        let danger_bg = Color32::from_rgba_unmultiplied(248, 113, 113, 28);
        let status_accent_bg = Color32::from_rgba_unmultiplied(56, 189, 248, 28);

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
            bg_base,
            bg_panel,
            bg_sidebar: bg_panel,
            bg_card,
            bg_card_header,
            bg_raised,
            bg_input: bg_raised,
            bg_hover,
            hover_bg: bg_hover,
            bg_selected,
            selection_bg: status_accent_bg,

            border,
            border_subtle,
            border_bright,
            border_strong,
            border_glow: accent,
            focus_ring: accent,

            text_primary: Color32::from_rgb(230, 237, 243), // #E6EDF3 (>13:1 on bg_card)
            text_secondary: Color32::from_rgb(166, 179, 198), // #A6B3C6 (>7.5:1 on bg_raised)
            text_muted,
            text_disabled: text_muted,

            accent,
            accent_hover,
            accent_text: accent,
            on_accent: bg_base,
            accent_blue: series[0],
            accent_green: ok,
            accent_orange: series[1],
            accent_purple: series[3],
            accent_red: danger,

            ok,
            warn,
            danger,
            err: danger,
            info: accent,

            series,

            ok_bg,
            warn_bg,
            danger_bg,
            status_ok_bg: ok_bg,
            status_ok_border: Color32::from_rgba_unmultiplied(52, 211, 153, 80),
            status_warn_bg: warn_bg,
            status_warn_border: Color32::from_rgba_unmultiplied(251, 191, 36, 80),
            status_err_bg: danger_bg,
            status_err_border: Color32::from_rgba_unmultiplied(248, 113, 113, 80),
            status_accent_bg,
            status_accent_border: Color32::from_rgba_unmultiplied(56, 189, 248, 84),

            nav_active_bg: status_accent_bg,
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
            cta_hover_bg: accent_hover,
            cta_pressed_bg: Color32::from_rgb(14, 165, 233),
        }
    }

    pub fn default_light() -> Self {
        // Calm, neutral, slightly warm-gray "paper and ink" instrument palette.
        // Zero lavender/blue wash on surfaces; 3 clearly distinct depths + visible hairlines.
        let bg_base = Color32::from_rgb(238, 240, 242); // #EEF0F2 neutral paper canvas
        let bg_sidebar = Color32::from_rgb(228, 231, 235); // #E4E7EB slightly darker chrome/sidebar
        let bg_card = Color32::from_rgb(255, 255, 255); // #FFFFFF crisp white card
        let bg_card_header = Color32::from_rgb(247, 248, 249); // #F7F8F9 subtle header band
        let bg_raised = Color32::from_rgb(242, 244, 246); // #F2F4F6 chips, inputs, pills
        let bg_hover = Color32::from_rgb(226, 230, 234); // #E2E6EA
        let bg_selected = Color32::from_rgb(216, 230, 238); // #D8E6EE subtle cyan-gray selection

        let border = Color32::from_rgb(196, 202, 210); // #C4CAD2 visible 1px hairline
        let border_subtle = Color32::from_rgb(214, 220, 226); // #D6DCE2 inner grid/dividers
        let border_strong = Color32::from_rgb(110, 120, 134); // #6E7886 (>=3.8:1 interactive border)

        // Deep cyan/teal accent — same hue family as dark #38BDF8, darkened for WCAG AA on white.
        let accent = Color32::from_rgb(3, 105, 161); // #0369A1 (5.9:1 on white & white-on-accent)
        let accent_hover = Color32::from_rgb(7, 89, 133); // #075985 (7.3:1 on white)
        let accent_text = Color32::from_rgb(7, 89, 133); // #075985
        let on_accent = Color32::WHITE;

        // Saturated, darker semantic status ink + opaque tinted backgrounds (high contrast >= 4.5:1)
        let ok = Color32::from_rgb(4, 120, 87); // #047857
        let ok_bg = Color32::from_rgb(227, 243, 236); // #E3F3EC
        let warn = Color32::from_rgb(154, 77, 0); // #9A4D00
        let warn_bg = Color32::from_rgb(250, 240, 225); // #FAF0E1
        let danger = Color32::from_rgb(185, 28, 28); // #B91C1C
        let danger_bg = Color32::from_rgb(251, 234, 234); // #FBEAEA
        let info = accent_text;
        let status_accent_bg = Color32::from_rgb(228, 240, 247); // #E4F0F7

        // Neutral ink hierarchy — no pale gray small text.
        let text_primary = Color32::from_rgb(20, 25, 31); // #14191F (~17.6:1 on white)
        let text_secondary = Color32::from_rgb(61, 70, 82); // #3D4652 (~9.7:1 on white)
        let text_muted = Color32::from_rgb(85, 96, 110); // #55606E (~6.4:1 on white)
        let text_disabled = Color32::from_rgb(105, 116, 130); // #697482 (~4.7:1 on white)

        // Okabe-Ito-inspired series calibrated for crisp legibility on white backgrounds
        let series = [
            Color32::from_rgb(0, 104, 168),  // 0: Deep Blue (PDR)
            Color32::from_rgb(192, 108, 0),  // 1: Amber/Orange (Latency)
            Color32::from_rgb(0, 127, 95),   // 2: Teal-Green (Packet Rate)
            Color32::from_rgb(156, 65, 117), // 3: Reddish Purple
            Color32::from_rgb(138, 115, 0),  // 4: Dark Ochre
            Color32::from_rgb(192, 74, 0),   // 5: Vermilion
        ];

        Self {
            bg_base,
            bg_panel: bg_sidebar,
            bg_sidebar,
            bg_card,
            bg_card_header,
            bg_raised,
            bg_input: bg_card,
            bg_hover,
            hover_bg: bg_hover,
            bg_selected,
            selection_bg: status_accent_bg,

            border,
            border_subtle,
            border_bright: border_strong,
            border_strong,
            border_glow: accent,
            focus_ring: accent,

            text_primary,
            text_secondary,
            text_muted,
            text_disabled,

            accent,
            accent_hover,
            accent_text,
            on_accent,
            accent_blue: series[0],
            accent_green: ok,
            accent_orange: series[1],
            accent_purple: series[3],
            accent_red: danger,

            ok,
            warn,
            danger,
            err: danger,
            info,

            series,

            ok_bg,
            warn_bg,
            danger_bg,
            status_ok_bg: ok_bg,
            status_ok_border: Color32::from_rgb(134, 199, 174),
            status_warn_bg: warn_bg,
            status_warn_border: Color32::from_rgb(220, 180, 122),
            status_err_bg: danger_bg,
            status_err_border: Color32::from_rgb(224, 152, 152),
            status_accent_bg,
            status_accent_border: Color32::from_rgb(138, 189, 219),

            nav_active_bg: status_accent_bg,
            nav_active_fg: accent_text,
            transparent: Color32::TRANSPARENT,

            chart_grid: Color32::from_rgb(214, 220, 226),
            chart_point_core: bg_card,
            chart_selection_bg: status_accent_bg,
            track_bg: Color32::from_rgb(224, 228, 232),
            canvas_dot: Color32::from_rgb(186, 193, 202),
            node_gateway_bg: Color32::from_rgb(224, 239, 248),
            node_gateway_ring: Color32::from_rgba_unmultiplied(3, 105, 161, 86),
            node_relay_bg: Color32::from_rgb(232, 236, 241),
            node_sleeping_bg: warn_bg,
            cta_hover_bg: accent_hover,
            cta_pressed_bg: Color32::from_rgb(12, 74, 110),
        }
    }

    /// Returns a translucent tint of any semantic token (centralized alpha helper).
    #[inline]
    pub fn with_alpha(color: Color32, alpha: u8) -> Color32 {
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
    }

    /// Composite a possibly-translucent foreground over an opaque background for contrast checks.
    #[cfg(test)]
    fn composite_over(fg: Color32, bg: Color32) -> Color32 {
        let a = fg.a() as f32 / 255.0;
        let ch = |f: u8, b: u8| ((f as f32 * a) + (b as f32 * (1.0 - a))).round() as u8;
        Color32::from_rgb(ch(fg.r(), bg.r()), ch(fg.g(), bg.g()), ch(fg.b(), bg.b()))
    }
}

pub fn palette() -> Palette {
    if Theme::is_light_active() {
        Palette::light()
    } else {
        Palette::dark()
    }
}

pub struct Theme;

impl Theme {
    #[inline]
    pub fn mode() -> ThemeMode {
        match ACTIVE_THEME.load(Ordering::Relaxed) {
            1 => ThemeMode::Light,
            2 => ThemeMode::System,
            _ => ThemeMode::Dark,
        }
    }

    #[inline]
    pub fn is_light_active() -> bool {
        match Self::mode() {
            ThemeMode::Light => true,
            ThemeMode::Dark => false,
            ThemeMode::System => RESOLVED_LIGHT.load(Ordering::Relaxed),
        }
    }

    #[inline]
    pub fn set_mode(mode: ThemeMode) {
        let code = match mode {
            ThemeMode::Dark => 0,
            ThemeMode::Light => 1,
            ThemeMode::System => 2,
        };
        ACTIVE_THEME.store(code, Ordering::Relaxed);
        if mode == ThemeMode::Light {
            RESOLVED_LIGHT.store(true, Ordering::Relaxed);
        } else if mode == ThemeMode::Dark {
            RESOLVED_LIGHT.store(false, Ordering::Relaxed);
        }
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

    pub fn apply(ctx: &egui::Context, p: &Palette, light: bool) {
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

        let mut v = if light {
            Visuals::light()
        } else {
            Visuals::dark()
        };
        v.window_fill = p.bg_card;
        v.panel_fill = p.bg_panel;
        v.faint_bg_color = p.bg_raised;
        v.extreme_bg_color = p.bg_input;
        v.window_stroke = Stroke::new(1.0, p.border);
        v.window_shadow = Shadow::NONE;
        // One subtle elevation shadow for popups/menus in Light Mode only.
        v.popup_shadow = if light {
            Shadow {
                offset: [0, 3],
                blur: 10,
                spread: 0,
                color: Palette::with_alpha(p.text_primary, 24),
            }
        } else {
            Shadow::NONE
        };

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

        v.widgets.hovered.bg_fill = p.hover_bg;
        v.widgets.hovered.weak_bg_fill = p.hover_bg;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.border_strong);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.hovered.corner_radius = r8;

        v.widgets.active.bg_fill = p.bg_selected;
        v.widgets.active.weak_bg_fill = p.bg_selected;
        v.widgets.active.bg_stroke = Stroke::new(1.2, p.focus_ring);
        v.widgets.active.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.active.corner_radius = r8;

        v.widgets.open.bg_fill = p.hover_bg;
        v.widgets.open.weak_bg_fill = p.hover_bg;
        v.widgets.open.bg_stroke = Stroke::new(1.0, p.focus_ring);
        v.widgets.open.fg_stroke = Stroke::new(1.0, p.text_primary);
        v.widgets.open.corner_radius = r8;

        v.selection.bg_fill = p.selection_bg;
        v.selection.stroke = Stroke::new(1.0, p.focus_ring);

        v.hyperlink_color = p.accent_text;
        v.slider_trailing_fill = true;

        style.visuals = v;
        if light {
            ctx.set_style_of(egui::Theme::Light, style);
            ctx.set_theme(egui::ThemePreference::Light);
        } else {
            ctx.set_style_of(egui::Theme::Dark, style);
            ctx.set_theme(egui::ThemePreference::Dark);
        }
    }

    pub fn apply_to_ctx(ctx: &egui::Context) {
        let fonts_id = egui::Id::new("radwio_fonts_ready");
        let mode_id = egui::Id::new("radwio_applied_theme_mode");
        let resolved_id = egui::Id::new("radwio_applied_resolved_light");
        let mode = Self::mode();

        let fonts_ready = ctx.data(|d| d.get_temp::<bool>(fonts_id).unwrap_or(false));
        if !fonts_ready {
            Self::setup_fonts(ctx);
            ctx.data_mut(|d| d.insert_temp(fonts_id, true));
        }

        let resolved_light = match mode {
            ThemeMode::Light => true,
            ThemeMode::Dark => false,
            ThemeMode::System => matches!(ctx.system_theme(), Some(egui::Theme::Light)),
        };
        RESOLVED_LIGHT.store(resolved_light, Ordering::Relaxed);

        let last_mode = ctx.data(|d| d.get_temp::<ThemeMode>(mode_id));
        let last_resolved = ctx.data(|d| d.get_temp::<bool>(resolved_id));
        if last_mode == Some(mode) && last_resolved == Some(resolved_light) {
            return;
        }
        ctx.data_mut(|d| {
            d.insert_temp(mode_id, mode);
            d.insert_temp(resolved_id, resolved_light);
        });

        let p = if resolved_light {
            Palette::light()
        } else {
            Palette::dark()
        };
        Self::apply(ctx, &p, resolved_light);
        if mode == ThemeMode::System {
            // Preserve ThemePreference::System so native window decorations and live OS changes stay synced.
            ctx.set_theme(egui::ThemePreference::System);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rel_luminance(c: Color32) -> f32 {
        let lin = |v: u8| {
            let s = v as f32 / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    }

    fn contrast_ratio(fg: Color32, bg: Color32) -> f32 {
        let fg_eff = if fg.a() < 255 {
            Palette::composite_over(fg, bg)
        } else {
            fg
        };
        let (l1, l2) = (rel_luminance(fg_eff), rel_luminance(bg));
        let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    fn assert_palette_wcag(name: &str, p: Palette) {
        let body_pairs = [
            ("text_primary on bg_base", p.text_primary, p.bg_base),
            ("text_primary on bg_card", p.text_primary, p.bg_card),
            ("text_primary on bg_raised", p.text_primary, p.bg_raised),
            ("text_primary on bg_input", p.text_primary, p.bg_input),
            ("text_secondary on bg_base", p.text_secondary, p.bg_base),
            ("text_secondary on bg_card", p.text_secondary, p.bg_card),
            ("text_secondary on bg_raised", p.text_secondary, p.bg_raised),
            ("text_secondary on bg_input", p.text_secondary, p.bg_input),
            ("accent_text on bg_card", p.accent_text, p.bg_card),
            ("on_accent on accent", p.on_accent, p.accent),
            (
                "ok on ok_bg(over card)",
                p.ok,
                Palette::composite_over(p.ok_bg, p.bg_card),
            ),
            (
                "warn on warn_bg(over card)",
                p.warn,
                Palette::composite_over(p.warn_bg, p.bg_card),
            ),
            (
                "danger on danger_bg(over card)",
                p.danger,
                Palette::composite_over(p.danger_bg, p.bg_card),
            ),
            (
                "info on status_accent_bg(over card)",
                p.info,
                Palette::composite_over(p.status_accent_bg, p.bg_card),
            ),
        ];

        for (label, fg, bg) in body_pairs {
            let ratio = contrast_ratio(fg, bg);
            assert!(
                ratio >= 4.5,
                "[{name}] WCAG AA body contrast failed for '{label}': {ratio:.2}:1 (need >= 4.5:1)"
            );
        }

        let ui_pairs = [
            ("text_muted on bg_base", p.text_muted, p.bg_base),
            ("text_muted on bg_card", p.text_muted, p.bg_card),
            ("text_muted on bg_raised", p.text_muted, p.bg_raised),
            ("border_strong on bg_card", p.border_strong, p.bg_card),
        ];
        for (label, fg, bg) in ui_pairs {
            let ratio = contrast_ratio(fg, bg);
            assert!(
                ratio >= 3.0,
                "[{name}] WCAG AA UI/hint contrast failed for '{label}': {ratio:.2}:1 (need >= 3.0:1)"
            );
        }
    }

    #[test]
    fn test_wcag_contrast_both_palettes() {
        assert_palette_wcag("Dark", Palette::dark());
        assert_palette_wcag("Light", Palette::light());
    }

    #[test]
    fn test_light_palette_has_no_lavender_tint_and_distinct_surfaces() {
        let l = Palette::light();
        // Neutral paper canvas: channels stay tightly balanced (no blue/lavender cast)
        assert!(l.bg_base.b().abs_diff(l.bg_base.r()) <= 6);
        assert_ne!(l.bg_base, l.bg_card);
        assert_ne!(l.bg_base, l.bg_sidebar);
        assert_ne!(l.bg_card, l.bg_raised);
        assert_eq!(ThemeMode::from_str_lossy("system"), ThemeMode::System);
    }
}
