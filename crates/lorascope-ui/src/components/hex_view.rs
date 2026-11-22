use crate::theme::Theme;
use egui::{RichText, ScrollArea, Ui};

pub struct HexViewer;

impl HexViewer {
    /// Renders a professional dual-column hexadecimal and ASCII memory inspector.
    pub fn show(ui: &mut Ui, bytes: &[u8]) {
        if bytes.is_empty() {
            ui.label(RichText::new("No payload data").color(Theme::TEXT_MUTED));
            return;
        }

        ScrollArea::vertical().max_height(140.0).show(ui, |ui| {
            egui::Frame::new()
                .fill(Theme::BG_VOID)
                .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(0)
                .inner_margin(8)
                .show(ui, |ui| {
                    ui.vertical(|ui| {
                        for (chunk_idx, chunk) in bytes.chunks(16).enumerate() {
                            let offset = chunk_idx * 16;
                            let mut hex_part = String::new();
                            let mut ascii_part = String::new();

                            for (i, &b) in chunk.iter().enumerate() {
                                if i == 8 {
                                    hex_part.push(' ');
                                }
                                hex_part.push_str(&format!("{:02X} ", b));

                                if b.is_ascii_graphic() || b == b' ' {
                                    ascii_part.push(b as char);
                                } else {
                                    ascii_part.push('·');
                                }
                            }

                            // Pad hex part if chunk has fewer than 16 bytes
                            if chunk.len() < 16 {
                                let missing = 16 - chunk.len();
                                for i in 0..missing {
                                    if chunk.len() + i == 8 {
                                        hex_part.push(' ');
                                    }
                                    hex_part.push_str("   ");
                                }
                            }

                            ui.horizontal(|ui| {
                                // Offset
                                ui.label(
                                    RichText::new(format!("{:04X}", offset))
                                        .family(egui::FontFamily::Monospace)
                                        .size(10.5)
                                        .color(Theme::TEXT_MUTED),
                                );
                                ui.label(RichText::new("│").color(Theme::BORDER_COLOR));

                                // Hex Dump
                                ui.label(
                                    RichText::new(hex_part)
                                        .family(egui::FontFamily::Monospace)
                                        .size(10.5)
                                        .color(Theme::ACCENT_CYAN),
                                );
                                ui.label(RichText::new("│").color(Theme::BORDER_COLOR));

                                // ASCII string preview
                                ui.label(
                                    RichText::new(ascii_part)
                                        .family(egui::FontFamily::Monospace)
                                        .size(10.5)
                                        .color(Theme::TEXT_PRIMARY),
                                );
                            });
                        }
                    });
                });
        });
    }
}
