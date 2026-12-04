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
    pub use crate::bottom_panel::{BottomPanel, BottomTab};
    pub use crate::components::{Badge, BadgeKind, Card, HexViewer, MetricTile, SignalMeter};
    pub use crate::icons::Icons;
    pub use crate::inspector::RightInspector;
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
        topology::TopologyView,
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
                    TopToolbar::show(
                        ui,
                        &mut playback,
                        "LOCAL 01:37:01",
                        false,
                        &mut is_sim_mode,
                        &mut show_left,
                        &mut show_right,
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

    #[test]
    fn test_all_views_and_dual_wio_nodes_render_at_1280x720_and_1920x1080() {
        use radwio_hardware::{DeviceProfile, HardwareSessionLog, SerialPortInfo};
        use radwio_simulation::SimulationConfig;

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
                        TopologyView::show(ui, &mut topology, &mut sel_node, &active_tx, 0);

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
                assert_eq!(Theme::mode(), mode);
                output.textures_delta.clear();
            }
        }
        Theme::set_mode(prev_mode);
    }

    #[test]
    fn test_theme_mode_switching_and_palette_contrast() {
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
        assert_eq!(dark.bg_base, egui::Color32::from_rgb(5, 5, 7));

        // Lexend-Regular must be bundled and set as the primary Proportional font
        let fonts = Theme::build_font_definitions();
        assert!(fonts.font_data.contains_key("Lexend-Regular"));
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
}
