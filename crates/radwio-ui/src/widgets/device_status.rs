use crate::icons::Icons;
use crate::theme::Theme;
use crate::widgets::{primary_button, secondary_button};
use egui::{Color32, Frame, Margin, RichText, Stroke, Ui};
use radwio_hardware::{DeviceProfile, SerialPortInfo, WioE5DeviceInfo};

pub struct DeviceStatusWidget;

impl DeviceStatusWidget {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        is_connected: bool,
        secondary_connected: bool,
        device_profile: DeviceProfile,
        selected_port: &mut String,
        discovered_ports: &[SerialPortInfo],
        device_info: &WioE5DeviceInfo,
        hardware_error: Option<&str>,
        on_connect_toggle: &mut bool,
        on_refresh_ports: &mut bool,
        on_query_info: &mut bool,
    ) {
        let p = Theme::p();

        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(10)
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_min_height(238.0);
                ui.horizontal(|ui| {
                    Icons::show_icon_box(ui, "plug", 15.0, p.text_primary, Color32::TRANSPARENT, 0);
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Device Status")
                            .size(14.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if secondary_button(ui, RichText::new("Scan").size(10.5))
                            .on_hover_text("Scan OS serial ports")
                            .clicked()
                        {
                            *on_refresh_ports = true;
                        }
                    });
                });

                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    let dot_col = if is_connected { p.ok } else { p.text_disabled };
                    Icons::status_dot(ui, dot_col);
                    ui.label(
                        RichText::new(if is_connected {
                            "Wio-E5 Development Kit"
                        } else {
                            "No Hardware Connected"
                        })
                        .size(12.5)
                        .strong()
                        .color(p.text_primary),
                    );
                });

                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    let (badge_text, badge_col, badge_bg) = if is_connected {
                        ("Connected", p.ok, Color32::from_rgb(10, 32, 20))
                    } else {
                        ("Disconnected", p.text_secondary, p.bg_raised)
                    };

                    Frame::new()
                        .fill(badge_bg)
                        .stroke(Stroke::new(1.0, badge_col))
                        .corner_radius(4)
                        .inner_margin(Margin::symmetric(8, 2))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(badge_text)
                                    .size(10.5)
                                    .strong()
                                    .color(badge_col),
                            );
                        });

                    if !is_connected {
                        let port_hint = if discovered_ports.len() >= 2 {
                            format!("{} ports (2 nodes)", discovered_ports.len())
                        } else {
                            format!("{} ports", discovered_ports.len())
                        };
                        ui.label(RichText::new(port_hint).size(10.5).color(p.text_disabled));
                    } else if secondary_connected {
                        ui.label(RichText::new("2 nodes active").size(10.5).color(p.ok));
                    }
                    ui.label(
                        RichText::new(device_profile.label())
                            .size(10.0)
                            .color(p.text_disabled),
                    );
                });

                ui.add_space(6.0);

                if !is_connected {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Port").size(11.0).color(p.text_secondary));
                        if discovered_ports.is_empty() {
                            ui.add(
                                egui::TextEdit::singleline(selected_port)
                                    .hint_text("Type port path or Scan")
                                    .desired_width(ui.available_width() - 8.0),
                            );
                        } else {
                            egui::ComboBox::from_id_salt("dash_hw_port_cb")
                                .width(ui.available_width() - 8.0)
                                .selected_text(selected_port.as_str())
                                .show_ui(ui, |ui| {
                                    for sp in discovered_ports {
                                        ui.selectable_value(
                                            selected_port,
                                            sp.path.clone(),
                                            &sp.description,
                                        );
                                    }
                                });
                        }
                    });
                    ui.add_space(4.0);
                }

                egui::Grid::new("device_specs_grid")
                    .num_columns(2)
                    .spacing([18.0, 3.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("Port").size(11.0).color(p.text_secondary));
                        ui.label(
                            RichText::new(if is_connected {
                                device_info
                                    .port
                                    .as_deref()
                                    .unwrap_or(selected_port.as_str())
                            } else {
                                "—"
                            })
                            .size(11.0)
                            .family(egui::FontFamily::Monospace)
                            .color(p.text_primary),
                        );
                        ui.end_row();

                        ui.label(RichText::new("Firmware").size(11.0).color(p.text_secondary));
                        ui.label(
                            RichText::new(device_info.firmware.as_deref().unwrap_or("—"))
                                .size(11.0)
                                .family(egui::FontFamily::Monospace)
                                .color(p.text_primary),
                        );
                        ui.end_row();

                        ui.label(RichText::new("DevAddr").size(11.0).color(p.text_secondary));
                        ui.label(
                            RichText::new(device_info.dev_addr.as_deref().unwrap_or("—"))
                                .size(11.0)
                                .family(egui::FontFamily::Monospace)
                                .color(p.text_primary),
                        );
                        ui.end_row();

                        ui.label(
                            RichText::new("Mode / DR")
                                .size(11.0)
                                .color(p.text_secondary),
                        );
                        let mode_dr = match (&device_info.mode, &device_info.data_rate) {
                            (Some(m), Some(d)) => format!("{} / {}", m, d),
                            (Some(m), None) => m.clone(),
                            (None, Some(d)) => d.clone(),
                            (None, None) => "—".to_string(),
                        };
                        ui.label(
                            RichText::new(mode_dr)
                                .size(11.0)
                                .family(egui::FontFamily::Monospace)
                                .color(p.text_primary),
                        );
                        ui.end_row();
                    });

                if let Some(err) = hardware_error {
                    ui.add_space(4.0);
                    ui.label(RichText::new(err).size(10.0).color(p.err));
                }

                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    let can_connect = is_connected || !selected_port.trim().is_empty();
                    ui.add_enabled_ui(can_connect, |ui| {
                        let resp = if is_connected {
                            secondary_button(ui, "Disconnect")
                        } else {
                            primary_button(ui, "Connect Hardware")
                        };
                        if resp.clicked() {
                            *on_connect_toggle = true;
                        }
                    });

                    ui.add_enabled_ui(is_connected, |ui| {
                        if secondary_button(ui, "Query Info").clicked() {
                            *on_query_info = true;
                        }
                    });
                });
            });
    }
}
