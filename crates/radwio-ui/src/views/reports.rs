// ReportsView — mode-aware summary metrics & real CSV / JSON / Markdown dataset exports

use crate::theme::Theme;
use crate::widgets::{
    card, primary_button, provenance_badge, secondary_button, section_header, stat_tile,
    status_pill, Provenance, Status,
};
use egui::{RichText, Ui};
use radwio_analytics::{HilComparison, PacketStats};
use radwio_domain::prelude::RegionalBand;
use radwio_hardware::HardwareLogEntry;

pub struct ReportsView;

fn hil_metric(ui: &mut Ui, label: &str, value: Option<f32>, unit: &str) {
    let p = Theme::p();
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.0).color(p.text_secondary));
        match value {
            Some(v) => {
                ui.label(
                    RichText::new(format!("{:.1} {}", v, unit))
                        .size(12.0)
                        .color(p.text_primary),
                );
            }
            None => {
                ui.label(RichText::new("—").size(12.0).color(p.text_disabled));
            }
        }
    });
}

fn hil_delta(ui: &mut Ui, label: &str, delta: Option<f32>) {
    let p = Theme::p();
    if let Some(d) = delta {
        let delta_color = if d > 0.0 { p.accent } else { p.ok };
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(12.0).color(p.text_secondary));
            ui.label(
                RichText::new(format!("{:.1} dB", d))
                    .size(12.0)
                    .color(delta_color),
            );
        });
    }
}

impl ReportsView {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        is_simulation_mode: bool,
        regional_band: RegionalBand,
        enforce_duty_cycle: bool,
        stats: &PacketStats,
        packets: &[radwio_domain::packet::Packet],
        hardware_packets: &[radwio_domain::packet::Packet],
        hardware_logs: &[HardwareLogEntry],
        ppk2_dataset: Option<&radwio_import::PPK2Dataset>,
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
                if is_simulation_mode {
                    let band_label = if enforce_duty_cycle {
                        format!("{} · DC Enforced", regional_band.label())
                    } else {
                        regional_band.label().to_string()
                    };
                    status_pill(
                        ui,
                        &band_label,
                        if enforce_duty_cycle {
                            Status::Ok
                        } else {
                            Status::Neutral
                        },
                    );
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

                // HIL Comparison: independent simulated vs hardware RSSI/SNR.
                // The two sides are deliberately supplied as separate slices and
                // validated by provenance, so the same packet slice can never be
                // presented as a simulated-vs-hardware comparison.
                if !packets.is_empty() || !hardware_packets.is_empty() {
                    ui.add_space(8.0);
                    card(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("HIL: Sim vs Hardware Comparison")
                                    .size(14.0)
                                    .strong()
                                    .color(p.text_primary),
                            );
                            provenance_badge(ui, Provenance::Inferred);
                        });
                        ui.add_space(4.0);

                        match HilComparison::compute(packets, hardware_packets) {
                            Some(cmp) => {
                                hil_metric(ui, "Sim Avg RSSI:", cmp.sim_avg_rssi_dbm, "dBm");
                                hil_metric(ui, "HW Avg RSSI:", cmp.hw_avg_rssi_dbm, "dBm");
                                hil_metric(ui, "Sim Avg SNR:", cmp.sim_avg_snr_db, "dB");
                                hil_metric(ui, "HW Avg SNR:", cmp.hw_avg_snr_db, "dB");
                                hil_delta(ui, "RSSI Δ (HW-Sim):", cmp.rssi_delta_db);
                                hil_delta(ui, "SNR Δ (HW-Sim):", cmp.snr_delta_db);
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Basis: {} simulated / {} hardware packets",
                                        cmp.sim_packets, cmp.hw_packets
                                    ))
                                    .size(11.0)
                                    .color(p.text_secondary),
                                );
                            }
                            None => {
                                ui.label(
                                    RichText::new(
                                        "Comparison unavailable: requires independent simulated and hardware packets that both carry RSSI/SNR metadata.",
                                    )
                                    .size(12.0)
                                    .color(p.text_disabled),
                                );
                                ui.add_space(2.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Simulation packets: {} | Hardware packets: {}",
                                        packets.len(),
                                        hardware_packets.len()
                                    ))
                                    .size(11.0)
                                    .color(p.text_secondary),
                                );
                            }
                        }
                    });
                }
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
