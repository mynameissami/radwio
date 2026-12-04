# radwio — Theme & Light Mode Implementation

This document describes the centralized theme architecture supporting both **Dark Instrument** and **Light Daylight** modes across `radwio-ui` and `radwio-app`.

---

## Architecture Overview

### 1. Theme State & Palette Tokens (`crates/radwio-ui/src/theme.rs`)
- **`ThemeMode`**: Explicit enum with `ThemeMode::Dark` (`"Dark Instrument"`) and `ThemeMode::Light` (`"Light Daylight"`), serialized as `"dark"` / `"light"` for persistence and parsed via `ThemeMode::from_str_lossy`.
- **Thread-Safe Runtime Mode**: `Theme::mode()` and `Theme::set_mode(ThemeMode)` store the active mode in an `AtomicU8`, allowing immediate theme switching across frames without resetting simulation state, hardware connections, or active navigation view.
- **`Palette` Semantic Tokens**: Expanded `Palette` so both `Palette::default_cyber_dark()` and `Palette::default_light()` provide full coverage for:
  - Surfaces (`bg_base`, `bg_panel`, `bg_raised`, `bg_card`, `bg_card_header`, `bg_hover`, `bg_selected`)
  - Borders (`border`, `border_subtle`, `border_bright`, `border_glow`)
  - Typography (`text_primary`, `text_secondary`, `text_disabled`)
  - Data visualization & status accents (`accent`, `accent_blue`, `accent_green`, `accent_orange`, `accent_purple`, `accent_red`, `ok`, `warn`, `err`)
  - Semantic status pills/badges (`status_ok_bg`, `status_ok_border`, `status_warn_bg`, `status_warn_border`, `status_err_bg`, `status_err_border`, `status_accent_bg`, `status_accent_border`)
  - Charts, progress tracks, topology canvas, and CTA buttons (`chart_grid`, `chart_point_core`, `chart_selection_bg`, `track_bg`, `canvas_dot`, `node_gateway_bg`, `node_gateway_ring`, `node_relay_bg`, `node_sleeping_bg`, `cta_hover_bg`, `cta_pressed_bg`)
- **`Theme::apply_to_ctx`**: Configures `Visuals::dark()` or `Visuals::light()`, maps widget states (`noninteractive`, `inactive`, `hovered`, `active`, `open`, `selection`) to `Theme::p()`, applies crisp `fg_stroke` contrast using `p.text_primary`, and synchronizes `ctx.set_style_of(...)` + `ctx.set_theme(...)`.

### 2. Removal of Legacy Hardcoded Dark Colors
Removed the legacy dark-only `Theme::BG_*`, `Theme::TEXT_*`, `Theme::BORDER_*`, and `Theme::ACCENT_*` constants and migrated all components, widgets, and views to dynamic `Theme::p()` tokens:
- `crates/radwio-ui/src/components/{badge,card,metric,signal}.rs`
- `crates/radwio-ui/src/widgets/{pill,device_status,power_widget,stat_tile,metrics_chart,quick_controls}.rs`
- `crates/radwio-ui/src/views/{dashboard,hardware,power,topology,settings}.rs`

### 3. Light Mode Color Calibration & Font Setup
- **Lexend Font**: Embedded `Lexend-Regular.ttf` as the primary proportional font in `Theme::build_font_definitions()`, ensuring clean typography across all views.
- **Vibrant & Colorful Palette**: `Palette::default_light()` uses a rich daylight canvas (`#E8F0FF` sky base, `#E0EAFC` panel, `#FFFFFF` crisp card floating surfaces), high-contrast slate-ink typography (`#0A162D` primary, `#283750` secondary, `#505F78` muted), and vibrant engineering accents:
  - Electric Turquoise Accent: `#00B4DC`
  - Bright Cobalt Blue: `#1C78F0`
  - Vivid Emerald Green: `#05C878`
  - Vivid Tangerine Orange: `#FB8420`
  - Rich Violet Purple: `#935FF6`
  - Bright Crimson Red: `#F43941`
  - Soft Status Fills: Ok (`#E1FFF5`), Warn (`#FFF7E1`), Err (`#FFE6E2`), Accent (`#D6F5FF`)

### 4. Settings UI & Persistence (`crates/radwio-ui/src/views/settings.rs`, `crates/radwio-app/src/paths.rs`, `crates/radwio-app/src/main.rs`)
- **Settings Selector**: `SettingsView::show` renders interactive theme selection buttons (`Dark Instrument` / `Light Daylight`) alongside an active theme status pill.
- **Immediate Application**: Switching theme in `RadwioApp` calls `Theme::set_mode`, `Theme::apply_to_ctx(ui.ctx())`, and `ui.ctx().request_repaint()` immediately without interrupting running sessions.
- **Persistence**: `paths::save_theme_mode` / `paths::load_theme_mode` stores `theme_mode` in `<user_data_dir>/settings.json` (with fallback to `radwio_settings.json`). `main.rs` loads the saved preference at startup before constructing `RadwioApp`.

---

## Automated Verification
- `radwio_ui::tests::test_theme_mode_switching_and_palette_contrast`: Verifies runtime switching, string parsing, and Dark vs. Light luminance separation.
- `radwio_ui::tests::test_all_views_and_dual_wio_nodes_render_at_1280x720_and_1920x1080`: Exercises views across both `ThemeMode::Dark` and `ThemeMode::Light` at both `1280x720` and `1920x1080`.
- `radwio::paths::tests::persists_and_restores_theme_mode`: Verifies Light/Dark save-and-restore roundtrips using temporary storage.
