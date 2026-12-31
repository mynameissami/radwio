use crate::icons;
use crate::theme::Theme;
use crate::widgets::card::{dashboard_card, SP_4, SP_8};
use crate::widgets::{primary_button, secondary_button, status_pill, Status};
use egui::{RichText, Ui};
use radwio_hardware::{DeviceProfile, SerialPortInfo, WioE5DeviceInfo};

pub struct DeviceStatusWidget;

impl DeviceStatusWidget {
    /// Hardware-Mode device status card. Hidden in Simulation Mode so it never wastes space.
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
        card_height: f32,
        on_connect_toggle: &mut bool,
        on_refresh_ports: &mut bool,
        on_query_info: &mut bool,
    ) {
        let p = Theme::p();

        let mut scan_btn = |ui: &mut Ui| {
            if secondary_button(ui, format!("{} Scan", icons::SCAN))
                .on_hover_text("Scan OS serial ports")
                .clicked()
            {
                *on_refresh_ports = true;
            }
        };

        dashboard_card(
            ui,
            "Device Status",
            card_height,
            Some(&mut scan_btn),
            |ui| {
                // Collapsed single-line empty state when disconnected (no triple "—" rows, no duplicate Port row)
                if !is_connected {
                    ui.horizontal_wrapped(|ui| {
                        status_pill(ui, "Disconnected", Status::Neutral);
                        let port_hint = if discovered_ports.is_empty() {
                            "No serial devices found".to_string()
                        } else {
                            format!("{} port(s) detected", discovered_ports.len())
                        };
                        ui.label(RichText::new(port_hint).size(12.0).color(p.text_secondary));
                    });
                    ui.add_space(SP_8);

                    if !discovered_ports.is_empty() || !selected_port.trim().is_empty() {
                        ui.horizontal(|ui| {
                            if discovered_ports.is_empty() {
                                ui.add(
                                    egui::TextEdit::singleline(selected_port)
                                        .hint_text("/dev/ttyUSB0")
                                        .desired_width((ui.available_width() - 96.0).max(80.0)),
                                );
                            } else {
                                egui::ComboBox::from_id_salt("dash_hw_port_cb")
                                    .width((ui.available_width() - 96.0).max(100.0))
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
                            let can_connect = !selected_port.trim().is_empty();
                            ui.add_enabled_ui(can_connect, |ui| {
                                if primary_button(ui, "Connect").clicked() {
                                    *on_connect_toggle = true;
                                }
                            });
                        });
                    } else {
                        ui.label(
                            RichText::new("Connect a Wio-E5 over USB-UART and click Scan.")
                                .size(12.0)
                                .color(p.text_muted),
                        );
                    }
                    if let Some(err) = hardware_error {
                        ui.add_space(SP_4);
                        ui.label(RichText::new(err).size(12.0).color(p.danger));
                    }
                    return;
                }

                // Connected state: real queried telemetry (top bar pill is sole home for "Connected")
                ui.horizontal_wrapped(|ui| {
                    if secondary_connected {
                        status_pill(ui, "2 nodes active", Status::Ok);
                    } else {
                        status_pill(ui, "1 node active", Status::Neutral);
                    }
                    ui.label(
                        RichText::new(device_profile.label())
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                });

                ui.add_space(SP_8);

                egui::Grid::new("device_specs_grid")
                    .num_columns(2)
                    .spacing([18.0, SP_4])
                    .show(ui, |ui| {
                        ui.label(RichText::new("Port").size(12.0).color(p.text_secondary));
                        let port_display = device_info
                            .port
                            .as_deref()
                            .unwrap_or(selected_port.as_str());
                        let port_text = if secondary_connected {
                            format!("{port_display} (+1)")
                        } else {
                            port_display.to_string()
                        };
                        ui.label(
                            RichText::new(port_text)
                                .size(12.0)
                                .family(egui::FontFamily::Monospace)
                                .color(p.text_primary),
                        );
                        ui.end_row();

                        ui.label(RichText::new("Firmware").size(12.0).color(p.text_secondary));
                        ui.label(
                            RichText::new(device_info.firmware.as_deref().unwrap_or("Unqueried"))
                                .size(12.0)
                                .family(egui::FontFamily::Monospace)
                                .color(p.text_primary),
                        );
                        ui.end_row();

                        ui.label(RichText::new("DevAddr").size(12.0).color(p.text_secondary));
                        ui.label(
                            RichText::new(device_info.dev_addr.as_deref().unwrap_or("Unqueried"))
                                .size(12.0)
                                .family(egui::FontFamily::Monospace)
                                .color(p.text_primary),
                        );
                        ui.end_row();

                        ui.label(
                            RichText::new("Mode / DR")
                                .size(12.0)
                                .color(p.text_secondary),
                        );
                        let mode_dr = match (&device_info.mode, &device_info.data_rate) {
                            (Some(m), Some(d)) => format!("{m} / {d}"),
                            (Some(m), None) => m.clone(),
                            (None, Some(d)) => d.clone(),
                            (None, None) => "Unqueried".to_string(),
                        };
                        ui.label(
                            RichText::new(mode_dr)
                                .size(12.0)
                                .family(egui::FontFamily::Monospace)
                                .color(p.text_primary),
                        );
                        ui.end_row();
                    });

                if let Some(err) = hardware_error {
                    ui.add_space(SP_4);
                    ui.label(RichText::new(err).size(12.0).color(p.danger));
                }

                ui.add_space(SP_8);
                // Disconnect lives solely in the top bar; keep Query Info here.
                ui.horizontal(|ui| {
                    if secondary_button(ui, "Query Info").clicked() {
                        *on_query_info = true;
                    }
                });
            },
        );
    }
}
