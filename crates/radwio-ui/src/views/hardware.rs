// HardwareView — real OS serial port discovery, safety-gated AT terminal, real board logs

use crate::icons::Icons;
use crate::theme::Theme;
use crate::widgets::{card, primary_button, secondary_button, section_header, status_pill, Status};
use egui::{CursorIcon, Frame, Margin, RichText, ScrollArea, Stroke, Ui};
use radwio_domain::wire::WireFrame;
use radwio_hardware::{
    classify_wio_e5_command, detect_device_capabilities, detect_wio_nodes, CommandSafety,
    DeviceProfile, HardwareConnectionState, HardwareLogEntry, HardwareSessionLog, SerialPortInfo,
    WioE5DeviceInfo,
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
        device_profile: &mut DeviceProfile,
        logs: &[HardwareLogEntry],
        session: &HardwareSessionLog,
        command_input: &mut String,
        pending_confirmation: &mut Option<String>,
        regional_band: &mut String,
        antenna_verified: &mut bool,
        hardware_error: Option<&str>,
        on_connect_toggle: &mut bool,
        on_refresh_ports: &mut bool,
        on_send_command: &mut Option<(String, bool)>,
        on_clear_logs: &mut bool,
        secondary_connected: bool,
        secondary_port_name: &mut String,
        secondary_device_info: &WioE5DeviceInfo,
        secondary_logs: &[HardwareLogEntry],
        secondary_session: &HardwareSessionLog,
        secondary_error: Option<&str>,
        active_hw_target: &mut usize,
        on_secondary_connect_toggle: &mut bool,
        on_secondary_send_command: &mut Option<(String, bool)>,
    ) {
        let connection_state = device_info.connection_state;
        let p = Theme::p();
        ui.vertical(|ui| {
            // Page header
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Hardware Interface")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(6.0);
                // Show connection state pill
                status_pill(
                    ui,
                    connection_state.label(),
                    if connection_state.is_healthy() {
                        Status::Ok
                    } else {
                        Status::Neutral
                    },
                );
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
                    let detected_nodes = detect_wio_nodes(discovered_ports);
                    if detected_nodes.len() >= 2 {
                        card(ui, |ui| {
                            ui.set_width(ui.available_width());
                            section_header(
                                ui,
                                "",
                                "Detected Wio-E5 Communication Nodes",
                                Some("Two or more Wio-E5 serial devices detected — ready for dual-node communication"),
                            );
                            ui.horizontal_wrapped(|ui| {
                                status_pill(
                                    ui,
                                    &format!("{} Wio-E5 Nodes Available", detected_nodes.len()),
                                    Status::Ok,
                                );
                                if !(is_connected && secondary_connected)
                                    && primary_button(ui, "Connect Both Nodes").clicked()
                                {
                                    if port_name.is_empty() {
                                        *port_name = detected_nodes[0].port_path.clone();
                                    }
                                    if secondary_port_name.is_empty() {
                                        *secondary_port_name = detected_nodes[1].port_path.clone();
                                    }
                                    if !is_connected {
                                        *on_connect_toggle = true;
                                    }
                                    if !secondary_connected {
                                        *on_secondary_connect_toggle = true;
                                    }
                                }
                            });
                            ui.add_space(6.0);
                            for (idx, node) in detected_nodes.iter().enumerate().take(2) {
                                let node_connected = if idx == 0 {
                                    is_connected
                                } else {
                                    secondary_connected
                                };
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(&node.label)
                                            .size(12.5)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.label(
                                        RichText::new(format!("{} — {}", node.port_path, node.description))
                                            .family(egui::FontFamily::Monospace)
                                            .size(11.5)
                                            .color(p.text_secondary),
                                    );
                                    if node_connected {
                                        let node_info = if idx == 0 {
                                            device_info
                                        } else {
                                            secondary_device_info
                                        };
                                        status_pill(ui, "Connected", Status::Ok);
                                        if let Some(ref fw) = node_info.firmware {
                                            status_pill(ui, &format!("FW {}", fw), Status::Neutral);
                                        }
                                        if node_info.capabilities.supports_raw_lora_test {
                                            status_pill(ui, "Raw LoRa", Status::Accent);
                                        } else {
                                            status_pill(ui, "LoRaWAN AT", Status::Warn);
                                        }
                                    } else {
                                        status_pill(ui, "Available", Status::Accent);
                                    }
                                    if idx == 0 {
                                        if node_connected {
                                            if secondary_button(ui, "Disconnect Node 1").clicked() {
                                                *on_connect_toggle = true;
                                            }
                                        } else if secondary_button(ui, "Connect Node 1").clicked() {
                                            *port_name = node.port_path.clone();
                                            *on_connect_toggle = true;
                                        }
                                    } else if node_connected {
                                        if secondary_button(ui, "Disconnect Node 2").clicked() {
                                            *on_secondary_connect_toggle = true;
                                        }
                                    } else if secondary_button(ui, "Connect Node 2").clicked() {
                                        *secondary_port_name = node.port_path.clone();
                                        *on_secondary_connect_toggle = true;
                                    }
                                });
                            }
                            if let Some(err2) = secondary_error {
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!("Node-2 Error: {}", err2))
                                        .size(11.5)
                                        .color(p.err),
                                );
                            }
                        });
                        ui.add_space(8.0);
                    }

                    // 1. Serial Port Config & Discovery
                    card(ui, |ui| {
                        section_header(
                            ui,
                            "",
                            "Serial Port Configuration",
                            Some("Real host OS device discovery (/sys/class/tty)"),
                        );

                        ui.horizontal_wrapped(|ui| {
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
                            ui.spacing_mut().item_spacing.x = 8.0;
                            ui.spacing_mut().item_spacing.y = 8.0;
                            ui.label(RichText::new("Device Path").size(13.0).color(p.text_secondary));
                            let path_w = (ui.available_width() * 0.35).clamp(140.0, 260.0);
                            ui.add_enabled(
                                !connection_state.is_healthy(),
                                egui::TextEdit::singleline(port_name)
                                    .hint_text("Type port path or Scan")
                                    .desired_width(path_w),
                            );
                            ui.label(RichText::new("Baud").size(13.0).color(p.text_secondary));
                            egui::ComboBox::from_id_salt("hw_baud_cb")
                                .selected_text(format!("{}", *baud_rate))
                                .show_ui(ui, |ui| {
                                    for &b in &[9600_u32, 19200, 38400, 57600, 115200] {
                                        ui.selectable_value(baud_rate, b, format!("{}", b));
                                    }
                                });
                            ui.label(RichText::new("Profile").size(13.0).color(p.text_secondary));
                            egui::ComboBox::from_id_salt("hw_profile_cb")
                                .selected_text(device_profile.label())
                                .show_ui(ui, |ui| {
                                    for &prof in DeviceProfile::all() {
                                        if ui
                                            .selectable_value(device_profile, prof, prof.label())
                                            .changed()
                                        {
                                            *baud_rate = prof.default_baud_rate();
                                        }
                                    }
                                });

                            // Connection toggle shows differently based on state
                            match connection_state {
                                HardwareConnectionState::Disconnected | HardwareConnectionState::PortDiscovered => {
                                    if primary_button(ui, "Connect Hardware").clicked() {
                                        *on_connect_toggle = true;
                                    }
                                }
                                HardwareConnectionState::PortOpened
                                    if secondary_button(ui, "Disconnect").clicked() => {
                                        *on_connect_toggle = true;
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

                        let effective_caps =
                            detect_device_capabilities(*device_profile, device_info, None);
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new("Capabilities:")
                                    .size(12.0)
                                    .color(p.text_secondary),
                            );
                            if effective_caps.supports_firmware_query {
                                status_pill(ui, "FW Query", Status::Ok);
                            }
                            if effective_caps.supports_lorawan_at {
                                status_pill(ui, "LoRaWAN AT", Status::Ok);
                            }
                            if effective_caps.supports_raw_lora_test {
                                status_pill(ui, "Raw LoRa (AT+TEST)", Status::Accent);
                            } else {
                                status_pill(ui, "Restricted AT (Raw LoRa Hidden)", Status::Warn);
                            }
                        });

                        ui.add_space(6.0);

                        // Safe Read-only quick buttons (Category 1-2)
                        let target_is_secondary = *active_hw_target == 1;
                        let target_connected = if target_is_secondary {
                            secondary_connected
                        } else {
                            connection_state.is_healthy()
                        };
                        let active_logs = if target_is_secondary {
                            secondary_logs
                        } else {
                            logs
                        };
                        let active_session = if target_is_secondary {
                            secondary_session
                        } else {
                            session
                        };
                        let _ = secondary_device_info;

                        if discovered_ports.len() >= 2 || secondary_connected {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new("Target Node:")
                                        .size(12.0)
                                        .color(p.text_secondary),
                                );
                                ui.selectable_value(active_hw_target, 0, "Wio-Node-1");
                                ui.selectable_value(active_hw_target, 1, "Wio-Node-2");
                            });
                            ui.add_space(4.0);
                        }

                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new("Safe Queries (Read-Only):")
                                    .size(12.0)
                                    .color(p.text_secondary),
                            );
                            for cmd in ["AT", "AT+VER", "AT+ID", "AT+MODE=?", "AT+DR=?", "AT+CH=?"] {
                                let resp = ui.add_enabled(target_connected, egui::Button::new(cmd));
                                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                    if target_is_secondary {
                                        *on_secondary_send_command = Some((cmd.to_string(), false));
                                    } else {
                                        *on_send_command = Some((cmd.to_string(), false));
                                    }
                                }
                            }
                            if effective_caps.supports_raw_lora_test {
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
                            }
                        });

                        ui.add_space(6.0);

                        // Manual Command Input with live safety classification
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            ui.spacing_mut().item_spacing.y = 8.0;
                            let input_w = (ui.available_width() * 0.45).clamp(180.0, 360.0);
                            ui.add(
                                egui::TextEdit::singleline(command_input)
                                    .hint_text("Enter AT command (e.g. AT+VER)")
                                    .desired_width(input_w),
                            );

                            let raw_lora_blocked = !effective_caps.supports_raw_lora_test
                                && command_input
                                    .trim()
                                    .to_ascii_uppercase()
                                    .starts_with("AT+TEST");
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
                            if raw_lora_blocked {
                                status_pill(ui, "Unsupported on Restricted AT", Status::Err);
                            } else if !command_input.trim().is_empty() {
                                status_pill(ui, safety.label(), st);
                            }

                            let send_enabled = target_connected
                                && !command_input.trim().is_empty()
                                && !safety.is_prohibited()
                                && !raw_lora_blocked;
                            if ui
                                .add_enabled(send_enabled, egui::Button::new("Send Command"))
                                .on_hover_cursor(CursorIcon::PointingHand)
                                .clicked()
                            {
                                let cmd_str = command_input.trim().to_string();
                                if safety.requires_confirmation() {
                                    *pending_confirmation = Some(cmd_str);
                                } else if target_is_secondary {
                                    *on_secondary_send_command = Some((cmd_str, false));
                                } else {
                                    *on_send_command = Some((cmd_str, false));
                                }
                            }

                            ui.add_enabled_ui(!active_logs.is_empty(), |ui| {
                                if secondary_button(ui, "Clear Log").clicked() {
                                    *on_clear_logs = true;
                                }
                            });
                        });

                        // Explicit user confirmation prompt for guarded config / RF TX commands
                        if let Some(pending_cmd) = pending_confirmation.clone() {
                            let band_chosen =
                                regional_band.as_str() != "Unspecified — Check Local Allocation";
                            let gate_ready = *antenna_verified && band_chosen;

                            ui.add_space(6.0);
                            Frame::new()
                                .fill(p.status_warn_bg)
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
                                                if target_is_secondary {
                                                    *on_secondary_send_command = Some((pending_cmd, true));
                                                } else {
                                                    *on_send_command = Some((pending_cmd, true));
                                                }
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

                        // Durable validation session summary. The worker archives the
                        // full session as JSON when the port disconnects or fails.
                        if !active_session.entries.is_empty() {
                            ui.horizontal_wrapped(|ui| {
                                let short_id = if active_session.session_id.is_empty() {
                                    "—".to_string()
                                } else {
                                    active_session.session_id.chars().take(8).collect::<String>()
                                };
                                status_pill(
                                    ui,
                                    &format!("Validation session {}", short_id),
                                    Status::Neutral,
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "{} entries · {} errors · {} timeouts · {} RX frames",
                                        active_session.entries.len(),
                                        active_session.error_count,
                                        active_session.timeout_count,
                                        active_session.rx_frame_count
                                    ))
                                    .size(11.5)
                                    .color(p.text_secondary),
                                );
                            });
                            ui.label(
                                RichText::new(
                                    "Session JSON is archived automatically on disconnect or transport failure (hardware_sessions/).",
                                )
                                .size(11.0)
                                .color(p.text_secondary),
                            );
                            ui.add_space(4.0);
                        }

                        // Real serial monitor output
                        Frame::new()
                            .fill(p.bg_base)
                            .stroke(Stroke::new(1.0, p.border))
                            .corner_radius(6)
                            .inner_margin(Margin::same(12))
                            .show(ui, |ui| {
                                ui.set_min_height(150.0);
                                ui.set_width(ui.available_width());
                                if active_logs.is_empty() {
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
                                            for entry in active_logs {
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
