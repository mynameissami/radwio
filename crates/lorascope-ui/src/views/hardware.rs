use crate::components::{Badge, BadgeKind, Card};
use crate::theme::Theme;
use egui::{RichText, Ui};

pub struct HardwareView;

impl HardwareView {
    pub fn show(ui: &mut Ui, is_connected: &mut bool, port_name: &mut String) {
        ui.vertical(|ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Hardware Interface & Serial Bridge").size(16.0).strong().color(Theme::TEXT_PRIMARY));
                if *is_connected {
                    Badge::dot(ui, "Device Connected", BadgeKind::Success);
                } else {
                    Badge::dot(ui, "Disconnected", BadgeKind::Neutral);
                }
            });
            ui.separator();
            ui.add_space(6.0);

            // 1. Connection Configuration Card
            Card::show(ui, "Serial Port Configuration (Wio-E5)", "🔌", Some(Theme::ACCENT_CYAN), |ui| {
                ui.label(
                    RichText::new("Direct UART interface with Seeed Studio Wio-E5 (STM32WLE5JC SoC). Supports standard 9600 baud 8N1 communication.")
                        .size(10.5)
                        .color(Theme::TEXT_MUTED),
                );
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Serial Port:").strong());
                    ui.add(egui::TextEdit::singleline(port_name).desired_width(160.0));
                    ui.label("Baud Rate: 9600");

                    let (btn_text, btn_color) = if *is_connected {
                        ("Disconnect Device", Theme::ACCENT_RED)
                    } else {
                        ("Connect Hardware", Theme::ACCENT_GREEN)
                    };

                    if ui.button(RichText::new(btn_text).color(btn_color).strong()).clicked() {
                        *is_connected = !*is_connected;
                    }
                });
            });

            ui.add_space(10.0);

            // 2. Hardware Safety Policy Card
            Card::show(ui, "Hardware Safety Policy Guardrails", "🛡️", Some(Theme::ACCENT_AMBER), |ui| {
                ui.label(RichText::new("Per LoRaScope Engineering Principles (Safety Constraints 5 & 6):").size(11.0).color(Theme::TEXT_PRIMARY));
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    Badge::show(ui, "Category 1 & 2 Allowed", BadgeKind::Success);
                    ui.label(RichText::new("Read-only identification (AT, AT+VER, AT+ID) and configuration queries.").size(10.5).color(Theme::TEXT_SECONDARY));
                });
                ui.horizontal(|ui| {
                    Badge::show(ui, "Category 3 Guarded", BadgeKind::Warning);
                    ui.label(RichText::new("RF transmission and parameter mutation require explicit confirmation.").size(10.5).color(Theme::TEXT_SECONDARY));
                });
                ui.horizontal(|ui| {
                    Badge::show(ui, "Category 5 Prohibited", BadgeKind::Error);
                    ui.label(RichText::new("Firmware reflashing and destructive memory writes are strictly disabled.").size(10.5).color(Theme::TEXT_SECONDARY));
                });
            });

            ui.add_space(10.0);

            // 3. Serial Terminal Console
            Card::show(ui, "Serial Terminal Monitor", "💻", Some(Theme::TEXT_MUTED), |ui| {
                egui::Frame::new()
                    .fill(Theme::BG_VOID)
                    .stroke(egui::Stroke::new(1.0, Theme::BORDER_SUBTLE))
                    .corner_radius(4)
                    .inner_margin(10)
                    .show(ui, |ui| {
                        let status_msg = if *is_connected {
                            ">> Port /dev/ttyACM0 opened (9600 8N1)\n>> AT+VER\n<< +VER: 4.0.11 (Wio-E5 Factory Firmware)\n>> AT+ID\n<< +ID: DevAddr, 26:01:27:85\n<< +ID: DevEui, 2C:F7:F1:20:32:30:A5:68\n>> Hardware ready for authorized queries."
                        } else {
                            ">> Serial port closed.\n>> Connect physical Wio-E5 development board to stream hardware diagnostics."
                        };

                        ui.label(
                            RichText::new(status_msg)
                                .family(egui::FontFamily::Monospace)
                                .size(11.0)
                                .color(if *is_connected { Theme::ACCENT_CYAN } else { Theme::TEXT_MUTED }),
                        );
                    });
            });
        });
    }
}
