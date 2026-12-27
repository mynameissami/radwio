# radwio — Dashboard UI Audit Report (Phase 1)

**Workspace Version:** `v0.30.1`  
**UI Dependencies:** `egui = "0.36.2"`, `eframe = "0.36.2"`, `egui_extras = "0.36.2"` (`Cargo.toml:35-37`)  
**Baseline Theme / Fonts / Icons:**
- Theme: `crates/radwio-ui/src/theme.rs` (default `ThemeMode::Dark`, supports `ThemeMode::Light`, persisted in `settings.json` via `crates/radwio-app/src/paths.rs`).
- Fonts: `crates/radwio-ui/assets/fonts/Lexend-Regular.ttf` bundled in `Theme::build_font_definitions()` (`theme.rs:312-359`) with Linux symbol/nerd-font fallbacks.
- Icons: Custom painter vector functions in `crates/radwio-ui/src/icons.rs` (951 lines).

## Phase 0 File Map

| Surface | File Path |
|---|---|
| Top Bar | `crates/radwio-ui/src/toolbar.rs` |
| Left Sidebar | `crates/radwio-ui/src/navigation.rs` |
| Dashboard View & Hero Card | `crates/radwio-ui/src/views/dashboard.rs` |
| KPI Cards & Sparklines | `crates/radwio-ui/src/widgets/hero_stat.rs`, `crates/radwio-ui/src/widgets/sparkline.rs` |
| Topology Preview Widget | `crates/radwio-ui/src/widgets/topology_widget.rs` |
| Performance Chart | `crates/radwio-ui/src/widgets/metrics_chart.rs` |
| Device Status Card | `crates/radwio-ui/src/widgets/device_status.rs` |
| Bottom Status Bar | `crates/radwio-app/src/app.rs` (`bottom_status_bar`, lines 1630–1740) |
| Theme & Palette Tokens | `crates/radwio-ui/src/theme.rs` |
| Icons | `crates/radwio-ui/src/icons.rs` |

> **Baseline Screenshot Note:** The user attached the current Light Mode Dashboard baseline screenshot (`media_1798203115667_e383c24a.jpg`) showing the hero card, 3+2 KPI layout with empty 6th slot, clipped topology labels, mixed-unit performance chart, and empty Device Status card.

---

## Verified Issues & Fixes

### 1. Duplicated Information
- **Simulation time duplicated:**
  - Top bar: `crates/radwio-app/src/app.rs:1291-1302` renders `VIRT HH:MM:SS.t` via `TopToolbar::show` (`crates/radwio-ui/src/toolbar.rs:95-116`).
  - Bottom bar: `crates/radwio-app/src/app.rs:1677-1686` renders `{mins}:{secs}.{tenths}` again.
- **Packets, PDR, Latency duplicated:**
  - KPI cards: `crates/radwio-ui/src/views/dashboard.rs:206-270`.
  - Bottom bar: `crates/radwio-app/src/app.rs:1640-1672`.
- **Sim state duplicated across 3 surfaces:**
  - Top mode pill (`toolbar.rs:51-59`), `"Sim Ready"` / `"Sim Running"` pill (`toolbar.rs:63-90`), and Hero provenance badge (`dashboard.rs:113-120`).
- **`"Hardware"` label appears twice:**
  - Top mode switcher tab (`toolbar.rs:57-59`) and sidebar nav item (`navigation.rs:29`).
- **Root Cause:** No single ownership rule assigned each fact to one surface.
- **Fix:**
  - Keep **virtual clock**, **mode toggle**, **Run/Pause CTA**, **active experiment**, and **sim state** in `TopToolbar` (single home).
  - Remove the redundant Hero card from `DashboardView`.
  - Strip Packets, PDR, Latency, and time from `bottom_status_bar`; keep only metadata not shown elsewhere: `Seed`, `Topology Kind`, `Band / Duty-Cycle Limit` (Simulation) or `Baud / Active Port` (Hardware).
  - Rename sidebar `NavigationSection::Hardware` title from `"Hardware"` to `"Devices"` so it clearly represents the serial workbench rather than duplicating the global `"Hardware"` mode tab.

### 2. KPI Sparklines Are Meaningless
- **Confirmed:**
  - `dashboard.rs:195`: `Nodes` passes `vec![0.4_f32; topology.nodes.len().max(2)]` — a flat constant bar.
  - `dashboard.rs:225, 245`: `Packets Received` and `Delivery Ratio` share the exact same `rx_spark` vector.
  - `sparkline.rs:4-56`: Draws an unlabeled curve with no min, max, or last value, and allocates a `Vec<Pos2>` + clones it every frame (`sparkline.rs:28, 39`).
- **Root Cause:** `HeroStatTile` unconditionally draws `draw_sparkline` even for static counts.
- **Fix:**
  - Omit sparklines entirely on static/non-series cards (`Nodes`, `Packets Sent` cumulative total, `Serial Ports`, `Firmware`).
  - Add `draw_labeled_sparkline` displaying `min`, `max`, and `last` monospace labels alongside the mini-curve for real time-series metrics (`Delivery Ratio`, `Avg Latency`, `PPK2 Avg Current`).

### 3. Performance Chart Mixes Units
- **Confirmed:**
  - `crates/radwio-ui/src/widgets/metrics_chart.rs:233-298`: `PDR %`, `Latency (norm)`, and `Packet Rate` are normalized onto one `0–100%` Y-axis (`metrics_chart.rs:189-212`).
  - Raw latency (ms) and raw packet counts are hidden.
  - Series use `p.accent` and `p.accent_green` (close cyan/green hue pair with weak color-blind contrast) with zero hover tooltips.
- **Root Cause:** A single `plot_rect` maps three heterogeneous units through ad-hoc `[0, 1]` normalization.
- **Fix:**
  - Replace the single plot with **3 compact stacked sub-plots** sharing the same X-axis (`start_ms..end_ms`):
    1. `PDR (%)` — fixed `0–100%` Y-axis (`series_1`).
    2. `Latency (ms)` — auto-scaled `0..max_ms` real millisecond Y-axis (`series_2`).
    3. `Packet Rate (pkt/bin)` — auto-scaled integer count Y-axis (`series_3`).
  - In Hardware Mode: stack `TX Commands`, `RX Responses`, `Errors` with real integer counts.
  - Add interactive hover crosshair + tooltip showing exact time bucket and raw unit values.

### 4. Device Status Card Wastes Space
- **Confirmed:**
  - `dashboard.rs:425-439`: Renders `DeviceStatusWidget` unconditionally even in Simulation Mode!
  - `device_status.rs:113` and `device_status.rs:142`: `"Port"` appears **twice** (once beside the input box, once in the empty spec grid).
  - `device_status.rs:78-90`: `"Disconnected"` is styled inside a bordered box matching button chrome.
  - Three rows (`Port`, `Firmware`, `DevAddr`, `Mode / DR`) show `"—"` when disconnected.
- **Root Cause:** No Simulation-mode conditional or compact empty state.
- **Fix:**
  - **Hide `DeviceStatusWidget` completely in Simulation Mode** — replace that middle-row slot with the real **Loss Breakdown & Duty-Cycle** widget.
  - In Hardware Mode when disconnected, render a single compact status line (`No device connected` + port selector + single `Scan` and `Connect` action) with no duplicate `Port` row and no button-styled status label.

### 5. Hero Card Burns the Top Row
- **Confirmed:**
  - `dashboard.rs:78-183`: A full-width tall banner repeats `"radwio"`, `"Simulation"`, `"EU868 (1% DC)"`, and a descriptive subtitle, pushing `TopologyCanvasWidget` and `PerformanceMetricsChart` down below the fold on `1280×720`.
- **Root Cause:** Branding + primary Run CTA lived inside a separate card instead of `TopToolbar`.
- **Fix:**
  - Remove the Hero Banner Card from `DashboardView`.
  - Place the primary **`Run` / `Pause`** (Simulation) or **`Connect` / `Disconnect`** (Hardware) CTA and the **Active Experiment** indicator right inside `TopToolbar`.

### 6. Missing Domain Info (Loss Causes & Duty-Cycle Gauge)
- **Confirmed:**
  - `dashboard.rs:222`: Displays `format!("{} lost", stats.total_lost + stats.total_collided)` with zero breakdown.
  - `dashboard.rs:122-135`: Displays `"EU868 (1% DC)"` with no utilization indicator.
- **Engine Exposure Check (no engine edits needed!):**
  - `radwio-analytics::LossBreakdown` (`crates/radwio-analytics/src/lib.rs:21-40`) **already computes**: `collision`, `sensitivity_or_snr`, `routing_or_hop_limit`, `ack_timeout`, `duty_cycle_exceeded`, `channel_loss`.
  - `radwio-analytics::NodeAnalytics` (`crates/radwio-analytics/src/lib.rs:43-57, 274-278`) **already computes** per-node `duty_cycle_pct` from `airtime_ms / virtual_time_ms`.
  - `RegionalBand::duty_cycle_limit()` (`crates/radwio-domain/src/radio.rs:108-113`) **already exposes** the `1%` (`0.01`) cap for `EU868`/`AS923`.
- **Fix:**
  - Compute `NetworkAnalytics::compute(...)` in `DashboardView` (read-only; zero simulation engine edits!) and add a dedicated **Loss Breakdown & Duty-Cycle** widget displaying horizontal bar counts per loss cause and a duty-cycle gauge (`max_node_duty_cycle_pct` vs regulatory `1.0%` limit, or `"Unregulated dwell-time"` for `US915`/`AU915`).

### 7. Misleading Metric Semantics
- **Confirmed:**
  - `dashboard.rs:233-244` & `hero_stat.rs:92-102`: The green up-arrow from `pdr_dir` sits directly before `delta_text = "{:.1}ms air"`, visually implying more airtime is positive.
  - `dashboard.rs:253-257`: `"{:.0}-{:.0}ms"` lacks a descriptive label.
  - `dashboard.rs:234`: `stats.delivery_ratio >= 0.8` is an opaque binary threshold with no warning/bad tier.
- **Fix:**
  - Remove the arrow from airtime (`"{:.1} ms total air"`, neutral secondary text).
  - Label latency range explicitly (`"Range: {:.0}–{:.0} ms"`).
  - Define explicit PDR thresholds (`Good ≥ 90%` -> `ok`, `Warn 75–89.9%` -> `warn`, `Poor < 75%` -> `err`), applying semantic color to the **PDR value** with a threshold hover tooltip.

### 8. Topology Preview Clipping & Ambiguous Visuals
- **Confirmed:**
  - `crates/radwio-ui/src/widgets/topology_widget.rs:442-463`: `Node-04` / `Node-02` side labels are placed at `pos.x ± 19.0` with no horizontal clamp against `to_screen`.
  - `topology_widget.rs:112-114`: Concentric rings `[32.0, 62.0, 90.0]` have no scale labels.
  - `topology_widget.rs:460`: `Tx:{count}` uses tiny `9.0px` font.
  - `topology_widget.rs:423-440`: Cycles decorative laptop/thermometer/plant/droplet icons rather than role-consistent glyphs.
  - `topology_widget.rs:507-524`: `"5 nodes"` chip duplicates the `Nodes` KPI card.
  - **Extra Bug Found:** `topology_widget.rs:203-287` is an unreachable verbatim duplicate of `topology_widget.rs:117-201` (dead code).
- **Fix:**
  - Delete duplicate dead block lines 203–287.
  - Remove `"5 nodes"` chip.
  - Clamp node label X coordinates cleanly inside `to_screen.shrink(8.0)`.
  - Label rings softly (`1×`, `2×`, `3×` canvas scale — never fake physical meters).
  - Raise label text to `11.0px` / `10.5px` monospace for `Tx`.
  - Render consistent painter role markers: Gateway (antenna tower circle), Relay (diamond), End Node (compact radio node).

### 9. KPI Row 2 Layout Hole
- **Confirmed:**
  - `dashboard.rs:631-669`: At typical `1280px` desktop widths (leaving `~1040px` central area after `220px` sidebar), `cols = 3` chunks `5` KPI cards into `3 + 2`, leaving an empty third slot on row 2.
- **Fix:**
  - Add a **6th KPI card** in Simulation Mode (`Packet Loss` showing total lost + collided count, or `Duty Cycle` showing peak node DC%!) and keep **6 cards** in a balanced `3 × 2` grid (`>= 780px`), `2 × 3` (`560–779px`), or `6 × 1` (`>= 1320px`) — zero layout holes at any resolution.

### 10. Visual Hierarchy, Typography, Icons & Tooltips
- **Confirmed:**
  - KPI icon boxes use arbitrary multi-hue tints (`hero_stat.rs:22-37`), and secondary text drops to `9.0–10.5px` across `hero_stat.rs`, `metrics_chart.rs`, `device_status.rs`, `topology_widget.rs`.
  - Non-interactive `status_pill` uses strong `1.0px` colored outlines resembling buttons (`pill.rs:30-40`).
  - **Already Present (does not reproduce):** The three top-right panel toggle buttons in `toolbar.rs:122-144, 247` **already have hover tooltips** (`"Toggle Left Navigation Panel"`, `"Toggle Right Inspector Panel"`, `"Toggle Bottom Panel"`). We will preserve these and switch their glyphs to crisp Phosphor icons.
  - Active experiment (`Star Network Run`) is tucked at the bottom of the left sidebar (`navigation.rs:150-260`).
- **Fix:**
  - Standardize on the calm dark **"Engineering Instrument"** palette in `theme.rs` (3 distinct surface levels `bg_base` / `bg_panel` / `bg_raised`, single accent `#38BDF8`, semantic `ok`/`warn`/`err` solely for status, 6 color-blind-safe Okabe-Ito-inspired `series` tokens, minimum `12px` body text).
  - Replace hardcoded `Color32` in `navigation.rs`, `icons.rs`, and widgets with `Theme::p()` tokens.
  - Soften `status_pill` to a subtle borderless/hairline tinted status badge (no button-like outline).
  - Show the active experiment chip in `TopToolbar` and remove redundant repetition from the sidebar bottom if desired (or keep clickable switcher compact).
  - Adopt **`egui-phosphor` `0.14.0`** (already present in local cargo cache; matches `egui 0.36.2`!) with `Variant::Regular`, named constants in `icons.rs` (`16/20/24` scale), keeping crisp painter-drawn role shapes on the topology canvas.
