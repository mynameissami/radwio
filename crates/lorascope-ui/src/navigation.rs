use crate::theme::Theme;
use egui::{Color32, RichText, Ui};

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

    pub fn all() -> &'static [NavigationSection] {
        &[
            Self::Dashboard,
            Self::Topology,
            Self::Simulator,
            Self::PacketAnalyzer,
            Self::Hardware,
            Self::Experiments,
            Self::PowerAnalysis,
            Self::Reports,
            Self::Settings,
        ]
    }
}

pub struct NavigationSidebar;

impl NavigationSidebar {
    pub fn show(ui: &mut Ui, current: &mut NavigationSection) {
        ui.vertical(|ui| {
            // App Brand Header
            ui.add_space(10.0);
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

            ui.add_space(12.0);
            ui.separator();
            ui.add_space(8.0);

            ui.label(
                RichText::new("NAVIGATION")
                    .size(10.0)
                    .strong()
                    .color(Theme::TEXT_MUTED),
            );
            ui.add_space(4.0);

            for section in NavigationSection::all() {
                let is_selected = *current == *section;
                let bg_color = if is_selected {
                    Theme::BG_CARD
                } else {
                    Color32::TRANSPARENT
                };

                let text_color = if is_selected {
                    Theme::ACCENT_CYAN
                } else {
                    Theme::TEXT_PRIMARY
                };

                egui::Frame::new()
                    .fill(bg_color)
                    .corner_radius(6)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        let label_text = format!("{}  {}", section.icon(), section.title());
                        let resp = ui.add(
                            egui::Label::new(
                                RichText::new(label_text)
                                    .size(13.0)
                                    .color(text_color)
                                    .strong(),
                            )
                            .sense(egui::Sense::click()),
                        );
                        if resp.clicked() {
                            *current = *section;
                        }
                    });
                ui.add_space(2.0);
            }

            ui.add_space(20.0);
            ui.separator();
            ui.add_space(8.0);

            // Workspace Info Card
            egui::Frame::new()
                .fill(Theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(6)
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
                            .size(11.0)
                            .strong()
                            .color(Theme::TEXT_PRIMARY),
                    );
                    ui.label(
                        RichText::new("SQLite: lorascope.db")
                            .size(10.0)
                            .color(Theme::TEXT_SECONDARY),
                    );
                });
        });
    }
}
