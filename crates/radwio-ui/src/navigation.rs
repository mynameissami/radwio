use crate::icons::{self, Icons};
use crate::theme::Theme;
use egui::{
    Align, CursorIcon, Frame, Layout, Margin, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2,
};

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
            Self::Hardware => "Devices",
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
        let dark = ui.visuals().dark_mode;
        ui.spacing_mut().item_spacing.y = 4.0;

        let footer_id = ui.make_persistent_id("sidebar_footer_height");
        let cached_footer_h = ui
            .ctx()
            .data(|d| d.get_temp::<f32>(footer_id))
            .unwrap_or(120.0)
            .max(114.0);

        // Pin Settings + Active Experiment strictly to the bottom of the sidebar
        // without repeating app branding or bottom-bar telemetry.
        let mut measured_footer_h = cached_footer_h;
        egui::Panel::bottom("sidebar_footer_panel")
            .exact_size(cached_footer_h)
            .resizable(false)
            .frame(Frame::NONE)
            .show_separator_line(false)
            .show(ui, |ui| {
                let inner_resp = ui
                    .vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        Self::render_nav_item(ui, &NavigationSection::Settings, current, dark);
                        ui.add_space(4.0);
                        Self::active_context_card(
                            ui,
                            active_exp_name,
                            is_simulation_mode,
                            hardware_connected,
                            serial_port,
                            current,
                            dark,
                        );
                    })
                    .response;
                measured_footer_h = (inner_resp.rect.height() + 6.0).max(114.0);
            });

        if (measured_footer_h - cached_footer_h).abs() > 1.0 {
            ui.ctx()
                .data_mut(|d| d.insert_temp(footer_id, measured_footer_h));
            ui.ctx().request_repaint();
        }

        egui::CentralPanel::default()
            .frame(Frame::NONE)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("sidebar_nav_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        Self::section_header(ui, "CORE", dark);
                        for section in [NavigationSection::Dashboard, NavigationSection::Topology] {
                            Self::render_nav_item(ui, &section, current, dark);
                        }

                        Self::section_header(ui, "SIMULATION & RF", dark);
                        for section in [
                            NavigationSection::Simulator,
                            NavigationSection::PacketAnalyzer,
                            NavigationSection::Experiments,
                            NavigationSection::PowerAnalysis,
                        ] {
                            Self::render_nav_item(ui, &section, current, dark);
                        }

                        Self::section_header(ui, "SYSTEM", dark);
                        for section in [NavigationSection::Hardware, NavigationSection::Reports] {
                            Self::render_nav_item(ui, &section, current, dark);
                        }
                        ui.add_space(4.0);
                    });
            });
    }

    fn section_header(ui: &mut Ui, title: &str, _dark: bool) {
        let p = Theme::p();
        ui.add_space(8.0);
        ui.label(RichText::new(title).size(11.0).color(p.text_muted).strong());
        ui.add_space(2.0);
    }

    fn active_context_card(
        ui: &mut Ui,
        active_exp_name: &str,
        is_simulation_mode: bool,
        hardware_connected: bool,
        serial_port: &str,
        current: &mut NavigationSection,
        _dark: bool,
    ) {
        let p = Theme::p();
        ui.label(
            RichText::new(if is_simulation_mode {
                "ACTIVE EXPERIMENT"
            } else {
                "HARDWARE TARGET"
            })
            .size(11.0)
            .color(p.text_muted)
            .strong(),
        );
        ui.add_space(4.0);

        let (title, meta, status_color) = if is_simulation_mode {
            // Top bar is the sole home for the active experiment name (avoids duplication).
            let _ = active_exp_name;
            (
                "Switch Experiment".to_string(),
                "Open Experiments view".to_string(),
                p.ok,
            )
        } else if hardware_connected {
            let port = if serial_port.trim().is_empty() {
                "Serial device"
            } else {
                serial_port
            };
            (
                port.to_string(),
                "Connected • Open Devices".to_string(),
                p.ok,
            )
        } else {
            (
                "No device attached".to_string(),
                "Idle • Check port".to_string(),
                p.warn,
            )
        };

        let fill = p.bg_raised;
        let border = Stroke::new(1.0, p.border);

        let frame_resp = Frame::new()
            .fill(fill)
            .stroke(border)
            .corner_radius(6.0)
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let (dot_rect, _) =
                        ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
                    ui.painter()
                        .circle_filled(dot_rect.center(), 3.0, status_color);
                    ui.painter().circle_stroke(
                        dot_rect.center(),
                        5.0,
                        Stroke::new(1.0, Theme::with_alpha(status_color, 65)),
                    );
                    ui.add_space(2.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(icons::CARET_DOWN)
                                .size(12.0)
                                .color(p.text_secondary),
                        );
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(title)
                                        .size(12.0)
                                        .strong()
                                        .color(p.text_primary),
                                )
                                .truncate(),
                            );
                        });
                    });
                });
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(RichText::new(meta).size(12.0).color(p.text_secondary))
                        .truncate(),
                );
            });

        let resp = frame_resp
            .response
            .interact(Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        if resp.clicked() {
            *current = if is_simulation_mode {
                NavigationSection::Experiments
            } else {
                NavigationSection::Hardware
            };
        }
    }

    fn render_nav_item(
        ui: &mut Ui,
        section: &NavigationSection,
        current: &mut NavigationSection,
        _dark: bool,
    ) {
        let p = Theme::p();
        let is_selected = *current == *section;

        let w = ui.available_width();
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 32.0), Sense::click());
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);

        let (bg, text_color, icon_color) = if is_selected {
            (p.nav_active_bg, p.nav_active_fg, p.nav_active_fg)
        } else if resp.hovered() || resp.is_pointer_button_down_on() {
            (
                ui.visuals().widgets.hovered.weak_bg_fill,
                p.text_primary,
                p.text_primary,
            )
        } else {
            (p.transparent, p.text_secondary, p.text_secondary)
        };

        let painter = ui.painter();
        if bg != p.transparent {
            painter.rect_filled(rect, 6.0, bg);
        }
        if is_selected {
            let bar = Rect::from_min_max(
                Pos2::new(rect.left(), rect.top() + 4.0),
                Pos2::new(rect.left() + 3.0, rect.bottom() - 4.0),
            );
            painter.rect_filled(bar, 2.0, p.accent);
        }

        let icon_center = Pos2::new(rect.left() + 18.0, rect.center().y);
        Icons::draw_glyph(
            painter,
            icon_center,
            Icons::glyph_for_key(section.icon()),
            icons::SIZE_SM,
            icon_color,
        );

        painter.text(
            Pos2::new(rect.left() + 36.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            section.title(),
            egui::FontId::proportional(13.0),
            text_color,
        );

        if resp.clicked() {
            *current = *section;
        }
    }
}
