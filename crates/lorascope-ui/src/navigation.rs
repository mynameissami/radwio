// NavigationSidebar — 208px wide, group labels, 36px items, accent left bar on selected.

use crate::theme::Theme;
use egui::{Color32, Frame, Margin, RichText, Stroke, Ui};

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
            Self::Dashboard => "chart",
            Self::Topology => "topology",
            Self::Simulator => "sim",
            Self::PacketAnalyzer => "pkt",
            Self::Hardware => "hw",
            Self::Experiments => "exp",
            Self::PowerAnalysis => "pwr",
            Self::Reports => "rpt",
            Self::Settings => "cfg",
        }
    }
}

pub struct NavigationSidebar;

impl NavigationSidebar {
    pub fn show(ui: &mut Ui, current: &mut NavigationSection) {
        let p = Theme::p();
        ui.vertical(|ui| {
            // Brand header
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.add_space(16.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("LoRaScope")
                            .strong()
                            .size(17.0)
                            .color(p.text_primary),
                    );
                    ui.label(
                        RichText::new("v0.1.0 · Lab Edition")
                            .size(11.0)
                            .color(p.text_disabled),
                    );
                });
            });
            ui.add_space(16.0);
            ui.separator();
            ui.add_space(8.0);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // Group 1
                    Self::group_label(ui, "SIMULATE & ANALYZE");
                    for section in &[
                        NavigationSection::Dashboard,
                        NavigationSection::Topology,
                        NavigationSection::Simulator,
                        NavigationSection::PacketAnalyzer,
                    ] {
                        Self::nav_item(ui, section, current);
                    }

                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(12.0);

                    // Group 2
                    Self::group_label(ui, "LAB & PERSISTENCE");
                    for section in &[
                        NavigationSection::Hardware,
                        NavigationSection::Experiments,
                        NavigationSection::PowerAnalysis,
                        NavigationSection::Reports,
                        NavigationSection::Settings,
                    ] {
                        Self::nav_item(ui, section, current);
                    }

                    // Push footer to bottom
                    ui.add_space(16.0);
                    ui.separator();
                    ui.add_space(8.0);

                    // Workspace footer — compact pinned card
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        Frame::new()
                            .fill(p.bg_raised)
                            .stroke(Stroke::new(1.0, p.border))
                            .corner_radius(6)
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width() - 16.0);
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("PROJECT WORKSPACE")
                                            .size(10.0)
                                            .strong()
                                            .color(p.text_disabled),
                                    );
                                    ui.label(
                                        RichText::new("LoRa Lab Alpha")
                                            .size(12.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.horizontal(|ui| {
                                        // Status dot
                                        let (rect, _) = ui.allocate_exact_size(
                                            egui::Vec2::splat(8.0),
                                            egui::Sense::hover(),
                                        );
                                        ui.painter().circle_filled(rect.center(), 3.5, p.ok);
                                        ui.label(
                                            RichText::new("SQLite: lorascope.db")
                                                .size(11.0)
                                                .color(p.text_secondary),
                                        );
                                    });
                                });
                            });
                    });
                    ui.add_space(16.0);
                });
        });
    }

    fn group_label(ui: &mut Ui, label: &str) {
        let p = Theme::p();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            ui.label(
                RichText::new(label)
                    .size(11.0)
                    .strong()
                    .color(p.text_disabled),
            );
        });
        ui.add_space(4.0);
    }

    fn nav_item(ui: &mut Ui, section: &NavigationSection, current: &mut NavigationSection) {
        let p = Theme::p();
        let is_selected = *current == *section;
        let bg = if is_selected {
            p.bg_selected
        } else {
            Color32::TRANSPARENT
        };
        let text_color = if is_selected {
            p.accent
        } else {
            p.text_primary
        };

        let resp = Frame::new()
            .fill(bg)
            .stroke(Stroke::NONE)
            .corner_radius(0)
            .inner_margin(Margin {
                left: 16,
                right: 8,
                top: 0,
                bottom: 0,
            })
            .show(ui, |ui| {
                ui.set_min_height(36.0);
                ui.horizontal(|ui| {
                    // 2px accent bar on left edge
                    if is_selected {
                        let r = ui.available_rect_before_wrap();
                        ui.painter().rect_filled(
                            egui::Rect::from_min_size(
                                egui::Pos2::new(r.left() - 16.0, r.top()),
                                egui::Vec2::new(2.0, 36.0),
                            ),
                            0.0,
                            p.accent,
                        );
                    }
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(section.title())
                            .size(13.0)
                            .color(text_color)
                            .strong(),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                })
                .inner
            })
            .inner;

        if resp.clicked() {
            *current = *section;
        }
    }
}
