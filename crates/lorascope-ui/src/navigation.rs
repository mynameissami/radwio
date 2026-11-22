use crate::theme::Theme;
use egui::{Color32, RichText, Stroke, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavigationSection {
    #[default]
    Dashboard,
    Topology,
    Simulator,
    PacketAnalyzer,
    Hardware,
    Experiments,
    PowerAnalysis,
    Reports,
    Settings,
}

impl NavigationSection {
    pub fn title(&self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Topology => "Network Topology",
            Self::Simulator => "Simulator",
            Self::PacketAnalyzer => "Packet Analyzer",
            Self::Hardware => "Hardware",
            Self::Experiments => "Experiments",
            Self::PowerAnalysis => "Power Analysis",
            Self::Reports => "Reports & Export",
            Self::Settings => "Settings",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::Dashboard => "📊",
            Self::Topology => "🕸️",
            Self::Simulator => "⚡",
            Self::PacketAnalyzer => "📦",
            Self::Hardware => "🔌",
            Self::Experiments => "🧪",
            Self::PowerAnalysis => "🔋",
            Self::Reports => "📑",
            Self::Settings => "⚙️",
        }
    }
}

pub struct NavigationSidebar;

impl NavigationSidebar {
    pub fn show(ui: &mut Ui, current: &mut NavigationSection) {
        ui.vertical(|ui| {
            // App Brand Header with subtle glowing border
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("📡").size(24.0));
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("LoRaScope")
                            .strong()
                            .size(17.0)
                            .color(Theme::ACCENT_CYAN),
                    );
                    ui.label(
                        RichText::new("v0.1.0 • Lab Edition")
                            .size(10.0)
                            .color(Theme::TEXT_MUTED),
                    );
                });
            });

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(8.0);

            // Category 1: Analyze & Simulate
            ui.label(
                RichText::new("SIMULATE & ANALYZE")
                    .size(9.5)
                    .strong()
                    .color(Theme::TEXT_MUTED),
            );
            ui.add_space(4.0);

            for section in &[
                NavigationSection::Dashboard,
                NavigationSection::Topology,
                NavigationSection::Simulator,
                NavigationSection::PacketAnalyzer,
            ] {
                Self::render_nav_item(ui, section, current);
            }

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(8.0);

            // Category 2: Hardware & Lab
            ui.label(
                RichText::new("LAB & PERSISTENCE")
                    .size(9.5)
                    .strong()
                    .color(Theme::TEXT_MUTED),
            );
            ui.add_space(4.0);

            for section in &[
                NavigationSection::Hardware,
                NavigationSection::Experiments,
                NavigationSection::PowerAnalysis,
                NavigationSection::Reports,
                NavigationSection::Settings,
            ] {
                Self::render_nav_item(ui, section, current);
            }

            ui.add_space(20.0);
            ui.separator();
            ui.add_space(8.0);

            // Workspace Info Card — flat, border only on top
            egui::Frame::new()
                .fill(Theme::BG_CARD)
                .stroke(Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(0)
                .inner_margin(10)
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("PROJECT WORKSPACE")
                            .size(9.0)
                            .strong()
                            .color(Theme::TEXT_MUTED),
                    );
                    ui.label(
                        RichText::new("LoRa Lab Alpha")
                            .size(11.5)
                            .strong()
                            .color(Theme::TEXT_PRIMARY),
                    );
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("●").size(8.0).color(Theme::ACCENT_GREEN));
                        ui.label(
                            RichText::new("SQLite: lorascope.db")
                                .size(10.0)
                                .color(Theme::TEXT_SECONDARY),
                        );
                    });
                });
        });
    }

    fn render_nav_item(ui: &mut Ui, section: &NavigationSection, current: &mut NavigationSection) {
        let is_selected = *current == *section;
        let bg_color = if is_selected {
            Theme::BG_CARD_HOVER
        } else {
            Color32::TRANSPARENT
        };

        let text_color = if is_selected {
            Theme::ACCENT_CYAN
        } else {
            Theme::TEXT_PRIMARY
        };

        // Flat: no border frame on item, left accent bar only when active
        egui::Frame::new()
            .fill(bg_color)
            .stroke(Stroke::NONE)
            .corner_radius(0)
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    // Left accent bar for selected item
                    if is_selected {
                        let rect = ui.available_rect_before_wrap();
                        ui.painter().rect_filled(
                            egui::Rect::from_min_size(
                                rect.min - egui::vec2(8.0, 0.0),
                                egui::vec2(3.0, rect.height() + 12.0),
                            ),
                            0.0,
                            Theme::ACCENT_CYAN,
                        );
                    }
                    let label_text = format!("{}  {}", section.icon(), section.title());
                    let resp = ui.add(
                        egui::Label::new(
                            RichText::new(label_text)
                                .size(12.5)
                                .color(text_color)
                                .strong(),
                        )
                        .sense(egui::Sense::click()),
                    );
                    if resp.clicked() {
                        *current = *section;
                    }
                });
            });
        ui.add_space(2.0);
    }
}
