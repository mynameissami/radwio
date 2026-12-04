use crate::icons::Icons;
use crate::theme::Theme;
use egui::{Color32, CursorIcon, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};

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
    pub fn show(
        ui: &mut Ui,
        current: &mut NavigationSection,
        active_exp_name: &str,
        is_simulation_mode: bool,
        hardware_connected: bool,
        serial_port: &str,
    ) {
        let p = Theme::p();

        ui.vertical(|ui| {
            ui.add_space(6.0);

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
                        Self::render_nav_item(ui, section, current);
                        ui.add_space(3.0);
                    }

                    ui.add_space(16.0);

                    ui.label(
                        RichText::new(if is_simulation_mode {
                            "Active Experiment"
                        } else {
                            "Hardware Target"
                        })
                        .size(10.5)
                        .color(p.text_disabled),
                    );
                    ui.add_space(3.0);

                    Frame::new()
                        .fill(p.bg_card)
                        .stroke(Stroke::new(1.0, p.border))
                        .corner_radius(6)
                        .inner_margin(Margin::symmetric(10, 7))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let session_label = if is_simulation_mode {
                                active_exp_name
                            } else if hardware_connected {
                                serial_port
                            } else {
                                "No device attached"
                            };
                            ui.label(
                                RichText::new(session_label)
                                    .size(11.0)
                                    .strong()
                                    .color(p.text_primary),
                            );
                        });

                    ui.add_space(12.0);
                });
        });
    }

    fn render_nav_item(ui: &mut Ui, section: &NavigationSection, current: &mut NavigationSection) {
        let p = Theme::p();
        let is_selected = *current == *section;
        let is_light = crate::theme::Theme::mode() == crate::theme::ThemeMode::Light;
        let selected_accent = if is_light {
            p.accent_blue
        } else {
            p.text_primary
        };

        let w = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 32.0), Sense::click());
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

        let (bg, border, text_color, icon_color) = if is_selected {
            (
                p.bg_selected,
                Stroke::new(1.0, p.border_bright),
                p.text_primary,
                selected_accent,
            )
        } else if resp.is_pointer_button_down_on() {
            (
                p.bg_selected,
                Stroke::new(1.0, p.border),
                p.text_primary,
                p.text_primary,
            )
        } else if resp.hovered() {
            (
                p.bg_hover,
                Stroke::new(1.0, p.border),
                p.text_primary,
                selected_accent,
            )
        } else {
            (
                Color32::TRANSPARENT,
                Stroke::NONE,
                p.text_secondary,
                p.text_secondary,
            )
        };

        let painter = ui.painter();
        if bg != Color32::TRANSPARENT {
            painter.rect_filled(rect, 7.0, bg);
        }
        if border != Stroke::NONE {
            painter.rect_stroke(rect, 7.0, border, egui::StrokeKind::Outside);
        }
        if is_selected {
            // Crisp monochrome left bar in Dark Mode; vivid cobalt bar in Light Mode
            let bar = Rect::from_min_max(
                Pos2::new(rect.left() + 1.0, rect.top() + 6.0),
                Pos2::new(rect.left() + 3.5, rect.bottom() - 6.0),
            );
            painter.rect_filled(bar, 1.0, selected_accent);
        }

        let icon_center = Pos2::new(rect.left() + 19.0, rect.center().y);
        match section.icon() {
            "home" => Icons::draw_home(painter, icon_center, 15.0, icon_color),
            "mesh" => Icons::draw_network_mesh(painter, icon_center, 15.0, icon_color),
            "play" => Icons::draw_play(painter, icon_center, 15.0, icon_color),
            "signal" => Icons::draw_signal_bars(painter, icon_center, 15.0, icon_color),
            "chip" => Icons::draw_chip(painter, icon_center, 15.0, icon_color),
            "flask" => Icons::draw_flask(painter, icon_center, 15.0, icon_color),
            "bolt" => Icons::draw_bolt(painter, icon_center, 15.0, icon_color),
            "doc" => Icons::draw_document(painter, icon_center, 15.0, icon_color),
            "gear" => Icons::draw_gear(painter, icon_center, 15.0, icon_color),
            _ => {}
        }

        painter.text(
            Pos2::new(rect.left() + 34.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            section.title(),
            egui::FontId::proportional(12.5),
            text_color,
        );

        if resp.clicked() {
            *current = *section;
        }
    }
}
