pub mod bottom_panel;
pub mod components;
pub mod icons;
pub mod inspector;
pub mod navigation;
pub mod theme;
pub mod toolbar;
pub mod views;
pub mod widgets;

pub mod prelude {
    pub use crate::bottom_panel::{
        BottomPanel, BottomPanelActions, BottomPanelState, BottomTab, DiagnosticEntry,
        DiagnosticSeverity, DirectionFilter,
    };
    pub use crate::components::{Badge, BadgeKind, Card, HexViewer, MetricTile, SignalMeter};
    pub use crate::icons::Icons;
    pub use crate::inspector::{InspectorActions, RightInspector};
    pub use crate::navigation::{NavigationSection, NavigationSidebar};
    pub use crate::theme::{Theme, ThemeMode};
    pub use crate::toolbar::{PlaybackState, TopToolbar};
    pub use crate::views::{
        analyzer::{AnalyzerFilters, AnalyzerView, CommTestState, TxHistoryEntry, WioRadioRole},
        dashboard::DashboardView,
        experiments::ExperimentsView,
        hardware::HardwareView,
        power::PowerView,
        reports::ReportsView,
        settings::SettingsView,
        simulator::SimulatorView,
        topology::{TopologyView, TopologyViewActions},
        topology_canvas::{CanvasInteractionState, TopologyUiState, ViewportTransform},
    };
    pub use crate::widgets::{
        card, icon_button, kv_row, primary_button, provenance_badge, secondary_button,
        section_header, stat_tile, status_pill, Provenance, Status,
    };
}

#[cfg(test)]
mod tests {
    use super::prelude::*;
    use radwio_analytics::PacketStats;
    use radwio_domain::prelude::*;
    use radwio_hardware::WioE5DeviceInfo;
    use std::collections::HashMap;

    #[test]
    fn test_ui_views_render_cleanly_at_1280x720() {
        test_ui_render_at_resolution(1280.0, 720.0)
    }

    #[test]
    fn test_ui_views_render_cleanly_at_1920x1080() {
        test_ui_render_at_resolution(1920.0, 1080.0)
    }

    fn test_ui_render_at_resolution(screen_width: f32, screen_height: f32) {
        let ctx = egui::Context::default();
        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(screen_width, screen_height),
            )),
            ..Default::default()
        };

        // For the dashboard test, we need a realistic window size for the dashboard to render without panics
        // 1280x720 is fine, but the central area (after sidebar) is ~1090px.
        // We ensure a minimum width to avoid negative sizes in the layout code.

        let mut playback = PlaybackState::Paused;
        let mut is_sim_mode = false;
        let mut topology = NetworkTopology::create_default_star();
        let stats = PacketStats::default();
        let active_tx: HashMap<PacketId, Packet> = HashMap::new();
        let mut serial_port = String::new();
        let device_info = WioE5DeviceInfo::default();
        let mut metrics_range = 0usize;
        let mut nav = NavigationSection::Dashboard;
        let mut filters = AnalyzerFilters::default();
        let mut selected_pkt = None;
        let mut comm_test = CommTestState::default();

        let mut output = ctx.run_ui(raw_input, |ui| {
            // Apply a minimum width for the dashboard to avoid negative column widths in test
            ui.set_min_width(800.0);

            let p = Theme::p();
            Theme::apply_to_ctx(ui.ctx());
            let top_frame = egui::Frame::new()
                .fill(p.bg_panel)
                .inner_margin(egui::Margin::symmetric(12, 10));
            egui::Panel::top("test_top")
                .frame(top_frame)
                .min_size(52.0)
                .show(ui, |ui| {
                    let mut show_left = true;
                    let mut show_right = true;
                    let mut show_bottom = true;
                    let mut on_primary = false;
                    let mut on_stop = false;
                    let mut on_reset = false;
                    TopToolbar::show(
                        ui,
                        &mut playback,
                        "LOCAL 01:37:01",
                        false,
                        &mut is_sim_mode,
                        "Star Network Run",
                        false,
                        false,
                        &mut on_primary,
                        &mut on_stop,
                        &mut on_reset,
                        &mut show_left,
                        &mut show_right,
                        &mut show_bottom,
                    );
                });

            egui::CentralPanel::default().show(ui, |ui| {
                let (
                    mut f0,
                    mut f1,
                    mut f2,
                    mut f3,
                    mut f4,
                    mut f5,
                    mut f6,
                    mut f7,
                    mut f8,
                    mut f9,
                ) = (
                    false, false, false, false, false, false, false, false, false, false,
                );
                DashboardView::show(
                    ui,
                    &mut topology,
                    &stats,
                    &[],
                    &[],
                    &active_tx,
                    0,
                    false,
                    false,
                    false,
                    is_sim_mode,
                    RegionalBand::EU868,
                    false,
                    radwio_hardware::DeviceProfile::default(),
                    &mut serial_port,
                    &[],
                    &device_info,
                    &device_info,
                    &[],
                    &[],
                    None,
                    None,
                    &mut metrics_range,
                    &mut nav,
                    &mut f0,
                    &mut f1,
                    &mut f2,
                    &mut f3,
                    &mut f4,
                    &mut f5,
                    &mut f6,
                    &mut f7,
                    &mut f8,
                    &mut f9,
                );
                AnalyzerView::show(
                    ui,
                    &[],
                    &[],
                    &topology,
                    0,
                    DataSource::Hardware,
                    &mut filters,
                    &mut selected_pkt,
                    &mut comm_test,
                );
            });
        });

        fn collect_rects(shape: &egui::epaint::Shape, out: &mut Vec<egui::Rect>) {
            match shape {
                egui::epaint::Shape::Rect(r) => out.push(r.rect),
                egui::epaint::Shape::Vec(items) => {
                    for item in items {
                        collect_rects(item, out);
                    }
                }
                _ => {}
            }
        }

        let mut top_chips = Vec::new();
        for cs in &output.shapes {
            let mut rects = Vec::new();
            collect_rects(&cs.shape, &mut rects);
            for r in rects {
                // Right-aligned: pill's center x position must be past 80% screen width,
                // so both clock & status pills count as "on the right edge" even if one
                // is visually left of the other in the RTL layout.
                let pill_center_x = r.left() + r.width() / 2.0;
                if r.top() >= 0.0
                    && r.bottom() <= 55.0
                    && r.height() >= 18.0
                    && r.height() <= 38.0
                    && pill_center_x > screen_width * 0.8
                {
                    top_chips.push(r);
                }
            }
        }

        // Right-aligned Clock pill + Status pill must both sit on the right without expanding across bar
        assert!(
            top_chips.len() >= 2,
            "Expected both clock & status pills on the right edge of TopToolbar, found {:?}",
            top_chips
        );
        for chip in &top_chips {
            assert!(
                chip.width() < 220.0,
                "TopToolbar right-edge pill expanded unexpectedly: {:?}",
                chip
            );
        }
        output.textures_delta.clear();
    }

    static THEME_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn test_all_views_and_dual_wio_nodes_render_at_1280x720_and_1920x1080() {
        use radwio_hardware::{DeviceProfile, HardwareSessionLog, SerialPortInfo};
        use radwio_simulation::SimulationConfig;

        let _guard = THEME_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prev_mode = Theme::mode();
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            Theme::set_mode(mode);
            for (w, h) in [(1280.0_f32, 720.0_f32), (1920.0_f32, 1080.0_f32)] {
                let ctx = egui::Context::default();
                let raw_input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(w, h),
                    )),
                    ..Default::default()
                };

                let mut playback = PlaybackState::Paused;
                let mut topology = NetworkTopology::create_default_star();
                let stats = PacketStats::default();
                let active_tx: HashMap<PacketId, Packet> = HashMap::new();
                let mut seed = 42_u64;
                let mut speed = 1.0_f64;
                let mut sim_cfg = SimulationConfig::default();
                let mut batch_cnt = 100_usize;
                let mut sel_inj = Some(NodeId(2));
                let mut payload = "PING".to_string();
                let mut port1 = "/dev/ttyUSB0".to_string();
                let mut port2 = "/dev/ttyUSB1".to_string();
                let mut baud = 9600_u32;
                let ports = vec![
                    SerialPortInfo {
                        path: "/dev/ttyUSB0".to_string(),
                        name: "ttyUSB0".to_string(),
                        description: "Wio-E5 #1".to_string(),
                    },
                    SerialPortInfo {
                        path: "/dev/ttyUSB1".to_string(),
                        name: "ttyUSB1".to_string(),
                        description: "Wio-E5 #2".to_string(),
                    },
                ];
                let info = WioE5DeviceInfo::default();
                let mut profile = DeviceProfile::default();
                let mut cmd_in = String::new();
                let mut pending = None;
                let mut band = "EU868 (863–870 MHz)".to_string();
                let mut ant_ok = false;
                let mut active_target = 0_usize;
                let mut csv_path = String::new();
                let mut dev_name = String::new();
                let mut supply_v = 3.3_f64;
                let mut notes = String::new();
                let mut ds = None;
                let mut ds_err = None;
                let mut win_sel = None;
                let mut batt = 1200.0_f64;
                let db_path = "radwio.db".to_string();
                let mut theme_mode = mode;

                let mut output = ctx.run_ui(raw_input, |ui| {
                    Theme::apply_to_ctx(ui.ctx());
                    egui::CentralPanel::default().show(ui, |ui| {
                        let (mut b0, mut b1, mut b2, mut b3, mut b4) =
                            (false, false, false, false, false);
                        let mut sw_preset = None;
                        let mut inj_out = None;
                        SimulatorView::show(
                            ui,
                            &mut seed,
                            &mut speed,
                            &mut sim_cfg,
                            &mut playback,
                            0,
                            0,
                            &mut b0,
                            &mut b1,
                            &mut b2,
                            &mut b3,
                            &mut b4,
                            &mut batch_cnt,
                            &mut topology,
                            &mut sw_preset,
                            &mut sel_inj,
                            &mut payload,
                            &mut inj_out,
                        );

                        let (mut c0, mut c1, mut c2, mut c3) = (false, false, false, false);
                        let mut send1 = None;
                        let mut send2 = None;
                        let session = HardwareSessionLog::default();
                        let secondary_session = HardwareSessionLog::default();
                        HardwareView::show(
                            ui,
                            false,
                            &mut port1,
                            &mut baud,
                            &ports,
                            &info,
                            &mut profile,
                            &[],
                            &session,
                            &mut cmd_in,
                            &mut pending,
                            &mut band,
                            &mut ant_ok,
                            None,
                            &mut c0,
                            &mut c1,
                            &mut send1,
                            &mut c2,
                            false,
                            &mut port2,
                            &info,
                            &[],
                            &secondary_session,
                            None,
                            &mut active_target,
                            &mut c3,
                            &mut send2,
                        );

                        let (mut r0, mut r1, mut r2) = (false, false, false);
                        ReportsView::show(
                            ui,
                            true,
                            sim_cfg.regional_band,
                            sim_cfg.enforce_duty_cycle,
                            &stats,
                            &[],
                            &[],
                            &[],
                            None,
                            None,
                            &mut r0,
                            &mut r1,
                            &mut r2,
                        );

                        let mut p_save = false;
                        let mut p_load = None;
                        let mut p_del = None;
                        PowerView::show(
                            ui,
                            &mut csv_path,
                            &mut dev_name,
                            &mut supply_v,
                            &mut notes,
                            &mut ds,
                            &mut ds_err,
                            &mut win_sel,
                            &mut batt,
                            &[],
                            &mut p_save,
                            &mut p_load,
                            &mut p_del,
                        );

                        let mut sel_node = None;
                        let mut sel_pkt = None;
                        let mut topo_state = TopologyUiState::default();
                        let link_snap = radwio_analytics::LinkAnalyticsSnapshot::default();
                        TopologyView::show(
                            ui,
                            &mut topology,
                            &mut topo_state,
                            &mut sel_node,
                            &mut sel_pkt,
                            true,
                            &active_tx,
                            &[],
                            0,
                            &link_snap,
                            &[],
                            &ports,
                            &[],
                            false,
                            false,
                            &info,
                            &info,
                        );

                        let mut on_theme_changed = false;
                        let mut on_check_updates = false;
                        SettingsView::show(
                            ui,
                            &db_path,
                            &mut theme_mode,
                            &mut on_theme_changed,
                            &crate::views::settings::UpdateInfo {
                                current_version: format!("v{}", env!("CARGO_PKG_VERSION")),
                                latest_version: String::new(),
                                release_url: String::new(),
                                is_checking: false,
                                checked_once: true,
                                error: None,
                            },
                            &mut on_check_updates,
                        );
                    });
                });
                output.textures_delta.clear();
                assert_eq!(Theme::mode(), mode);
            }
        }
        Theme::set_mode(prev_mode);
    }

    #[test]
    fn test_theme_mode_switching_and_palette_contrast() {
        let _guard = THEME_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prev = Theme::mode();
        Theme::set_mode(ThemeMode::Dark);
        let dark = Theme::p();
        Theme::set_mode(ThemeMode::Light);
        let light = Theme::p();

        assert_eq!(ThemeMode::from_str_lossy("light"), ThemeMode::Light);
        assert_eq!(ThemeMode::from_str_lossy("DARK"), ThemeMode::Dark);
        assert_ne!(dark.bg_base, light.bg_base);
        assert_ne!(dark.bg_card, light.bg_card);
        assert_ne!(dark.text_primary, light.text_primary);
        // Light mode surfaces are bright while text is dark
        assert!(light.bg_base.r() > 200 && light.bg_card.r() > 240);
        assert!(light.text_primary.r() < 40);
        // Light mode features colorful sky-tinted surfaces without mutating Dark Mode
        assert_ne!(light.bg_base.b(), light.bg_base.r());
        assert_eq!(dark.bg_base, egui::Color32::from_rgb(11, 14, 20));
        assert_eq!(dark.series.len(), 6);
        // Verify 3 distinct dark surface levels
        assert_ne!(dark.bg_base, dark.bg_panel);
        assert_ne!(dark.bg_panel, dark.bg_card);
        assert_ne!(dark.bg_card, dark.bg_raised);

        // WCAG contrast checks for dark theme text
        fn rel_lum(c: egui::Color32) -> f32 {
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
        fn contrast(a: egui::Color32, b: egui::Color32) -> f32 {
            let (la, lb) = (rel_lum(a), rel_lum(b));
            let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
            (hi + 0.05) / (lo + 0.05)
        }
        assert!(
            contrast(dark.text_primary, dark.bg_card) >= 4.5,
            "dark text_primary contrast too low"
        );
        assert!(
            contrast(dark.text_secondary, dark.bg_raised) >= 4.5,
            "dark text_secondary contrast too low"
        );
        assert!(
            contrast(dark.text_muted, dark.bg_raised) >= 4.5,
            "dark text_muted contrast too low: {}",
            contrast(dark.text_muted, dark.bg_raised)
        );

        // Lexend-Regular must be bundled and set as the primary Proportional font, with phosphor fallback
        let fonts = Theme::build_font_definitions();
        assert!(fonts.font_data.contains_key("Lexend-Regular"));
        assert!(fonts.font_data.contains_key("phosphor"));
        assert_eq!(
            fonts
                .families
                .get(&egui::FontFamily::Proportional)
                .and_then(|f| f.first())
                .map(String::as_str),
            Some("Lexend-Regular")
        );
        Theme::set_mode(prev);
    }

    #[test]
    fn test_left_sidebar_header_nav_and_footer_render_unclipped() {
        fn collect_texts(shape: &egui::epaint::Shape, out: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::epaint::Shape::Text(t) => {
                    let rect = egui::Rect::from_min_size(t.pos, t.galley.size());
                    out.push((t.galley.text().to_string(), rect));
                }
                egui::epaint::Shape::Vec(items) => {
                    for item in items {
                        collect_texts(item, out);
                    }
                }
                _ => {}
            }
        }

        let _guard = THEME_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prev_mode = Theme::mode();
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            Theme::set_mode(mode);
            for (w, h) in [(1280.0_f32, 720.0_f32), (1920.0_f32, 1080.0_f32)] {
                let ctx = egui::Context::default();
                let mut playback = PlaybackState::Paused;
                let mut is_sim = true;
                let mut show_left = true;
                let mut show_right = true;
                let mut show_bottom = true;
                let mut nav = NavigationSection::Dashboard;
                let mut bottom_tab = BottomTab::PacketLog;
                let mut selected_pkt = None;

                let mut bot_rect = egui::Rect::NOTHING;
                let mut left_rect = egui::Rect::NOTHING;
                // Run two frames so cached sidebar footer height settles cleanly.
                let mut last_output = None;
                for _ in 0..2 {
                    let raw_input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::Vec2::new(w, h),
                        )),
                        ..Default::default()
                    };
                    let output = ctx.run_ui(raw_input, |ui| {
                        Theme::apply_to_ctx(ui.ctx());
                        egui::Panel::top("top_app_bar")
                            .min_size(52.0)
                            .show(ui, |ui| {
                                let mut on_primary = false;
                                let mut on_stop = false;
                                let mut on_reset = false;
                                TopToolbar::show(
                                    ui,
                                    &mut playback,
                                    "VIRT 00:00:00.0",
                                    false,
                                    &mut is_sim,
                                    "Star Network Run",
                                    false,
                                    false,
                                    &mut on_primary,
                                    &mut on_stop,
                                    &mut on_reset,
                                    &mut show_left,
                                    &mut show_right,
                                    &mut show_bottom,
                                );
                            });
                        let bot_resp = egui::Panel::bottom("bottom_status_bar")
                            .min_size(28.0)
                            .show(ui, |ui| {
                                ui.label("status");
                            });
                        bot_rect = bot_resp.response.rect;
                        let left_resp = egui::Panel::left("left_nav_panel")
                            .exact_size(220.0)
                            .resizable(false)
                            .show(ui, |ui| {
                                NavigationSidebar::show(
                                    ui,
                                    &mut nav,
                                    "Star Network Run",
                                    true,
                                    false,
                                    "",
                                );
                            });
                        left_rect = left_resp.response.rect;
                        let topo_bot = NetworkTopology::create_default_star();
                        let mut bp_state = BottomPanelState::default();
                        let link_snap = radwio_analytics::LinkAnalyticsSnapshot::default();
                        egui::Panel::bottom("bottom_panel")
                            .default_size(190.0)
                            .show(ui, |ui| {
                                BottomPanel::show(
                                    ui,
                                    &mut bottom_tab,
                                    &mut bp_state,
                                    &topo_bot,
                                    &[],
                                    &[],
                                    &[],
                                    &link_snap,
                                    true,
                                    &mut selected_pkt,
                                );
                            });
                        egui::CentralPanel::default().show(ui, |ui| {
                            ui.label("central");
                        });
                    });
                    if let Some(mut prev) = last_output.replace(output) {
                        prev.textures_delta.clear();
                    }
                }

                let mut output = last_output.expect("frame output");
                output.textures_delta.clear();
                let mut sidebar_texts = Vec::new();
                for cs in &output.shapes {
                    let mut items = Vec::new();
                    collect_texts(&cs.shape, &mut items);
                    for (txt, rect) in items {
                        if rect.left() < 220.0 && rect.top() >= 48.0 {
                            sidebar_texts.push((txt, rect));
                        }
                    }
                }

                // Sidebar starts cleanly at top with CORE section (no duplicated app header or telemetry)
                assert!(
                    sidebar_texts
                        .iter()
                        .all(|(t, _)| t != "radwio" && t != "Packets"),
                    "sidebar must not duplicate TopToolbar branding or bottom status telemetry"
                );
                let core_hdr = sidebar_texts
                    .iter()
                    .find(|(t, _)| t == "CORE")
                    .expect("sidebar CORE header must be rendered");
                assert!(
                    core_hdr.1.top() < 90.0,
                    "sidebar CORE header drifted down to y={}",
                    core_hdr.1.top()
                );

                // Every nav section header, top item, Settings, and Active Experiment must appear within sidebar bounds
                for required in [
                    "CORE",
                    "Dashboard",
                    "Topology",
                    "SIMULATION & RF",
                    "Simulator",
                    "Settings",
                    "ACTIVE EXPERIMENT",
                    "Switch Experiment",
                    "Open Experiments view",
                ] {
                    let found = sidebar_texts.iter().find(|(t, _)| t == required);
                    assert!(
                        found.is_some(),
                        "missing sidebar item '{}' at {}x{} ({:?}); rendered={:?}",
                        required,
                        w,
                        h,
                        mode,
                        sidebar_texts
                            .iter()
                            .map(|(t, _)| t.as_str())
                            .collect::<Vec<_>>()
                    );
                    let (_, r) = found.unwrap();
                    assert!(
                        r.right() <= 220.0,
                        "sidebar item '{}' clipped past right edge: {:?}",
                        required,
                        r
                    );
                    assert!(
                        r.bottom() <= left_rect.bottom(),
                        "sidebar item '{}' clipped past left_rect.bottom ({:?}, bot_rect={:?}): {:?}; texts={:?}",
                        required,
                        left_rect,
                        bot_rect,
                        r,
                        sidebar_texts
                    );
                }
            }
        }
        Theme::set_mode(prev_mode);
    }

    #[test]
    fn test_right_inspector_renders_breathable_and_unclipped() {
        fn collect_texts(shape: &egui::epaint::Shape, out: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::epaint::Shape::Text(t) => {
                    let text = t.galley.job.text.clone();
                    let rect = egui::Rect::from_min_size(t.pos, t.galley.size());
                    out.push((text, rect));
                }
                egui::epaint::Shape::Vec(items) => {
                    for item in items {
                        collect_texts(item, out);
                    }
                }
                _ => {}
            }
        }

        let _guard = THEME_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prev_mode = Theme::mode();

        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            Theme::set_mode(mode);
            for (w, h) in [(1280.0_f32, 720.0_f32), (1920.0_f32, 1080.0_f32)] {
                // 1. Node Inspector (EndNode with Traffic Profile & Radio Parameters)
                let ctx = egui::Context::default();
                let mut topo_ins = NetworkTopology::create_default_star();
                if let Some(n5) = topo_ins.get_node_mut(NodeId(2)) {
                    n5.name = "Node-05".to_string();
                    n5.packet_loss_rate = 0.11;
                }
                let link_snap = radwio_analytics::LinkAnalyticsSnapshot::default();
                let hw_info = WioE5DeviceInfo::default();
                let mut right_rect = egui::Rect::NOTHING;
                let mut last_output: Option<egui::FullOutput> = None;

                for _ in 0..2 {
                    let raw_input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::Vec2::new(w, h),
                        )),
                        ..Default::default()
                    };
                    let output = ctx.run_ui(raw_input, |ui| {
                        Theme::apply_to_ctx(ui.ctx());
                        let p = Theme::p();
                        let inspector_frame = egui::Frame::new()
                            .fill(p.bg_panel)
                            .inner_margin(egui::Margin::symmetric(14, 10));
                        let resp = egui::Panel::right("right_inspector_panel")
                            .frame(inspector_frame)
                            .default_size(328.0)
                            .min_size(296.0)
                            .max_size(440.0)
                            .resizable(true)
                            .show(ui, |ui| {
                                RightInspector::show(
                                    ui,
                                    &mut topo_ins,
                                    Some(NodeId(2)),
                                    None,
                                    None,
                                    &link_snap,
                                    true,
                                    &hw_info,
                                    &hw_info,
                                );
                            });
                        right_rect = resp.response.rect;
                        egui::CentralPanel::default().show(ui, |ui| {
                            ui.label("central");
                        });
                    });
                    if let Some(mut prev) = last_output.replace(output) {
                        prev.textures_delta.clear();
                    }
                }

                let mut output = last_output.expect("node inspector output");
                output.textures_delta.clear();
                assert!(
                    right_rect.width() >= 296.0,
                    "right inspector width too narrow: {:?}",
                    right_rect
                );

                let mut texts = Vec::new();
                for cs in &output.shapes {
                    let mut items = Vec::new();
                    collect_texts(&cs.shape, &mut items);
                    for (txt, rect) in items {
                        if rect.left() >= right_rect.left() - 2.0 {
                            texts.push((txt, rect));
                        }
                    }
                }

                for required in [
                    "INSPECTOR",
                    "Node-05",
                    "Signal & Status",
                    "Traffic Profile (Simulated)",
                    "Sim Packet Loss",
                    "11%",
                ] {
                    let found = texts.iter().find(|(t, _)| t == required);
                    assert!(
                        found.is_some(),
                        "missing inspector item '{}' at {}x{} ({:?}); rendered={:?}",
                        required,
                        w,
                        h,
                        mode,
                        texts.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>()
                    );
                    let (_, r) = found.unwrap();
                    assert!(
                        r.left() >= right_rect.left() + 12.0,
                        "inspector item '{}' too close to left divider: {:?} vs {:?}",
                        required,
                        r,
                        right_rect
                    );
                    assert!(
                        r.right() <= right_rect.right() - 12.0,
                        "inspector item '{}' too close to right edge: {:?} vs {:?}",
                        required,
                        r,
                        right_rect
                    );
                }

                // 2. Packet Inspector (with WireFrame payload)
                let ctx_pkt = egui::Context::default();
                let mut pkt = Packet::new(
                    NodeId(5),
                    NodeId(1),
                    42,
                    "hello-radwio-wireframe-payload",
                    &RadioConfiguration::default(),
                    1000,
                    DataSource::Simulation,
                );
                pkt.rssi_dbm = Some(-74.0);
                pkt.snr_db = Some(8.5);
                let mut pkt_right_rect = egui::Rect::NOTHING;
                let mut last_pkt_output: Option<egui::FullOutput> = None;

                for _ in 0..2 {
                    let raw_input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::Vec2::new(w, h),
                        )),
                        ..Default::default()
                    };
                    let output = ctx_pkt.run_ui(raw_input, |ui| {
                        Theme::apply_to_ctx(ui.ctx());
                        let p = Theme::p();
                        let inspector_frame = egui::Frame::new()
                            .fill(p.bg_panel)
                            .inner_margin(egui::Margin::symmetric(14, 10));
                        let resp = egui::Panel::right("right_inspector_panel")
                            .frame(inspector_frame)
                            .default_size(328.0)
                            .min_size(296.0)
                            .max_size(440.0)
                            .resizable(true)
                            .show(ui, |ui| {
                                RightInspector::show(
                                    ui,
                                    &mut topo_ins,
                                    None,
                                    None,
                                    Some(&pkt),
                                    &link_snap,
                                    true,
                                    &hw_info,
                                    &hw_info,
                                );
                            });
                        pkt_right_rect = resp.response.rect;
                        egui::CentralPanel::default().show(ui, |ui| {
                            ui.label("central");
                        });
                    });
                    if let Some(mut prev) = last_pkt_output.replace(output) {
                        prev.textures_delta.clear();
                    }
                }

                let mut pkt_output = last_pkt_output.expect("packet inspector output");
                pkt_output.textures_delta.clear();
                let mut pkt_texts = Vec::new();
                for cs in &pkt_output.shapes {
                    let mut items = Vec::new();
                    collect_texts(&cs.shape, &mut items);
                    for (txt, rect) in items {
                        if rect.left() >= pkt_right_rect.left() - 2.0 {
                            pkt_texts.push((txt, rect));
                        }
                    }
                }

                for required in ["INSPECTOR", "Packet Details", "Payload"] {
                    let found = pkt_texts.iter().find(|(t, _)| t == required);
                    assert!(
                        found.is_some(),
                        "missing packet inspector item '{}' at {}x{} ({:?})",
                        required,
                        w,
                        h,
                        mode
                    );
                    let (_, r) = found.unwrap();
                    assert!(
                        r.left() >= pkt_right_rect.left() + 12.0,
                        "packet inspector item '{}' clipped near left divider: {:?}",
                        required,
                        r
                    );
                }
            }
        }
        Theme::set_mode(prev_mode);
    }

    #[test]
    fn test_hardware_vs_sim_inspector_link_relay_and_bottom_tabs() {
        fn collect_texts(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
            match shape {
                egui::epaint::Shape::Text(t) => out.push(t.galley.job.text.clone()),
                egui::epaint::Shape::Vec(items) => {
                    for item in items {
                        collect_texts(item, out);
                    }
                }
                _ => {}
            }
        }

        let _guard = THEME_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prev_mode = Theme::mode();

        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            Theme::set_mode(mode);
            let mut topo = NetworkTopology::create_default_mesh();
            let hw_info = WioE5DeviceInfo::default();
            let link_snap = radwio_analytics::LinkAnalyticsSnapshot::default();

            // 1. Hardware Mode EndNode inspector must HIDE simulation traffic profile controls
            let ctx = egui::Context::default();
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(1280.0, 720.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    Theme::apply_to_ctx(ui.ctx());
                    egui::Panel::right("hw_insp")
                        .default_size(328.0)
                        .show(ui, |ui| {
                            RightInspector::show(
                                ui,
                                &mut topo,
                                Some(NodeId(4)),
                                None,
                                None,
                                &link_snap,
                                false,
                                &hw_info,
                                &hw_info,
                            );
                        });
                    egui::CentralPanel::default().show(ui, |ui| {
                        let mut topo_state = TopologyUiState::default();
                        let mut sel_node = Some(NodeId(4));
                        let mut sel_pkt = None;
                        TopologyView::show(
                            ui,
                            &mut topo,
                            &mut topo_state,
                            &mut sel_node,
                            &mut sel_pkt,
                            false,
                            &HashMap::new(),
                            &[],
                            0,
                            &link_snap,
                            &[],
                            &[],
                            &[],
                            false,
                            false,
                            &hw_info,
                            &hw_info,
                        );
                    });
                },
            );
            output.textures_delta.clear();
            let mut texts = Vec::new();
            for cs in &output.shapes {
                collect_texts(&cs.shape, &mut texts);
            }
            assert!(
                !texts.iter().any(|t| t == "Traffic Profile (Simulated)"),
                "Hardware Mode inspector must never expose simulated traffic profile controls"
            );
            assert!(
                texts.iter().any(|t| t == "Not measured"),
                "Unmeasured RSSI/SNR/PDR must render 'Not measured' instead of zeros"
            );
            assert!(
                texts.iter().any(|t| t == "Hardware · Physical"),
                "Hardware mode topology badge missing"
            );

            // 2. Link & Relay Inspector + BottomPanel 4 tabs
            let ctx2 = egui::Context::default();
            let link_id = topo.links[0].id();
            let mut out2 = ctx2.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(1280.0, 720.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    Theme::apply_to_ctx(ui.ctx());
                    egui::Panel::right("link_insp")
                        .default_size(328.0)
                        .show(ui, |ui| {
                            RightInspector::show(
                                ui,
                                &mut topo,
                                None,
                                Some(link_id),
                                None,
                                &link_snap,
                                true,
                                &hw_info,
                                &hw_info,
                            );
                        });
                    egui::Panel::bottom("bp_all_tabs")
                        .default_size(200.0)
                        .show(ui, |ui| {
                            let mut bp_state = BottomPanelState::default();
                            let mut sel_pkt = None;
                            let diags = vec![DiagnosticEntry {
                                category: "Serial".to_string(),
                                severity: DiagnosticSeverity::Warn,
                                message: "No USB port selected".to_string(),
                                source: "Hardware".to_string(),
                            }];
                            for tab in [
                                BottomTab::PacketLog,
                                BottomTab::EventLog,
                                BottomTab::Diagnostics,
                                BottomTab::LinkMetrics,
                            ] {
                                let mut t = tab;
                                BottomPanel::show(
                                    ui,
                                    &mut t,
                                    &mut bp_state,
                                    &topo,
                                    &[],
                                    &[],
                                    &diags,
                                    &link_snap,
                                    false,
                                    &mut sel_pkt,
                                );
                            }
                        });
                    egui::CentralPanel::default().show(ui, |ui| {
                        ui.label("ok");
                    });
                },
            );
            out2.textures_delta.clear();
        }
        Theme::set_mode(prev_mode);
    }

    #[test]
    fn test_topology_physical_strip_and_measure_badge_no_vertical_wrap() {
        fn collect_texts(shape: &egui::epaint::Shape, out: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::epaint::Shape::Text(t) => {
                    let rect = egui::Rect::from_min_size(t.pos, t.galley.size());
                    out.push((t.galley.job.text.clone(), rect));
                }
                egui::epaint::Shape::Vec(items) => {
                    for item in items {
                        collect_texts(item, out);
                    }
                }
                _ => {}
            }
        }

        let _guard = THEME_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prev_mode = Theme::mode();

        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            Theme::set_mode(mode);
            let mut topo = NetworkTopology::new(NodeId(1));
            topo.nodes.insert(
                NodeId(1),
                Node::new_gateway(1, "Wio-Node-1", (240.0, 250.0)),
            );
            let mut n2 = Node::new_end_node(2, "Wio-Node-2", (460.0, 250.0));
            n2.physical_deployment = Some(PhysicalDeployment {
                coordinates_m: Some((0.0, 0.0)),
                height_m: Some(1.5),
                ..Default::default()
            });
            topo.nodes.insert(NodeId(2), n2);
            topo.visual_config.show_deployment_view = true;
            topo.visual_config.show_grid = true;
            topo.rebuild_links();

            let mut topo_state = TopologyUiState {
                measure_tool_active: true,
                interaction: CanvasInteractionState::MeasuringDistance {
                    start_world: Some(egui::Pos2::new(240.0, 250.0)),
                    end_world: Some(egui::Pos2::new(460.0, 250.0)),
                },
                ..Default::default()
            };
            let mut sel_node = Some(NodeId(2));
            let mut sel_pkt = None;
            let hw_info = WioE5DeviceInfo::default();
            let link_snap = radwio_analytics::LinkAnalyticsSnapshot::default();

            let ctx = egui::Context::default();
            let mut last_out: Option<egui::FullOutput> = None;
            for _ in 0..2 {
                let output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::Vec2::new(1280.0, 720.0),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        Theme::apply_to_ctx(ui.ctx());
                        egui::CentralPanel::default().show(ui, |ui| {
                            TopologyView::show(
                                ui,
                                &mut topo,
                                &mut topo_state,
                                &mut sel_node,
                                &mut sel_pkt,
                                false,
                                &HashMap::new(),
                                &[],
                                0,
                                &link_snap,
                                &[],
                                &[],
                                &[],
                                true,
                                true,
                                &hw_info,
                                &hw_info,
                            );
                        });
                    },
                );
                if let Some(mut prev) = last_out.replace(output) {
                    prev.textures_delta.clear();
                }
            }
            let mut output = last_out.expect("output");
            output.textures_delta.clear();

            let mut texts = Vec::new();
            for cs in &output.shapes {
                collect_texts(&cs.shape, &mut texts);
            }

            let dist_pill = texts
                .iter()
                .find(|(t, _)| t == "Dist to GW: Not measured")
                .expect("distance pill must be rendered");
            assert!(
                dist_pill.1.height() <= 22.0,
                "Dist to GW pill wrapped vertically ({:?}) in {:?}",
                dist_pill.1,
                mode
            );
            assert!(
                dist_pill.1.width() >= 95.0,
                "Dist to GW pill squeezed too narrow ({:?}) in {:?}",
                dist_pill.1,
                mode
            );

            let meas = texts
                .iter()
                .find(|(t, _)| t == "220.0 canvas u (visual)")
                .expect("measure badge must be rendered");
            assert!(
                meas.1.height() <= 22.0,
                "measure badge wrapped: {:?}",
                meas.1
            );

            let w1 = texts
                .iter()
                .find(|(t, _)| t == "Wio-Node-1")
                .expect("Wio-Node-1 label");
            let w2 = texts
                .iter()
                .find(|(t, _)| t == "Wio-Node-2")
                .expect("Wio-Node-2 label");
            assert!(
                !w1.1.intersects(w2.1),
                "node labels overlapped: {:?} vs {:?}",
                w1.1,
                w2.1
            );

            // 2. Full 3-panel Simulation Topology at 1280x720 with Node selected (catches toolbar button wrapping!)
            let mut sim_topo = NetworkTopology::create_default_star();
            let mut sim_state = TopologyUiState::default();
            let mut sim_sel = Some(NodeId(5));
            let mut sim_pkt = None;
            let mut bp_state = BottomPanelState::default();
            let mut bp_tab = BottomTab::PacketLog;
            let ctx_sim = egui::Context::default();
            let mut sim_out = None;
            for _ in 0..2 {
                let output = ctx_sim.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::Vec2::new(1280.0, 720.0),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        Theme::apply_to_ctx(ui.ctx());
                        egui::Panel::left("sim_left_nav")
                            .exact_size(220.0)
                            .show(ui, |ui| ui.label("nav"));
                        egui::Panel::right("sim_right_insp")
                            .default_size(328.0)
                            .show(ui, |ui| {
                                RightInspector::show(
                                    ui,
                                    &mut sim_topo,
                                    sim_sel,
                                    None,
                                    None,
                                    &link_snap,
                                    true,
                                    &hw_info,
                                    &hw_info,
                                );
                            });
                        egui::Panel::bottom("sim_bottom_panel")
                            .default_size(190.0)
                            .show(ui, |ui| {
                                BottomPanel::show(
                                    ui,
                                    &mut bp_tab,
                                    &mut bp_state,
                                    &sim_topo,
                                    &[],
                                    &[],
                                    &[],
                                    &link_snap,
                                    true,
                                    &mut sim_pkt,
                                );
                            });
                        egui::CentralPanel::default().show(ui, |ui| {
                            TopologyView::show(
                                ui,
                                &mut sim_topo,
                                &mut sim_state,
                                &mut sim_sel,
                                &mut sim_pkt,
                                true,
                                &HashMap::new(),
                                &[],
                                0,
                                &link_snap,
                                &[],
                                &[],
                                &[],
                                false,
                                false,
                                &hw_info,
                                &hw_info,
                            );
                        });
                    },
                );
                if let Some(mut prev) = sim_out.replace(output) {
                    prev.textures_delta.clear();
                }
            }
            let mut sim_output = sim_out.expect("sim output");
            sim_output.textures_delta.clear();
            let mut sim_texts = Vec::new();
            for cs in &sim_output.shapes {
                collect_texts(&cs.shape, &mut sim_texts);
            }
            for btn_lbl in [
                "Layouts ▾",
                "Auto Layout ▾",
                "Grid",
                "Snap",
                "Rings",
                "Quality",
                "Pulses",
                "Measure",
                "Physical",
                "+ Node",
                "+ Relay",
                "Remove",
                "Link ▾",
            ] {
                let (_, r) = sim_texts
                    .iter()
                    .find(|(t, _)| t == btn_lbl)
                    .unwrap_or_else(|| panic!("missing toolbar button '{btn_lbl}'"));
                assert!(
                    r.height() <= 22.0,
                    "toolbar button '{}' wrapped vertically ({:?}) in {:?}",
                    btn_lbl,
                    r,
                    mode
                );
            }
        }
        Theme::set_mode(prev_mode);
    }

    #[test]
    fn test_dashboard_sim_vs_hardware_mode_layout() {
        fn collect_texts(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
            match shape {
                egui::epaint::Shape::Text(t) => out.push(t.galley.job.text.clone()),
                egui::epaint::Shape::Vec(items) => {
                    for item in items {
                        collect_texts(item, out);
                    }
                }
                _ => {}
            }
        }

        let _guard = THEME_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let prev_mode = Theme::mode();
        Theme::set_mode(ThemeMode::Dark);

        // 1. Simulation mode: 6 KPIs incl Duty Cycle, Loss & Duty Cycle card present,
        // Device Status hidden, duplicate "5 nodes" chip removed, hero card removed.
        let run_dashboard = |is_sim: bool| {
            let ctx = egui::Context::default();
            let mut topology = NetworkTopology::create_default_star();
            let stats = PacketStats::default();
            let active_tx = HashMap::new();
            let mut serial_port = String::new();
            let device_info = WioE5DeviceInfo::default();
            let mut metrics_range = 0usize;
            let mut nav = NavigationSection::Dashboard;
            let [mut f0, mut f1, mut f2, mut f3, mut f4, mut f5, mut f6, mut f7, mut f8, mut f9] =
                [false; 10];
            let mut out = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::Vec2::new(1440.0, 900.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    Theme::apply_to_ctx(ui.ctx());
                    egui::CentralPanel::default().show(ui, |ui| {
                        DashboardView::show(
                            ui,
                            &mut topology,
                            &stats,
                            &[],
                            &[],
                            &active_tx,
                            0,
                            false,
                            false,
                            false,
                            is_sim,
                            RegionalBand::EU868,
                            false,
                            radwio_hardware::DeviceProfile::default(),
                            &mut serial_port,
                            &[],
                            &device_info,
                            &device_info,
                            &[],
                            &[],
                            None,
                            None,
                            &mut metrics_range,
                            &mut nav,
                            &mut f0,
                            &mut f1,
                            &mut f2,
                            &mut f3,
                            &mut f4,
                            &mut f5,
                            &mut f6,
                            &mut f7,
                            &mut f8,
                            &mut f9,
                        );
                    });
                },
            );
            out.textures_delta.clear();
            let mut texts = Vec::new();
            for cs in &out.shapes {
                collect_texts(&cs.shape, &mut texts);
            }
            texts
        };

        let sim_texts = run_dashboard(true);
        assert!(sim_texts.iter().any(|t| t == "Duty Cycle"));
        assert!(sim_texts.iter().any(|t| t == "Loss & Duty Cycle"));
        assert!(
            !sim_texts.iter().any(|t| t == "Device Status"),
            "Device Status must be hidden in Simulation Mode"
        );
        assert!(
            !sim_texts.iter().any(|t| t == "5 nodes"),
            "Duplicate '5 nodes' chip must be removed from topology preview"
        );
        assert!(
            !sim_texts.iter().any(|t| t == "Run Simulation"),
            "Hero 'Run Simulation' button must be merged into TopToolbar"
        );
        assert!(
            !sim_texts.iter().any(|t| t == "Quick Controls"),
            "Quick Controls card must be removed (Stop/Reset live in TopToolbar)"
        );
        assert!(
            !sim_texts.iter().any(|t| t == "0 lost")
                || sim_texts.iter().filter(|t| t.as_str() == "0 lost").count() == 1,
            "'0 lost' must appear at most once on the Dashboard"
        );
        assert!(
            sim_texts.iter().any(|t| t == "1.0%"),
            "Duty-cycle gauge must label the 1.0% regulatory cap tick"
        );
        assert!(
            sim_texts.iter().any(|t| t == "0%"),
            "Duty-cycle gauge must label 0% left end"
        );

        let hw_texts = run_dashboard(false);
        assert!(hw_texts.iter().any(|t| t == "Device Status"));
        assert!(hw_texts.iter().any(|t| t == "Disconnected"));
        assert!(hw_texts.iter().any(|t| t.ends_with(" Scan")));
        assert!(
            !hw_texts.iter().any(|t| t == "Loss & Duty Cycle"),
            "Loss & Duty Cycle is Simulation-only"
        );

        Theme::set_mode(prev_mode);
    }
}
