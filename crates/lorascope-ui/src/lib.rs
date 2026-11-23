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
