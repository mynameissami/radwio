// ReportsView — mode-aware summary metrics & real CSV / JSON / Markdown dataset exports

use crate::theme::Theme;
use crate::widgets::{
    card, primary_button, provenance_badge, secondary_button, section_header, stat_tile, Provenance,
};
use egui::{RichText, Ui};
use radwio_analytics::PacketStats;
use radwio_domain::prelude::*;
use radwio_hardware::HardwareLogEntry;
use radwio_import::PPK2Dataset;

pub struct ReportsView;

impl ReportsView {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        is_simulation_mode: bool,
        stats: &PacketStats,
        packets: &[Packet],
        hardware_logs: &[HardwareLogEntry],
        ppk2_dataset: Option<&PPK2Dataset>,
        export_status: Option<&str>,
        on_export_csv: &mut bool,
        on_export_json: &mut bool,
        on_export_markdown: &mut bool,
    ) {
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
                provenance_badge(
                    ui,
                    if is_simulation_mode {
                        Provenance::Simulation
                    } else {
                        Provenance::Hardware
                    },
                );
                if ppk2_dataset.is_some() {
                    provenance_badge(ui, Provenance::ImportedMeasurement);
                }
            });
            ui.add_space(16.0);

            if is_simulation_mode {
                ui.columns(4, |cols| {
                    stat_tile(
                        &mut cols[0],
                        "Total Packets",
                        &format!("{}", stats.total_transmitted),
                        Some("Simulation frames"),
                    );
                    stat_tile(
                        &mut cols[1],
                        "Delivered",
                        &format!("{}", stats.total_received),
                        Some(&if stats.total_transmitted > 0 {
                            format!("{:.1}% PDR", stats.delivery_ratio * 100.0)
                        } else {
                            "— PDR".to_string()
                        }),
                    );
                    stat_tile(
                        &mut cols[2],
                        "Lost / Collided",
                        &format!("{}", stats.total_lost + stats.total_collided),
                        Some(&if stats.total_transmitted > 0 {
                            format!("{:.1}% loss", stats.loss_ratio * 100.0)
                        } else {
                            "— loss".to_string()
                        }),
                    );
                    stat_tile(
                        &mut cols[3],
                        "Total Airtime",
                        &format!("{:.1}ms", stats.total_airtime_ms),
                        Some(&if stats.total_received > 0 {
                            format!("Avg {:.1}ms latency", stats.average_latency_ms)
                        } else {
                            "No RX yet".to_string()
                        }),
                    );
                });
            } else {
                let tx_cmds = hardware_logs.iter().filter(|l| l.direction == "TX").count();
                let rx_resps = hardware_logs.iter().filter(|l| l.direction == "RX").count();
                let errs = hardware_logs
                    .iter()
                    .filter(|l| l.direction == "ERR")
                    .count();
                ui.columns(4, |cols| {
                    stat_tile(
                        &mut cols[0],
                        "Hardware AT Commands",
                        &format!("{}", tx_cmds),
                        Some("Host -> Wio-E5"),
                    );
                    stat_tile(
                        &mut cols[1],
                        "Parsed Responses",
                        &format!("{}", rx_resps),
                        Some("Wio-E5 -> Host"),
                    );
                    stat_tile(
                        &mut cols[2],
                        "Hardware RX Frames",
                        &format!("{}", packets.len()),
                        Some("Live air captures"),
                    );
                    stat_tile(
                        &mut cols[3],
                        "Serial Errors",
                        &format!("{}", errs),
                        Some("Timeouts / port errors"),
                    );
                });
            }

            if let Some(ds) = ppk2_dataset {
                ui.add_space(10.0);
                card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!("Attached PPK2 Power Run: {}", ds.name))
                                .size(13.0)
                                .strong()
                                .color(p.text_primary),
                        );
                        provenance_badge(ui, Provenance::ImportedMeasurement);
                        ui.label(
                            RichText::new(format!(
                                "Device: {} @ {:.2}V | Avg {:.2} mA | Peak {:.2} mA | Charge {:.4} mAh",
                                ds.device_name,
                                ds.supply_voltage_v,
                                ds.average_current_ma,
                                ds.max_current_ma,
                                ds.total_charge_mah
                            ))
                            .family(egui::FontFamily::Monospace)
                            .size(11.5)
                            .color(p.text_secondary),
                        );
                    });
                });
            }

            ui.add_space(16.0);

            card(ui, |ui| {
                section_header(
                    ui,
                    "",
                    "Export Datasets & Reports",
                    Some("Writes provenance-tagged CSV, JSON, and Markdown technical reports into ./exports/"),
                );

                ui.horizontal_wrapped(|ui| {
                    let has_rows = if is_simulation_mode {
                        !packets.is_empty()
                    } else {
                        !hardware_logs.is_empty() || !packets.is_empty()
                    };
                    let csv_label = if is_simulation_mode {
                        format!("Export Packets CSV ({} rows)", packets.len())
                    } else {
                        format!(
                            "Export Hardware CSV ({} logs / {} RX)",
                            hardware_logs.len(),
                            packets.len()
                        )
                    };
                    ui.add_enabled_ui(has_rows, |ui| {
                        if secondary_button(ui, csv_label).clicked() {
                            *on_export_csv = true;
                        }
                    });
                    if secondary_button(ui, "Export Session Summary (JSON)").clicked() {
                        *on_export_json = true;
                    }
                    if primary_button(ui, "Export Markdown Report").clicked() {
                        *on_export_markdown = true;
                    }
                });

                if let Some(msg) = export_status {
                    ui.add_space(8.0);
                    ui.label(RichText::new(msg).size(12.0).color(p.accent_green));
                }
            });
        });
    }
}
