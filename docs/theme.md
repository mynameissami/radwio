# radwio Theme & Token System

> **Rule:** No raw `Color32::`, `from_rgb`, `from_gray`, or `from_rgba` literals may exist outside `crates/radwio-ui/src/theme.rs`. All widgets, views, charts, icons, and custom painters read semantic colors exclusively through `Theme::p()`.

## Theme Modes
- **`Dark` (`"dark"`):** *Dark Instrument* reference palette (default).
- **`Light` (`"light"`):** *Light Paper* neutral warm-gray "paper and ink" palette (no lavender/blue wash).
- **`System` (`"system"`):** Follows the OS polarity via `egui::Context::system_theme()` and updates live when the OS setting changes.

Preferences are persisted in `settings.json` (`theme_mode`) and applied inside `eframe`'s startup callback (`Theme::apply_to_ctx`) before frame 0 to prevent flashes. Users can switch themes from **Settings → Visual Theme** or via the compact cycle button in the top toolbar.

## Semantic Token Table

| Token | Dark Instrument | Light Paper | Usage |
| --- | --- | --- | --- |
| `bg_base` | `#0B0E14` | `#EEF0F2` | Deepest canvas / chart & topology plot background |
| `bg_panel` / `bg_sidebar` | `#121720` | `#E4E7EB` | Top bar, sidebar, bottom status bar, inspector panel |
| `bg_card` | `#161C27` | `#FFFFFF` | Dashboard & page card surfaces |
| `bg_card_header` | `#1A212E` | `#F7F8F9` | Subtle card header tint |
| `bg_raised` | `#1D2534` | `#F2F4F6` | Elevated pills, chips, inactive buttons |
| `bg_input` | `#1D2534` | `#FFFFFF` | Text inputs and editable fields |
| `bg_hover` / `hover_bg` | `#242E40` | `#E2E6EA` | Interactive hover background |
| `bg_selected` | `#26384E` | `#D8E6EE` | Selected row/item fill |
| `selection_bg` | `rgba(56,189,248,28)` | `#E4F0F7` | Text selection and subtle active tint |
| `border` | `#2B3548` | `#C4CAD2` | Primary 1px card & panel hairline |
| `border_subtle` | `#1E2634` | `#D6DCE2` | Inner plot borders and subtle dividers |
| `border_strong` | `#64748B` | `#6E7886` | Hovered/interactive borders (`>= 3:1` on cards in both modes; raised from `#47556C` in dark mode) |
| `focus_ring` / `border_glow` | `#38BDF8` | `#0369A1` | Focused/active outline |
| `text_primary` | `#E6EDF3` | `#14191F` | Headings, values, primary body text |
| `text_secondary` | `#A6B3C6` | `#3D4652` | Labels, descriptions, table headers |
| `text_muted` | `#8292A8` | `#55606E` | Non-essential hints, axis ticks, timestamps |
| `text_disabled` | `#8292A8` | `#697482` | Disabled/inactive text |
| `accent` | `#38BDF8` | `#0369A1` | Single UI accent (primary CTA fill, active indicator) |
| `accent_hover` | `#7DD3FC` | `#075985` | Accent hover state |
| `accent_text` / `info` | `#38BDF8` | `#075985` | Accent text, hyperlinks, info badges |
| `on_accent` | `#0B0E14` | `#FFFFFF` | Foreground ink on `accent` fills |
| `ok` | `#34D399` | `#047857` | Healthy / delivered / connected indicator |
| `ok_bg` | `rgba(52,211,153,28)` | `#E3F3EC` | Soft tint behind `ok` status badges |
| `warn` | `#FBBF24` | `#9A4D00` | Warning / caution / sleeping indicator |
| `warn_bg` | `rgba(251,191,36,28)` | `#FAF0E1` | Soft tint behind `warn` status badges |
| `danger` / `err` | `#F87171` | `#B91C1C` | Error / lost / destructive action indicator |
| `danger_bg` | `rgba(248,113,113,28)` | `#FBEAEA` | Soft tint behind `danger` status badges |
| `series[0]` | `#56B4E9` | `#0068A8` | Chart series 0 (Sky / Deep Blue) |
| `series[1]` | `#E69F00` | `#C06C00` | Chart series 1 (Amber / Orange) |
| `series[2]` | `#00B686` | `#007F5F` | Chart series 2 (Teal-Green) |
| `series[3]` | `#CC79A7` | `#9C4175` | Chart series 3 (Reddish Purple) |
| `series[4]` | `#F0E442` | `#8A7300` | Chart series 4 (Yellow / Dark Ochre) |
| `series[5]` | `#D55E00` | `#C04A00` | Chart series 5 (Vermilion) |

## Verification
- `radwio_ui::theme::tests::test_wcag_contrast_both_palettes` enforces WCAG 2.1 contrast thresholds on every build/test run:
  - `>= 4.5:1` for `text_primary`, `text_secondary` on `bg_base`, `bg_card`, `bg_raised`, `bg_input`; `accent_text` on `bg_card`; `on_accent` on `accent`; `ok`/`warn`/`danger`/`info` on their respective state backgrounds.
  - `>= 3.0:1` for `text_muted` on `bg_base`, `bg_card`, `bg_raised` and `border_strong` on `bg_card`.
- Audit command: `rg -n "Color32::|from_rgb|from_gray|from_rgba" crates/ --glob '!crates/radwio-ui/src/theme.rs'`
