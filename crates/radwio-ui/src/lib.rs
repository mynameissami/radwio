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
    pub use crate::theme::Theme;
    pub use crate::toolbar::{PlaybackState, TopToolbar};
    pub use crate::views::{
        analyzer::{AnalyzerFilters, AnalyzerView},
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

        let mut output = ctx.run_ui(raw_input, |ui| {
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
                    is_sim_mode,
                    &mut serial_port,
                    &[],
                    &device_info,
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
}
