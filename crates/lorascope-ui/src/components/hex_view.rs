use crate::theme::Theme;
use crate::widgets::{status_pill, Status};
use egui::{RichText, ScrollArea, Ui};
use lorascope_domain::wire::WireFrame;

pub struct HexViewer;

impl HexViewer {
    /// Renders decoded WireFrame metadata (if valid) followed by a dual-column hex + ASCII dump.
    pub fn show(ui: &mut Ui, bytes: &[u8]) {
        let p = Theme::p();
        if bytes.is_empty() {
            ui.label(RichText::new("No payload data").color(p.text_disabled));
            return;
        }

        if let Ok(frame) = WireFrame::decode(bytes) {
            egui::Frame::new()
                .fill(p.bg_raised)
                .stroke(egui::Stroke::new(1.0, p.border))
                .corner_radius(6.0)
                .inner_margin(egui::Margin::symmetric(8, 5))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        status_pill(ui, "WireFrame v1 · CRC OK", Status::Ok);
                        let mut flags = Vec::new();
                        if frame.flags.ack_requested {
                            flags.push("ACK_REQ");
                        }
                        if frame.flags.is_ack {
                            flags.push("ACK");
                        }
                        if frame.flags.is_forwarded {
                            flags.push("FWD");
                        }
                        let flag_str = if flags.is_empty() {
                            "DATA".to_string()
                        } else {
                            flags.join("|")
                        };
                        ui.label(
                            RichText::new(format!(
                                "Node {:02} -> Node {:02} | Seq #{} | Hop {} | Flags: {} | Payload {}B",
                                frame.src_id,
                                frame.dst_id,
                                frame.seq,
                                frame.hop_count,
                                flag_str,
                                frame.payload.len()
                            ))
                            .family(egui::FontFamily::Monospace)
                            .size(11.0)
                            .color(p.text_secondary),
                        );
                    });
                });
            ui.add_space(4.0);
        }

        ScrollArea::vertical().max_height(140.0).show(ui, |ui| {
            egui::Frame::new()
                .fill(p.bg_base)
                .stroke(egui::Stroke::new(1.0, p.border))
                .corner_radius(4.0)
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
                                ui.label(
                                    RichText::new(format!("{:04X}", offset))
                                        .family(egui::FontFamily::Monospace)
                                        .size(10.5)
                                        .color(p.text_disabled),
                                );
                                ui.label(RichText::new("|").color(p.border));
                                ui.label(
                                    RichText::new(hex_part)
                                        .family(egui::FontFamily::Monospace)
                                        .size(10.5)
                                        .color(p.accent),
                                );
                                ui.label(RichText::new("|").color(p.border));
                                ui.label(
                                    RichText::new(ascii_part)
                                        .family(egui::FontFamily::Monospace)
                                        .size(10.5)
                                        .color(p.text_primary),
                                );
                            });
                        }
                    });
                });
        });
    }
}
