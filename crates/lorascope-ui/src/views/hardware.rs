// HardwareView — serial port config, safety policy, serial terminal

use crate::theme::Theme;
use crate::widgets::{card, primary_button, secondary_button, section_header, status_pill, Status};
use egui::{Frame, Margin, RichText, Stroke, Ui};

pub struct HardwareView;

impl HardwareView {
    pub fn show(ui: &mut Ui, is_connected: &mut bool, port_name: &mut String) {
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
                if *is_connected {
                    status_pill(ui, "Connected", Status::Ok);
                } else {
                    status_pill(ui, "Disconnected", Status::Neutral);
                }
            });
            ui.label(
                RichText::new("UART bridge with Seeed Studio Wio-E5 (STM32WLE5JC)")
                    .size(12.0)
                    .color(p.text_secondary),
            );
            ui.add_space(24.0);

            // 1. Serial Port Config
            card(ui, |ui| {
                section_header(ui, "", "Serial Port Configuration", Some("Wio-E5 direct UART"));

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Port").size(13.0).color(p.text_secondary));
                    ui.add(
                        egui::TextEdit::singleline(port_name)
                            .desired_width(160.0),
                    );
                    ui.add_space(8.0);
                    ui.label(RichText::new("Baud").size(13.0).color(p.text_secondary));
                    ui.label(RichText::new("9600").size(13.0).family(egui::FontFamily::Monospace).color(p.text_primary));
                    ui.add_space(8.0);

                    if *is_connected {
                        if secondary_button(ui, "Disconnect").clicked() {
                            *is_connected = false;
                        }
                    } else if primary_button(ui, "Connect Hardware").clicked() {
                        *is_connected = true;
                    }
                });
            });

            ui.add_space(8.0);

            // 2. Safety Policy
            card(ui, |ui| {
                section_header(ui, "", "Hardware Safety Policy", Some("Engineering Principles 5 & 6"));

                for (label, desc, st) in &[
                    ("Allowed",    "Read-only identification (AT, AT+VER, AT+ID) and config queries.",       Status::Ok),
                    ("Guarded",    "RF transmission and parameter mutation require explicit confirmation.",  Status::Warn),
                    ("Prohibited", "Firmware reflashing and destructive memory writes are disabled.",        Status::Err),
                ] {
                    ui.horizontal(|ui| {
                        status_pill(ui, label, *st);
                        ui.label(RichText::new(*desc).size(12.0).color(p.text_secondary));
                    });
                    ui.add_space(4.0);
                }
            });

            ui.add_space(8.0);

            // 3. Serial Terminal
            card(ui, |ui| {
                section_header(ui, "", "Serial Terminal Monitor", None);

                Frame::new()
                    .fill(p.bg_base)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(6)
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_min_height(160.0);
                        let text = if *is_connected {
                            ">> Port /dev/ttyACM0 opened (9600 8N1)\n>> AT+VER\n<< +VER: 4.0.11 (Wio-E5 Factory Firmware)\n>> AT+ID\n<< +ID: DevAddr, 26:01:27:85\n<< +ID: DevEui, 2C:F7:F1:20:32:30:A5:68\n>> Hardware ready for authorized queries."
                        } else {
                            ">> Serial port closed.\n>> Connect physical Wio-E5 development board to stream hardware diagnostics."
                        };
                        let color = if *is_connected { p.accent } else { p.text_secondary };
                        ui.label(
                            RichText::new(text)
                                .family(egui::FontFamily::Monospace)
                                .size(13.0)
                                .color(color),
                        );
                    });
            });
        });
    }
}
