// ReportsView — summary metrics + export buttons

use crate::theme::Theme;
use crate::widgets::{card, secondary_button, section_header, stat_tile, status_pill, Status};
use egui::{RichText, Ui};
use lorascope_analytics::PacketStats;
use lorascope_domain::prelude::*;

pub struct ReportsView;

impl ReportsView {
    pub fn show(ui: &mut Ui, stats: &PacketStats, _packets: &[Packet]) {
        let p = Theme::p();
        ui.vertical(|ui| {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Reports & Export")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                status_pill(ui, "Phase 8", Status::Neutral);
            });
            ui.add_space(24.0);

            // Summary metrics
            ui.columns(4, |cols| {
                stat_tile(
                    &mut cols[0],
                    "Total Packets",
                    &format!("{}", stats.total_transmitted),
                    Some("Uplink frames"),
                );
                stat_tile(
                    &mut cols[1],
                    "Delivered",
                    &format!("{}", stats.total_received),
                    Some(&format!("{:.1}% PDR", stats.delivery_ratio * 100.0)),
                );
                stat_tile(
                    &mut cols[2],
                    "Lost / Collided",
                    &format!("{}", stats.total_lost + stats.total_collided),
                    Some(&format!("{:.1}% loss", stats.loss_ratio * 100.0)),
                );
                stat_tile(
                    &mut cols[3],
                    "Total Airtime",
                    &format!("{:.1}ms", stats.total_airtime_ms),
                    Some(&format!("Avg {:.1}ms latency", stats.average_latency_ms)),
                );
            });

            ui.add_space(16.0);

            card(ui, |ui| {
                section_header(
                    ui,
                    "",
                    "Export Datasets",
                    Some("Standardized formats for publication"),
                );

                ui.horizontal(|ui| {
                    if secondary_button(ui, "Export Packets (CSV)").clicked() { /* TODO */ }
                    if secondary_button(ui, "Export Full Experiment (JSON)").clicked() { /* TODO */
                    }
                });
            });
        });
    }
}
