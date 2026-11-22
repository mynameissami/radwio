use crate::theme::Theme;
use egui::{RichText, Ui};

pub struct HardwareView;

impl HardwareView {
    pub fn show(ui: &mut Ui, is_connected: &mut bool, port_name: &mut String) {
        ui.vertical(|ui| {
            ui.label(RichText::new("Hardware Interface (Wio-E5 Development Kit)").size(16.0).strong().color(Theme::TEXT_PRIMARY));
            ui.label(RichText::new("Direct serial AT communication with Seeed Studio Wio-E5 (Phase 6 Foundation)").size(11.0).color(Theme::TEXT_MUTED));
            ui.separator();
            ui.add_space(8.0);

            // Connection Configuration Panel
            egui::Frame::new()
                .fill(Theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(6)
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.label(RichText::new("Serial Connection Settings").strong().size(13.0).color(Theme::ACCENT_CYAN));
                    ui.add_space(6.0);

                    ui.horizontal(|ui| {
                        ui.label("Serial Port:");
                        ui.add(egui::TextEdit::singleline(port_name).desired_width(160.0));
                        ui.label("Baud Rate: 9600 (Wio-E5 default)");

                        let btn_text = if *is_connected { "Disconnect" } else { "Connect Device" };
                        let btn_color = if *is_connected { Theme::ACCENT_RED } else { Theme::ACCENT_GREEN };

                        if ui.button(RichText::new(btn_text).color(btn_color).strong()).clicked() {
                            *is_connected = !*is_connected;
                        }
                    });
                });

            ui.add_space(10.0);

            // AT Command Safety Policy Notice
            egui::Frame::new()
                .fill(Theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, Theme::ACCENT_AMBER))
                .corner_radius(6)
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.label(RichText::new("⚠️ Hardware Safety Policy").strong().size(12.0).color(Theme::ACCENT_AMBER));
                    ui.label(RichText::new("Per LoRaScope safety requirements (Constraint 5 & 6):").size(11.0).color(Theme::TEXT_PRIMARY));
                    ui.label("• Read-only info commands (AT, AT+VER, AT+ID) are permitted.");
                    ui.label("• Radio transmission and configuration-changing commands require explicit verification.");
                    ui.label("• No firmware flashing or destructive operations are permitted on teacher-provided hardware.");
                });

            ui.add_space(10.0);

            // Mock AT Console
            egui::Frame::new()
                .fill(Theme::BG_DARK)
                .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(6)
                .inner_margin(12)
                .show(ui, |ui| {
                    ui.label(RichText::new("Serial Terminal Console").strong().size(12.0).color(Theme::TEXT_MUTED));
                    ui.add_space(4.0);

                    let status_msg = if *is_connected {
                        ">> Device connected on port /dev/ttyACM0 (9600 8N1)\n>> AT+VER -> +VER: 4.0.11 (Wio-E5 Firmware)\n>> AT+ID  -> +ID: DevAddr, 26:01:27:85\n>> Ready for authorized read queries."
                    } else {
                        ">> Port closed. Connect a physical Wio-E5 board to begin hardware communication."
                    };

                    ui.label(
                        RichText::new(status_msg)
                            .family(egui::FontFamily::Monospace)
                            .size(11.0)
                            .color(if *is_connected { Theme::ACCENT_CYAN } else { Theme::TEXT_MUTED }),
                    );
                });
        });
    }
}
