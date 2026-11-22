---
name: egui-design
description: Visual design system and workflow for the LoRaScope egui/eframe UI (crate lorascope-ui). Use whenever restyling, adding, or reviewing any UI code so the app looks like a calm, modern dark engineering instrument instead of default egui.
---

# LoRaScope egui Design System

Goal: a sleek, modern, dark "instrument" UI in the spirit of Linear, Grafana and Zed. Dense but breathable, high contrast where it matters, quiet everywhere else. It must never look like default egui.

Scope: only touch `lorascope-ui` (and `lorascope-app` for font/theme setup at startup). Do not change domain, simulation, storage or worker-channel logic.

## 0. Known problems to fix (from the current UI)
- Too many competing accent colors (cyan, green, amber, red, purple, blue).
- Every panel is a card with a colored left border. Remove this pattern entirely.
- Body text is small, grey and low contrast; all text is about the same size.
- Spacing and padding differ from panel to panel.
- Default flat grey egui buttons and 1px square outlines on everything.
- Emoji-style icons mixed with text.
- Page title, status pill and section headings have no clear hierarchy.

## 1. Architecture rules
1. All styling lives in `lorascope-ui/src/theme.rs`, applied once at startup (`ctx.set_visuals`, `ctx.set_style`, `ctx.set_fonts`). Panels never set colors, rounding or spacing ad hoc.
2. Define a `Palette` struct and expose it via a `theme::palette()` helper. No raw `Color32::from_rgb(..)` literals outside `theme.rs`.
3. Reusable widgets go in `lorascope-ui/src/widgets/`. Panels compose these instead of hand-building `Frame`s:
   - `card(ui, |ui| ..)` and `section_header(ui, icon, title, subtitle)`
   - `status_pill(ui, Status, text)` and `provenance_badge(ui, Provenance)`
   - `primary_button`, `secondary_button`, `icon_button`
   - `stat_tile(ui, label, value, delta)` for dashboard metrics
   - `kv_row(ui, key, value)` for the inspector
4. Keep every file under ~200 lines. Split big panels into sub-views.
5. Never block the UI thread. Simulation and DB work stays on the worker thread. Call `ctx.request_repaint()` only when state changes or an animation is active, not every frame.
6. Check the egui version in `Cargo.toml` before writing code. API names changed across versions (`Rounding` became `CornerRadius` in 0.31, `Margin` fields became `i8`, `Frame` and `Shadow` APIs changed). Don't guess.

## 2. Palette (dark, slate base, ONE accent)

| Role | Hex | Use |
|---|---|---|
| bg_base | #0B0E13 | window / central background |
| bg_panel | #0F1218 | side, top and bottom panels |
| bg_raised | #151A22 | cards, inputs, table header |
| bg_hover | #1C2330 | hovered rows and buttons |
| bg_selected | #12303A | selected row / nav item (accent at ~15%) |
| border | #222B38 | 1px dividers, low contrast |
| text_primary | #E6EAF0 | main text |
| text_secondary | #9AA6B5 | labels, descriptions (must still pass 4.5:1) |
| text_disabled | #5B6676 | disabled only |
| accent | #00E5FF | the single accent: selection, focus, primary button, active nav |
| ok | #00E676 | delivered, connected, healthy |
| warn | #FFB300 | guarded, degraded |
| err | #FF5252 | lost, failed, prohibited |

Rules:
- accent is the only decorative color. ok/warn/err appear only in status pills, packet status, and node/link state. Never as panel borders or heading colors.
- Packet status colors must be consistent app-wide: Delivered = ok, Lost = err, Collided = warn, In Flight = accent.
- Provenance is a core product principle, so it gets a distinct, always-visible badge: Simulation = accent outline, Hardware = ok outline, ImportedMeasurement = violet (#B388FF) outline. Do not reuse these colors elsewhere.
- Separate regions with surface color steps first, 1px borders second, shadows almost never.

## 3. Typography
- Load fonts with `FontDefinitions`: Inter (proportional) and JetBrains Mono (monospace). Embed with `include_bytes!`.
- Scale (set in `style.text_styles`): Heading 20, Body 14, Button 14, Small 12, Monospace 13.
- Page titles: Heading, text_primary. Section headers: 13 uppercase-ish label with letter spacing simulated by small size and text_secondary. Values: text_primary. Labels: text_secondary.
- All numbers (time, RSSI, SNR, TOA, packet ids, hex) use monospace. Right-align numeric columns.

## 4. Spacing, shape, motion
- Spacing scale: 4 / 8 / 12 / 16 / 24 only. Use it for `item_spacing`, `button_padding`, `Frame::inner_margin`, panel margins.
- Default: `item_spacing = (8, 8)`, `button_padding = (12, 6)`, `interact_size.y = 28`, panel inner margin 16.
- Corner radius: 6 for widgets, 10 for cards and panels, full pill for status pills.
- Strokes: 1px, border color. Focus ring: 1px accent.
- Set all widget states in `Visuals.widgets`: noninteractive, inactive, hovered, active, open. Hover and active must be visibly different from rest. Selection uses `bg_selected` with an accent text or stroke.
- Disable egui's default heavy window and popup shadows or make them subtle.
- Animations: use `ctx.animate_bool_with_time` or `animate_value_with_time` at 0.12-0.18s for hover and selection transitions. Never animate layout.

## 5. Component specs

### TopToolbar (height ~48)
- Left: mode pill (provenance badge style) then hardware status pill (dot plus text, dot color = ok/err/idle).
- Center: Run (primary, accent fill, dark text), Step, Reset (secondary). Run toggles to Pause.
- Speed control: a single segmented control (1x / 2x / 5x / 10x), selected segment in bg_selected plus accent text. Batch is a secondary button.
- Right: virtual clock in a monospace chip, then Save Experiment as secondary with icon.
- Thin bottom border only. No buttons with different heights.

### NavigationSidebar (width ~208)
- Group labels (Simulate & Analyze, Lab & Persistence) in Small, text_secondary, 12px above each group.
- Items: icon plus label, 36px tall, 8px radius. Selected = bg_selected background plus accent icon and text and a 2px accent bar on the left edge. Hover = bg_hover.
- Project workspace footer: compact card pinned to the bottom, with a small "SQLite" status dot.

### Central workspace
- Page header row: Heading title on the left, status pill inline, actions on the right. 24px below it before content.
- Content max width ~960px for forms (Hardware, Settings). Dashboard and Topology use full width.
- Use `card()` for groups. A card has a bg_raised fill, 1px border, 10px radius, 16px padding, and a section_header (icon, title, optional muted subtitle). No colored side borders.

### Hardware page (the screenshot page)
- Serial Port: a labelled form row (label above input, 12px gap). Text input with bg_base fill and border. Baud rate as a dropdown or read-only chip. Connect Hardware = primary button; becomes Disconnect (secondary, err tint on hover) when connected.
- Safety Policy: render the three categories as a clean list. Each row = status_pill (Allowed = ok, Guarded = warn, Prohibited = err, filled at low alpha with colored text) plus text_secondary description. The card header uses a shield icon in text_primary, not amber.
- Serial Terminal Monitor: bg_base fill, monospace 13, text_secondary prompt lines with `>>` in accent, auto-scroll, a toolbar row with Clear and Copy icon buttons. Fixed min height 160.

### TopologyView (2D canvas)
- Background: bg_base with a subtle dot or line grid (every 32px, border color at ~40% alpha). Draw with `ui.painter()`.
- Gateway: larger circle, accent ring plus soft glow (2-3 concentric low-alpha circles). End nodes: bg_raised fill, 1.5px border, role icon, label below in Small.
- Links: 1.5px, border color at rest. Active transmission: accent line with an animated pulse dot travelling along it. Lost packets: err-colored fade-out at the point of loss.
- Selected node: accent ring. Hovered: brighter border and cursor change. Keep node dragging.
- Add a small legend and zoom/reset controls as an overlay in a corner (bg_raised at ~90% alpha).

### RightInspector (width ~300)
- Empty state: centered muted icon, a title in text_primary, one muted line. Keep it, but make the icon text_disabled.
- Selected: header (type icon, name, provenance badge), then grouped sections using `kv_row` (label text_secondary left, monospace value right). Editable properties use compact inputs with units shown as suffix.

### BottomPanel (resizable)
- Tabs as underlined text tabs (accent underline on selected), with count shown as a small muted badge ("Packet Stream 50"), not inside the label text.
- Provenance badge right-aligned in the tab bar.
- Packet table: `egui_extras::TableBuilder`, striped, row height 24, sticky header in bg_raised with text_secondary labels. Columns: #, time (ms), status pill, source, destination, RSSI, SNR, TOA. Numeric columns right-aligned and monospace. Selecting a row selects the packet in the Inspector.
- Event log: one line per event, monospace, `#id` in text_disabled, time in accent, event kind as a small outlined chip, details in text_secondary. Make `PacketReceived` ok, `TransmissionStarted` accent, drops err; keep other kinds neutral.
- Filter bar above the table: search input plus status filter chips.

### Dashboard
- Top row of `stat_tile`s: Packets Sent, Packets Received, PDR, Loss, Avg Latency, Airtime. Large monospace value (24), small label, optional delta.
- Charts with `egui_plot`: PDR over time, airtime per node. Use accent for the main series, then neutral greys for others. Light grid, no chart borders.

## 6. Suggested crates
`egui-phosphor` (one icon family, no emoji), `egui_extras` (tables), `egui_plot` (charts), `egui_dock` (only if dockable panels are wanted), `egui_kittest` (snapshot tests so the agent can inspect its own output). Add them only if they are compatible with the egui version in use.

## 7. Workflow
1. Read this file and `Cargo.toml`. Note the egui version.
2. Implement `theme.rs` (palette, fonts, visuals, spacing, text styles) and `widgets/` in one pass. Build and screenshot an existing screen to confirm the global change.
3. Restyle panels in this order: TopToolbar, NavigationSidebar, BottomPanel, RightInspector, Hardware page, TopologyView, Dashboard, remaining pages.
4. After each panel: run the app, screenshot, and compare with the previous screenshot. Check contrast, alignment, spacing consistency and hover/selected states before moving on. If the window can't be run, add an `egui_kittest` snapshot test and review the image.
5. Run `cargo fmt` and `cargo clippy` after each step. Do not leave dead styling code.

## 8. Definition of done
- Exactly one accent color in use; status colors only on status elements.
- No colored card borders, no emoji icons, no hard-coded colors outside `theme.rs`.
- Every interactive element has distinct rest, hover, active and focus states.
- Spacing uses only the 4/8/12/16/24 scale.
- Text is readable at 100% scale (secondary text >= 4.5:1 against its background).
- The UI stays smooth at 60 FPS with the simulation running at 10x.
