// HardwareView — real OS serial port discovery, safety-gated AT terminal, real board logs

use crate::icons::Icons;
use crate::theme::Theme;
use crate::widgets::{card, primary_button, secondary_button, section_header, status_pill, Status};
use egui::{Color32, CursorIcon, Frame, Margin, RichText, ScrollArea, Stroke, Ui};
use radwio_domain::wire::WireFrame;
use radwio_hardware::{
    classify_wio_e5_command, CommandSafety, HardwareConnectionState, HardwareLogEntry,
    SerialPortInfo, WioE5DeviceInfo,
};

pub const REGIONAL_BANDS: &[&str] = &[
    "Unspecified — Check Local Allocation",
    "AS923 (920–923 MHz)",
    "EU868 (863–870 MHz)",
    "US915 (902–928 MHz)",
    "IN865 (865–867 MHz)",
    "CN470 (470–510 MHz)",
    "AU915 (915–928 MHz)",
    "Custom (Verified Locally)",
];

pub struct HardwareView;

impl HardwareView {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        is_connected: bool,
        port_name: &mut String,
        baud_rate: &mut u32,
        discovered_ports: &[SerialPortInfo],
        device_info: &WioE5DeviceInfo,
        logs: &[HardwareLogEntry],
        command_input: &mut String,
        pending_confirmation: &mut Option<String>,
        regional_band: &mut String,
        antenna_verified: &mut bool,
        hardware_error: Option<&str>,
        on_connect_toggle: &mut bool,
        on_refresh_ports: &mut bool,
        on_send_command: &mut Option<(String, bool)>,
        on_clear_logs: &mut bool,
    ) {
        let connection_state = device_info.connection_state;
        let p = Theme::p();
        ui.vertical(|ui| {
            // Page header
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Hardware Interface")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                // Show connection state pill
                status_pill(ui, connection_state.label(), if connection_state.is_healthy() { Status::Ok } else { Status::Neutral });
            });
            ui.label(
                RichText::new(
                    "Real UART bridge for Seeed Studio Wio-E5 (STM32WLE5JC) — Live RX listening & safety-gated AT",
                )
                .size(12.0)
                .color(p.text_secondary),
            );
            ui.add_space(12.0);

            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // 1. Serial Port Config & Discovery
                    card(ui, |ui| {
                        section_header(
                            ui,
                            "",
                            "Serial Port Configuration",
                            Some("Real host OS device discovery (/sys/class/tty)"),
                        );

                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Detected Ports:")
                                    .size(12.5)
                                    .color(p.text_secondary),
                            );
                            if discovered_ports.is_empty() {
                                ui.label(
                                    RichText::new("None found (plug in USB-UART or type path)")
                                        .size(12.0)
                                        .color(p.warn),
                                );
                            } else {
                                egui::ComboBox::from_id_salt("hw_ports_cb")
                                    .selected_text(port_name.as_str())
                                    .show_ui(ui, |ui| {
                                        for sp in discovered_ports {
                                            ui.selectable_value(
                                                port_name,
                                                sp.path.clone(),
                                                &sp.description,
                                            );
                                        }
                                    });
                            }
                            if secondary_button(ui, "Scan Ports").clicked() {
                                *on_refresh_ports = true;
                            }
                        });

                        ui.add_space(6.0);

                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Device Path").size(13.0).color(p.text_secondary));
                            ui.add_enabled(
                                !connection_state.is_healthy(),
                                egui::TextEdit::singleline(port_name)
                                    .hint_text("Type port path or Scan")
                                    .desired_width(180.0),
                            );
                            ui.add_space(8.0);
                            ui.label(RichText::new("Baud").size(13.0).color(p.text_secondary));
                            egui::ComboBox::from_id_salt("hw_baud_cb")
                                .selected_text(format!("{}", *baud_rate))
                                .show_ui(ui, |ui| {
                                    for &b in &[9600_u32, 19200, 38400, 57600, 115200] {
                                        ui.selectable_value(baud_rate, b, format!("{}", b));
                                    }
                                });
                            ui.add_space(8.0);

                            // Connection toggle shows differently based on state
                            match connection_state {
                                HardwareConnectionState::Disconnected | HardwareConnectionState::PortDiscovered => {
                                    if primary_button(ui, "Connect Hardware").clicked() {
                                        *on_connect_toggle = true;
                                    }
                                }
                                HardwareConnectionState::PortOpened => {
                                    if secondary_button(ui, "Disconnect").clicked() {
                                        *on_connect_toggle = true;
                                    }
                                }
                                _ => {}
                            }
                        });

                        ui.add_space(6.0);

                        // Regional ISM Frequency Plan & Antenna Pre-Flight Safety
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new("Regional Band:")
                                    .size(12.5)
                                    .color(p.text_secondary),
                            );
                            egui::ComboBox::from_id_salt("hw_band_cb")
                                .selected_text(regional_band.as_str())
                                .width(240.0)
                                .show_ui(ui, |ui| {
                                    for &band in REGIONAL_BANDS {
                                        ui.selectable_value(
                                            regional_band,
                                            band.to_string(),
                                            band,
                                        );
                                    }
                                });
                            ui.checkbox(
                                antenna_verified,
                                RichText::new("50-ohm antenna attached & local allocation verified")
                                    .size(12.0)
                                    .color(if *antenna_verified {
                                        p.accent_green
                                    } else {
                                        p.text_secondary
                                    }),
                            );
                        });
                        ui.label(
                            RichText::new(
                                "Notice: Regional ISM allocations differ worldwide (never assume EU868 by default; verify local spectrum rules before TX).",
                            )
                            .size(11.0)
                            .color(p.text_disabled),
                        );

                        if let Some(err) = hardware_error {
                            ui.add_space(6.0);
                            ui.label(RichText::new(err).size(12.0).color(p.accent_red));
                        }
                    });

                    ui.add_space(8.0);

                    // 2. Queried Hardware Identity (strictly real parsed values)
                    card(ui, |ui| {
                        section_header(
                            ui,
                            "",
                            "Queried Device Identity",
                            Some("Populated solely from physical Wio-E5 AT responses"),
                        );
                        egui::Grid::new("hw_identity_grid")
                            .num_columns(4)
                            .spacing([20.0, 6.0])
                            .show(ui, |ui| {
                                let items = [
                                    ("Firmware", device_info.firmware.as_deref().unwrap_or("—")),
                                    ("DevAddr", device_info.dev_addr.as_deref().unwrap_or("—")),
                                    ("DevEui", device_info.dev_eui.as_deref().unwrap_or("—")),
                                    ("Mode", device_info.mode.as_deref().unwrap_or("—")),
                                    ("Region", device_info.region.as_deref().unwrap_or("—")),
                                    ("Data Rate", device_info.data_rate.as_deref().unwrap_or("—")),
                                ];
                                for (idx, (k, v)) in items.iter().enumerate() {
                                    ui.label(RichText::new(*k).size(12.0).color(p.text_secondary));
                                    ui.label(
                                        RichText::new(*v)
                                            .size(12.0)
                                            .family(egui::FontFamily::Monospace)
                                            .color(p.text_primary),
                                    );
                                    if idx % 2 == 1 {
                                        ui.end_row();
                                    }
                                }
                            });
                    });

                    ui.add_space(8.0);

                    // 3. Read-Only Queries & Safety-Gated AT Terminal
                    card(ui, |ui| {
                        section_header(
                            ui,
                            "",
                            "AT Command Terminal & Safety Gate",
                            Some("Categories 1–2 allowed immediately · Categories 3–4 require confirmation · Category 5 blocked"),
                        );

                        // Safe Read-only quick buttons (Category 1-2)
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new("Safe Queries (Read-Only):")
                                    .size(12.0)
                                    .color(p.text_secondary),
                            );
                            for cmd in ["AT", "AT+VER", "AT+ID", "AT+MODE=?", "AT+DR=?", "AT+CH=?"] {
                                let resp = ui.add_enabled(connection_state.is_healthy(), egui::Button::new(cmd));
                                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                    *on_send_command = Some((cmd.to_string(), false));
                                }
                            }
                            ui.add_space(8.0);
                            if secondary_button(ui, "Stage WireFrame TX")
                                .on_hover_text("Stages an AT+TEST=TXLRPKT WireFrame hex command (requires confirmation)")
                                .clicked()
                            {
                                let wf = WireFrame::new(2, 1, 1, b"PING".to_vec());
                                if let Ok(hex) = wf.to_hex() {
                                    *command_input = format!("AT+TEST=TXLRPKT,\"{}\"", hex);
                                }
                            }
                        });

                        ui.add_space(6.0);

                        // Manual Command Input with live safety classification
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(command_input)
                                    .hint_text("Enter AT command (e.g. AT+VER)")
                                    .desired_width(240.0),
                            );

                            let (safety, _desc) = classify_wio_e5_command(command_input);
                            let st = match safety {
                                CommandSafety::ReadOnlyInfo | CommandSafety::ReadOnlyConfig => {
                                    Status::Ok
                                }
                                CommandSafety::ConfigChange | CommandSafety::RfTransmission => {
                                    Status::Warn
                                }
                                CommandSafety::Dangerous => Status::Err,
                            };
                            if !command_input.trim().is_empty() {
                                status_pill(ui, safety.label(), st);
                            }

                            let send_enabled =
                                is_connected && !command_input.trim().is_empty() && !safety.is_prohibited();
                            if ui
                                .add_enabled(send_enabled, egui::Button::new("Send Command"))
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .clicked()
                            {
                                let cmd_str = command_input.trim().to_string();
                                if safety.requires_confirmation() {
                                    *pending_confirmation = Some(cmd_str);
                                } else {
                                    *on_send_command = Some((cmd_str, false));
                                }
                            }

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.add_enabled_ui(!logs.is_empty(), |ui| {
                                        if secondary_button(ui, "Clear Log").clicked() {
                                            *on_clear_logs = true;
                                        }
                                    });
                                },
                            );
                        });

                        // Explicit user confirmation prompt for guarded config / RF TX commands
                        if let Some(pending_cmd) = pending_confirmation.clone() {
                            let band_chosen =
                                regional_band.as_str() != "Unspecified — Check Local Allocation";
                            let gate_ready = *antenna_verified && band_chosen;

                            ui.add_space(6.0);
                            Frame::new()
                                .fill(Color32::from_rgb(38, 28, 12))
                                .stroke(Stroke::new(1.0, p.warn))
                                .corner_radius(6)
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    ui.vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            Icons::status_dot(ui, p.warn);
                                            ui.label(
                                                RichText::new(format!(
                                                    "Confirm guarded command '{}'?",
                                                    pending_cmd
                                                ))
                                                .size(12.5)
                                                .strong()
                                                .color(p.warn),
                                            );
                                        });
                                        if !gate_ready {
                                            ui.label(
                                                RichText::new(
                                                    "Blocked until you select a specific Regional Band above and check the 50-ohm antenna box.",
                                                )
                                                .size(11.5)
                                                .color(p.err),
                                            );
                                        } else {
                                            ui.label(
                                                RichText::new(format!(
                                                    "Verified band: {} · Antenna confirmed",
                                                    regional_band
                                                ))
                                                .size(11.5)
                                                .color(p.accent_green),
                                            );
                                        }
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            if ui
                                                .add_enabled(
                                                    gate_ready,
                                                    egui::Button::new("Confirm & Send"),
                                                )
                                                .on_hover_cursor(CursorIcon::PointingHand)
                                                .clicked()
                                            {
                                                *on_send_command = Some((pending_cmd, true));
                                                *pending_confirmation = None;
                                            }
                                            if ui
                                                .button("Cancel")
                                                .on_hover_cursor(CursorIcon::PointingHand)
                                                .clicked()
                                            {
                                                *pending_confirmation = None;
                                            }
                                        });
                                    });
                                });
                        }

                        ui.add_space(8.0);

                        // Real serial monitor output
                        Frame::new()
                            .fill(p.bg_base)
                            .stroke(Stroke::new(1.0, p.border))
                            .corner_radius(6)
                            .inner_margin(Margin::same(12))
                            .show(ui, |ui| {
                                ui.set_min_height(150.0);
                                ui.set_width(ui.available_width());
                                if logs.is_empty() {
                                    ui.label(
                                        RichText::new(
                                            ">> No serial traffic yet.\n>> Select a detected port and click Connect Hardware to communicate with a physical Wio-E5 board.",
                                        )
                                        .family(egui::FontFamily::Monospace)
                                        .size(12.5)
                                        .color(p.text_secondary),
                                    );
                                } else {
                                    ScrollArea::vertical()
                                        .max_height(180.0)
                                        .stick_to_bottom(true)
                                        .show(ui, |ui| {
                                            for entry in logs {
                                                let col = match entry.direction.as_str() {
                                                    "TX" => p.accent,
                                                    "RX" => p.accent_green,
                                                    "ERR" => p.accent_red,
                                                    _ => p.text_secondary,
                                                };
                                                let line = format!(
                                                    "[{}] {} | {}",
                                                    entry.timestamp.format("%H:%M:%S"),
                                                    entry.direction,
                                                    entry.text.trim()
                                                );
                                                ui.label(
                                                    RichText::new(line)
                                                        .family(egui::FontFamily::Monospace)
                                                        .size(12.0)
                                                        .color(col),
                                                );
                                            }
                                        });
                                }
                            });
                    });
                });
        });
    }
}
