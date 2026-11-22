use egui::{RichText, Ui};
use lorascope_analytics::PacketStats;
use lorascope_domain::prelude::*;

use crate::components::{Badge, BadgeKind, Card, MetricTile};
use crate::theme::Theme;

pub struct ReportsView;

impl ReportsView {
    pub fn show(ui: &mut Ui, stats: &PacketStats, _packets: &[Packet]) {
        ui.vertical(|ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Reports & Research Export").size(16.0).strong().color(Theme::TEXT_PRIMARY));
                Badge::show(ui, "Phase 8 Foundation", BadgeKind::Info);
            });
            ui.separator();
            ui.add_space(8.0);

            // Summary Metrics
            ui.columns(4, |cols| {
                MetricTile::show(
                    &mut cols[0],
                    "Total Packets",
                    &format!("{}", stats.total_transmitted),
                    "Uplink frames",
                    Theme::TEXT_PRIMARY,
                    None,
                );
                MetricTile::show(
                    &mut cols[1],
                    "Delivered",
                    &format!("{}", stats.total_received),
                    &format!("{:.1}% delivery ratio", stats.delivery_ratio * 100.0),
                    Theme::ACCENT_GREEN,
                    Some(stats.delivery_ratio as f32),
                );
                MetricTile::show(
                    &mut cols[2],
                    "Lost / Collided",
                    &format!("{}", stats.total_lost + stats.total_collided),
                    &format!("{:.1}% loss ratio", stats.loss_ratio * 100.0),
                    Theme::ACCENT_RED,
                    Some(stats.loss_ratio as f32),
                );
                MetricTile::show(
                    &mut cols[3],
                    "Total Airtime",
                    &format!("{:.1} ms", stats.total_airtime_ms),
                    &format!("Avg Latency: {:.1} ms", stats.average_latency_ms),
                    Theme::ACCENT_CYAN,
                    None,
                );
            });

            ui.add_space(14.0);

            Card::show(ui, "Export Datasets for Scientific Publication", "📑", Some(Theme::ACCENT_CYAN), |ui| {
                ui.label(
                    RichText::new("Generate standardized data files preserving full experiment configuration, random seed, and packet event history.")
                        .size(10.5)
                        .color(Theme::TEXT_MUTED),
                );
                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    if ui.button(RichText::new("📥 Export Packets (CSV)").color(Theme::TEXT_PRIMARY).strong()).clicked() {
                        // Export CSV
                    }
                    if ui.button(RichText::new("📥 Export Full Experiment (JSON)").color(Theme::ACCENT_CYAN).strong()).clicked() {
                        // Export JSON
                    }
                });
            });
        });
    }
}
