# Shared UI Components Reference

This document maps each shared UI primitive in `radwio-ui` to its module and primary call sites.

| Component / Helper | Module | Purpose | Primary Call Sites |
| --- | --- | --- | --- |
| `SP_4`, `SP_8`, `SP_12`, `SP_16`, `SP_24` | `widgets/card.rs` | Shared spacing scale (4, 8, 12, 16, 24 px) | `dashboard.rs`, `hero_stat.rs`, `metrics_chart.rs`, `loss_duty_widget.rs`, `device_status.rs`, `live_stream.rs`, `recent_activity.rs`, `power_widget.rs`, `tabs.rs` |
| `dashboard_card` / `dashboard_card_simple` | `widgets/card.rs` | Uniform card container (`bg_card`, 1px border, r10, 16px pad, single baseline 14px title, optional right header slot) | `topology_widget.rs`, `metrics_chart.rs`, `loss_duty_widget.rs`, `device_status.rs`, `live_stream.rs`, `recent_activity.rs`, `power_widget.rs` |
| `card` / `section_header` | `widgets/card.rs` | Elevated card container for secondary pages and inspector cards | `simulator.rs`, `analyzer.rs`, `inspector.rs`, `hardware.rs`, `experiments.rs`, `reports.rs`, `settings.rs` |
| `primary_button` | `widgets/button.rs` | Single primary accent CTA per view | `simulator.rs`, `device_status.rs`, `topology.rs`, `analyzer.rs` |
| `secondary_button` | `widgets/button.rs` | Default raised outlined button | `simulator.rs`, `device_status.rs`, `live_stream.rs`, `topology.rs`, `analyzer.rs`, `inspector.rs` |
| `danger_button` | `widgets/button.rs` | Destructive / disconnect action style | Available globally (`widgets::danger_button`); matched by `TopToolbar::danger_cta` |
| `ghost_button` | `widgets/button.rs` | Subtle borderless action button | Available globally (`widgets::ghost_button`) |
| `icon_button` | `widgets/button.rs` | Icon-only button with mandatory hover tooltip | `topology.rs`, `hardware.rs` |
| `tabs` | `widgets/tabs.rs` | Single underline-accent tab bar for view/panel tabs | `analyzer.rs` (`Packets`, `Event Timeline`, `Comm Test & Ping`) |
| `segmented` | `widgets/tabs.rs` | Segmented filter / selector bar with clear active border & fill | `analyzer.rs` (status filters with packet counts), `simulator.rs` (speed selector) |
| `toggle_checkbox` | `widgets/tabs.rs` | Crisp checkbox with explicit visible box & checkmark in both states | `simulator.rs` (model toggles & duration limit), `bottom_panel.rs` (`Auto-scroll`) |
| `format_timestamp_ms` | `widgets/tabs.rs` | Formats epoch ms as local `HH:MM:SS.mmm` and virtual ms as `MM:SS.mmm` | `analyzer.rs` (`Time` column), `inspector.rs` (`Last Seen`) |
| `status_pill` / `provenance_badge` | `widgets/pill.rs` | Non-interactive status indicators and data-source badges | `dashboard.rs`, `topology_widget.rs`, `loss_duty_widget.rs`, `device_status.rs`, `power_widget.rs`, `topology.rs`, `simulator.rs`, `inspector.rs` |
| `SignalMeter` | `components/signal.rs` | 4-bar RSSI gauge with explicit `SNR +/-X.X dB` label | `analyzer.rs`, `bottom_panel.rs` |
