use crate::icons::Icons;
use crate::theme::Theme;
use crate::widgets::sparkline::draw_sparkline;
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
            Self::Topology => "Topology",
            Self::Simulator => "Simulator",
            Self::PacketAnalyzer => "Packet Analyzer",
            Self::Hardware => "Hardware",
            Self::Experiments => "Experiments",
            Self::PowerAnalysis => "Power Analysis",
            Self::Reports => "Reports",
            Self::Settings => "Settings",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Self::Dashboard => "home",
            Self::Topology => "mesh",
            Self::Simulator => "play",
            Self::PacketAnalyzer => "signal",
            Self::Hardware => "chip",
            Self::Experiments => "flask",
            Self::PowerAnalysis => "bolt",
            Self::Reports => "doc",
            Self::Settings => "gear",
        }
    }
}

pub struct NavigationSidebar;

impl NavigationSidebar {
    pub fn show(ui: &mut Ui, current: &mut NavigationSection) {
        let p = Theme::p();

        ui.vertical(|ui| {
            ui.add_space(8.0);

            // Nav Items Scroll Area
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let items = [
                        NavigationSection::Dashboard,
                        NavigationSection::Topology,
                        NavigationSection::Simulator,
                        NavigationSection::PacketAnalyzer,
                        NavigationSection::Hardware,
                        NavigationSection::Experiments,
                        NavigationSection::PowerAnalysis,
                        NavigationSection::Reports,
                        NavigationSection::Settings,
                    ];

                    for section in &items {
                        Self::render_pill_nav_item(ui, section, current);
                        ui.add_space(3.0);
                    }

                    ui.add_space(24.0);

                    // Project selector section
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Project").size(10.5).color(p.text_disabled));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new("✕").size(10.0).color(p.text_disabled));
                        });
                    });

                    ui.add_space(3.0);

                    // Project dropdown card
                    Frame::new()
                        .fill(p.bg_card)
                        .stroke(Stroke::new(1.0, p.border))
                        .corner_radius(6)
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("LoRa Research Project")
                                        .size(11.0)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            RichText::new("v").size(11.0).color(p.text_secondary),
                                        );
                                    },
                                );
                            });
                        });

                    ui.add_space(10.0);

                    // System Online card with sparkline
                    Frame::new()
                        .fill(p.bg_card)
                        .stroke(Stroke::new(1.0, p.border))
                        .corner_radius(8)
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    Icons::status_dot(ui, p.accent_green);
                                    ui.add_space(2.0);
                                    ui.label(
                                        RichText::new("System Online")
                                            .size(11.5)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                });
                                ui.add_space(1.0);
                                ui.label(
                                    RichText::new("Ready for operations")
                                        .size(9.5)
                                        .color(p.text_disabled),
                                );
                                ui.add_space(4.0);

                                // Mini cyan wave sparkline
                                let spark_data =
                                    [0.2, 0.4, 0.3, 0.6, 0.5, 0.8, 0.65, 0.7, 0.4, 0.6];
                                draw_sparkline(
                                    ui,
                                    ui.available_width().max(60.0),
                                    16.0,
                                    p.accent,
                                    30,
                                    &spark_data,
                                );
                            });
                        });

                    ui.add_space(12.0);
                });
        });
    }

    fn render_pill_nav_item(
        ui: &mut Ui,
        section: &NavigationSection,
        current: &mut NavigationSection,
    ) {
        let p = Theme::p();
        let is_selected = *current == *section;

        let (bg, border, text_color, icon_color) = if is_selected {
            (
                p.accent_blue,
                Stroke::new(1.0, Color32::from_rgb(80, 160, 255)),
                Color32::WHITE,
                Color32::WHITE,
            )
        } else {
            (
                Color32::TRANSPARENT,
                Stroke::NONE,
                p.text_secondary,
                p.text_disabled,
            )
        };

        let resp = Frame::new()
            .fill(bg)
            .stroke(border)
            .corner_radius(8)
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    Icons::show_icon_box(
                        ui,
                        section.icon(),
                        16.0,
                        icon_color,
                        Color32::TRANSPARENT,
                        0,
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(section.title())
                            .size(12.5)
                            .strong()
                            .color(text_color),
                    );
                });
            });

        if ui
            .interact(resp.response.rect, resp.response.id, egui::Sense::click())
            .clicked()
        {
            *current = *section;
        }
    }
}
