use egui::{RichText, Ui};
use lorascope_analytics::PacketStats;
use lorascope_domain::prelude::*;

use crate::theme::Theme;

pub struct ReportsView;

impl ReportsView {
    pub fn show(ui: &mut Ui, stats: &PacketStats, _packets: &[Packet]) {
        ui.vertical(|ui| {
            ui.label(RichText::new("Reports & Experiment Export").size(16.0).strong().color(Theme::TEXT_PRIMARY));
            ui.label(RichText::new("Export reproducible simulation data and metrics for engineering research (Phase 8 Foundation)").size(11.0).color(Theme::TEXT_MUTED));
            ui.separator();
            ui.add_space(8.0);

            egui::Frame::new()
                .fill(Theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, Theme::BORDER_COLOR))
                .corner_radius(6)
                .inner_margin(14)
                .show(ui, |ui| {
                    ui.label(RichText::new("Active Run Summary").strong().size(13.0).color(Theme::ACCENT_CYAN));
                    ui.add_space(6.0);

                    egui::Grid::new("reports_summary_grid").num_columns(2).spacing([20.0, 6.0]).show(ui, |ui| {
                        ui.label("Total Transmissions:");
                        ui.label(RichText::new(format!("{}", stats.total_transmitted)).strong());
                        ui.end_row();

                        ui.label("Packets Delivered:");
                        ui.label(RichText::new(format!("{}", stats.total_received)).strong().color(Theme::ACCENT_GREEN));
                        ui.end_row();

                        ui.label("Packets Lost:");
                        ui.label(RichText::new(format!("{}", stats.total_lost)).strong().color(Theme::ACCENT_RED));
                        ui.end_row();

                        ui.label("Delivery Ratio:");
                        ui.label(RichText::new(format!("{:.2}%", stats.delivery_ratio * 100.0)).strong().color(Theme::ACCENT_CYAN));
                        ui.end_row();

                        ui.label("Average Latency:");
                        ui.label(RichText::new(format!("{:.1} ms", stats.average_latency_ms)).strong());
                        ui.end_row();

                        ui.label("Total Airtime Used:");
                        ui.label(RichText::new(format!("{:.1} ms", stats.total_airtime_ms)).strong());
                        ui.end_row();
                    });

                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button(RichText::new("📥 Export Packets as CSV").color(Theme::TEXT_PRIMARY)).clicked() {
                            // CSV export
                        }
                        if ui.button(RichText::new("📥 Export Experiment JSON").color(Theme::ACCENT_CYAN)).clicked() {
                            // JSON export
                        }
                    });
                });
        });
    }
}
