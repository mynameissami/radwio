use crate::navigation::NavigationSection;
use crate::theme::Theme;
use crate::widgets::{
    card::{SP_12, SP_16, SP_8},
    hero_stat::SparklineSpec,
    DeviceStatusWidget, HeroStatTile, LivePacketStreamWidget, LossDutyWidget,
    PerformanceMetricsChart, PowerWidget, RecentActivityWidget, TopologyCanvasWidget,
};
use egui::{Color32, Ui};
use egui_extras::{Size, StripBuilder};
use radwio_analytics::{NetworkAnalytics, PacketStats};
use radwio_domain::prelude::*;
use radwio_hardware::{DeviceProfile, HardwareLogEntry, SerialPortInfo, WioE5DeviceInfo};
use radwio_import::PPK2Dataset;
use std::collections::HashMap;

const KPI_HEIGHT_COMPACT: f32 = 82.0;
const KPI_HEIGHT_WITH_SPARK: f32 = 112.0;
const MID_ROW_HEIGHT: f32 = 264.0;
const BOT_ROW_HEIGHT: f32 = 186.0;

struct KpiSpec {
    icon: &'static str,
    label: &'static str,
    value: String,
    value_color: Option<Color32>,
    subtitle: String,
    tooltip: Option<&'static str>,
    spark_data: Vec<f32>,
    spark_color: Color32,
    spark_min: String,
    spark_max: String,
    spark_last: String,
}

pub struct DashboardView;

impl DashboardView {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        topology: &mut NetworkTopology,
        stats: &PacketStats,
        packets: &[Packet],
        events: &[SimulationEventRecord],
        active_transmissions: &HashMap<PacketId, Packet>,
        virtual_time_ms: u64,
        _is_running: bool,
        is_hardware_connected: bool,
        secondary_hardware_connected: bool,
        is_simulation_mode: bool,
        regional_band: RegionalBand,
        enforce_duty_cycle: bool,
        device_profile: DeviceProfile,
        serial_port: &mut String,
        discovered_ports: &[SerialPortInfo],
        device_info: &WioE5DeviceInfo,
        secondary_device_info: &WioE5DeviceInfo,
        hardware_logs: &[HardwareLogEntry],
        secondary_hardware_logs: &[HardwareLogEntry],
        hardware_error: Option<&str>,
        ppk2_dataset: Option<&PPK2Dataset>,
        metrics_time_range: &mut usize,
        nav_target: &mut NavigationSection,
        _on_run_toggle: &mut bool,
        _on_stop: &mut bool,
        _on_reset: &mut bool,
        _on_add_node: &mut bool,
        _on_remove_node: &mut bool,
        _on_configure: &mut bool,
        _on_export: &mut bool,
        on_hw_connect_toggle: &mut bool,
        on_hw_refresh_ports: &mut bool,
        on_hw_query_info: &mut bool,
    ) {
        let p = Theme::p();
        let data_source = if is_simulation_mode {
            DataSource::Simulation
        } else {
            DataSource::Hardware
        };
        let analytics =
            NetworkAnalytics::compute(topology, packets, events, virtual_time_ms, data_source);

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(SP_8);

                // ── ROW 1: 6 Balanced KPI Cards (zero empty slots, real sparklines only) ──
                let mut kpis: Vec<KpiSpec> = Vec::with_capacity(6);
                if is_simulation_mode {
                    let active_nodes = topology
                        .nodes
                        .values()
                        .filter(|n| n.status == NodeStatus::Active)
                        .count();
                    kpis.push(KpiSpec {
                        icon: "mesh",
                        label: "Nodes",
                        value: format!("{}", topology.nodes.len()),
                        value_color: None,
                        subtitle: format!("{active_nodes} active"),
                        tooltip: Some("Total virtual nodes in active simulation topology"),
                        spark_data: Vec::new(),
                        spark_color: p.series[0],
                        spark_min: String::new(),
                        spark_max: String::new(),
                        spark_last: String::new(),
                    });

                    kpis.push(KpiSpec {
                        icon: "send",
                        label: "Packets Sent",
                        value: format!("{}", stats.total_transmitted),
                        value_color: None,
                        subtitle: format!("{} in flight", active_transmissions.len()),
                        tooltip: Some("Cumulative transmitted simulation packets"),
                        spark_data: Vec::new(),
                        spark_color: p.series[0],
                        spark_min: String::new(),
                        spark_max: String::new(),
                        spark_last: String::new(),
                    });

                    // Loss count lives exclusively in the Loss & Duty Cycle card.
                    let rx_sub = if stats.total_transmitted > 0 {
                        format!("of {} sent", stats.total_transmitted)
                    } else {
                        "Awaiting RX".to_string()
                    };
                    kpis.push(KpiSpec {
                        icon: "check",
                        label: "Packets Received",
                        value: format!("{}", stats.total_received),
                        value_color: None,
                        subtitle: rx_sub,
                        tooltip: Some("Delivered packets; see Loss & Duty Cycle for loss causes"),
                        spark_data: Vec::new(),
                        spark_color: p.ok,
                        spark_min: String::new(),
                        spark_max: String::new(),
                        spark_last: String::new(),
                    });

                    // Explicit PDR thresholds: Good >= 90%, Warn 75-89.9%, Poor < 75%
                    let (pdr_val, pdr_col) = if stats.total_transmitted > 0 {
                        let pct = stats.delivery_ratio * 100.0;
                        let col = if pct >= 90.0 {
                            p.ok
                        } else if pct >= 75.0 {
                            p.warn
                        } else {
                            p.danger
                        };
                        (format!("{pct:.1}%"), Some(col))
                    } else {
                        ("—".to_string(), None)
                    };
                    let (pdr_series, pdr_min, pdr_max, pdr_last) = Self::pdr_series(packets);
                    kpis.push(KpiSpec {
                        icon: "shield",
                        label: "Delivery Ratio",
                        value: pdr_val,
                        value_color: pdr_col,
                        subtitle: format!("Air time: {:.1} ms", stats.total_airtime_ms),
                        tooltip: Some("PDR thresholds: Good ≥ 90% · Warn 75–89.9% · Poor < 75%"),
                        spark_data: pdr_series,
                        spark_color: p.series[0],
                        spark_min: pdr_min,
                        spark_max: pdr_max,
                        spark_last: pdr_last,
                    });

                    let lat_val = if stats.total_received > 0 {
                        format!("{:.1} ms", stats.average_latency_ms)
                    } else {
                        "—".to_string()
                    };
                    let lat_sub = if stats.total_received > 0 {
                        format!(
                            "Range: {:.0}–{:.0} ms",
                            stats.min_latency_ms, stats.max_latency_ms
                        )
                    } else {
                        "No RX yet".to_string()
                    };
                    let (lat_series, lat_min, lat_max, lat_last) = Self::latency_series(packets);
                    kpis.push(KpiSpec {
                        icon: "clock",
                        label: "Avg Latency",
                        value: lat_val,
                        value_color: None,
                        subtitle: lat_sub,
                        tooltip: Some("End-to-end delivery latency across received packets"),
                        spark_data: lat_series,
                        spark_color: p.series[1],
                        spark_min: lat_min,
                        spark_max: lat_max,
                        spark_last: lat_last,
                    });

                    // Peak node & cap live exclusively in the Loss & Duty Cycle card.
                    let peak_dc = analytics
                        .per_node
                        .iter()
                        .map(|n| n.duty_cycle_pct)
                        .fold(0.0_f64, f64::max);
                    let cap_pct = regional_band.duty_cycle_limit().map(|f| f * 100.0);
                    let dc_color = match cap_pct {
                        Some(cap) if peak_dc >= cap => Some(p.danger),
                        Some(cap) if peak_dc >= cap * 0.75 => Some(p.warn),
                        _ if virtual_time_ms > 0 => Some(p.ok),
                        _ => None,
                    };
                    kpis.push(KpiSpec {
                        icon: "gauge",
                        label: "Duty Cycle",
                        value: if virtual_time_ms > 0 {
                            format!("{peak_dc:.2}%")
                        } else {
                            "—".to_string()
                        },
                        value_color: dc_color,
                        subtitle: "Highest node airtime".to_string(),
                        tooltip: Some(
                            "Highest node airtime duty cycle; see Loss & Duty Cycle for cap & peak node",
                        ),
                        spark_data: Vec::new(),
                        spark_color: p.series[2],
                        spark_min: String::new(),
                        spark_max: String::new(),
                        spark_last: String::new(),
                    });
                } else {
                    let all_hw_logs = hardware_logs.iter().chain(secondary_hardware_logs.iter());
                    let tx_cmds = all_hw_logs.clone().filter(|l| l.direction == "TX").count();
                    let rx_resps = all_hw_logs.clone().filter(|l| l.direction == "RX").count();
                    let err_count = all_hw_logs.filter(|l| l.direction == "ERR").count();
                    let active_hw_nodes = usize::from(is_hardware_connected)
                        + usize::from(secondary_hardware_connected);

                    kpis.push(KpiSpec {
                        icon: "plug",
                        label: "Serial Ports",
                        value: format!("{}", discovered_ports.len()),
                        value_color: None,
                        subtitle: format!("{active_hw_nodes} connected"),
                        tooltip: Some("Discovered USB/UART serial ports on host OS"),
                        spark_data: Vec::new(),
                        spark_color: p.series[0],
                        spark_min: String::new(),
                        spark_max: String::new(),
                        spark_last: String::new(),
                    });
                    kpis.push(KpiSpec {
                        icon: "send",
                        label: "AT Commands",
                        value: format!("{tx_cmds}"),
                        value_color: None,
                        subtitle: "Host TX".to_string(),
                        tooltip: Some("Total AT commands sent to connected radios"),
                        spark_data: Vec::new(),
                        spark_color: p.series[0],
                        spark_min: String::new(),
                        spark_max: String::new(),
                        spark_last: String::new(),
                    });
                    kpis.push(KpiSpec {
                        icon: "check",
                        label: "RX Responses",
                        value: format!("{rx_resps}"),
                        value_color: None,
                        subtitle: format!("{err_count} errors"),
                        tooltip: Some("Parsed UART responses from hardware"),
                        spark_data: Vec::new(),
                        spark_color: p.ok,
                        spark_min: String::new(),
                        spark_max: String::new(),
                        spark_last: String::new(),
                    });
                    kpis.push(KpiSpec {
                        icon: "chip",
                        label: "Firmware",
                        value: device_info.firmware.as_deref().unwrap_or("—").to_string(),
                        value_color: None,
                        subtitle: device_info
                            .dev_addr
                            .as_deref()
                            .unwrap_or("Unqueried")
                            .to_string(),
                        tooltip: Some("Reported firmware version from AT+VER"),
                        spark_data: Vec::new(),
                        spark_color: p.series[3],
                        spark_min: String::new(),
                        spark_max: String::new(),
                        spark_last: String::new(),
                    });
                    kpis.push(KpiSpec {
                        icon: "loss",
                        label: "RF Errors",
                        value: format!("{err_count}"),
                        value_color: if err_count > 0 { Some(p.danger) } else { None },
                        subtitle: "Serial / AT ERR".to_string(),
                        tooltip: Some("Count of ERR log entries across connected nodes"),
                        spark_data: Vec::new(),
                        spark_color: p.danger,
                        spark_min: String::new(),
                        spark_max: String::new(),
                        spark_last: String::new(),
                    });
                    let (avg_curr, curr_sub, wave, wmin, wmax, wlast) = match ppk2_dataset {
                        Some(ds) => {
                            let w = ds.normalized_waveform(16);
                            let last = ds
                                .samples
                                .last()
                                .map(|s| s.current_ma as f32)
                                .unwrap_or(ds.average_current_ma as f32);
                            (
                                format!("{:.2} mA", ds.average_current_ma),
                                format!("{} samples", ds.sample_count),
                                w,
                                format!("{:.1}", ds.min_current_ma),
                                format!("{:.1}", ds.max_current_ma),
                                format!("{last:.1} mA"),
                            )
                        }
                        None => (
                            "—".to_string(),
                            "No PPK2 CSV".to_string(),
                            Vec::new(),
                            String::new(),
                            String::new(),
                            String::new(),
                        ),
                    };
                    kpis.push(KpiSpec {
                        icon: "bolt",
                        label: "PPK2 Current",
                        value: avg_curr,
                        value_color: None,
                        subtitle: curr_sub,
                        tooltip: Some("Imported Nordic PPK2 average current draw"),
                        spark_data: wave,
                        spark_color: p.series[1],
                        spark_min: wmin,
                        spark_max: wmax,
                        spark_last: wlast,
                    });
                }

                // Shared responsive column count across ALL dashboard rows so edges align cleanly.
                let avail_w = ui.available_width().max(1.0);
                let cols = if avail_w >= 960.0 {
                    3usize
                } else if avail_w >= 540.0 {
                    2usize
                } else {
                    1usize
                };

                Self::render_kpi_grid(ui, &kpis, cols);

                ui.add_space(SP_12);

                // ── ROW 2: Topology Preview | Stacked Performance Plots | Loss & Duty (Sim) or Device Status (HW) ──
                let mut render_row2_card = |ui: &mut Ui, panel: usize| match panel {
                    0 => {
                        let mut on_topo_expand = false;
                        TopologyCanvasWidget::show(
                            ui,
                            topology,
                            active_transmissions,
                            virtual_time_ms,
                            is_simulation_mode,
                            is_hardware_connected,
                            secondary_hardware_connected,
                            device_info,
                            secondary_device_info,
                            discovered_ports,
                            MID_ROW_HEIGHT,
                            &mut on_topo_expand,
                        );
                        if on_topo_expand {
                            *nav_target = NavigationSection::Topology;
                        }
                    }
                    1 => {
                        PerformanceMetricsChart::show(
                            ui,
                            metrics_time_range,
                            is_simulation_mode,
                            packets,
                            virtual_time_ms,
                            hardware_logs,
                            MID_ROW_HEIGHT,
                        );
                    }
                    _ => {
                        if is_simulation_mode {
                            LossDutyWidget::show(
                                ui,
                                &analytics,
                                regional_band,
                                enforce_duty_cycle,
                                MID_ROW_HEIGHT,
                            );
                        } else {
                            DeviceStatusWidget::show(
                                ui,
                                is_hardware_connected,
                                secondary_hardware_connected,
                                device_profile,
                                serial_port,
                                discovered_ports,
                                device_info,
                                hardware_error,
                                MID_ROW_HEIGHT,
                                on_hw_connect_toggle,
                                on_hw_refresh_ports,
                                on_hw_query_info,
                            );
                        }
                    }
                };

                Self::render_card_row(ui, [0, 1, 2], cols, MID_ROW_HEIGHT, &mut render_row2_card);

                ui.add_space(SP_12);

                // ── ROW 3: Live Packet Stream | Recent Activity | Power Analysis (exact same 3-col grid) ──
                let mut render_row3_card = |ui: &mut Ui, panel: usize| match panel {
                    0 => {
                        let mut on_view_all = false;
                        LivePacketStreamWidget::show(
                            ui,
                            is_simulation_mode,
                            packets,
                            hardware_logs,
                            BOT_ROW_HEIGHT,
                            &mut on_view_all,
                        );
                        if on_view_all {
                            *nav_target = if is_simulation_mode {
                                NavigationSection::PacketAnalyzer
                            } else {
                                NavigationSection::Hardware
                            };
                        }
                    }
                    1 => {
                        RecentActivityWidget::show(
                            ui,
                            is_simulation_mode,
                            events,
                            hardware_logs,
                            BOT_ROW_HEIGHT,
                        );
                    }
                    _ => {
                        let mut on_power_details = false;
                        PowerWidget::show(
                            ui,
                            ppk2_dataset,
                            BOT_ROW_HEIGHT,
                            &mut on_power_details,
                        );
                        if on_power_details {
                            *nav_target = NavigationSection::PowerAnalysis;
                        }
                    }
                };

                Self::render_card_row(ui, [0, 1, 2], cols, BOT_ROW_HEIGHT, &mut render_row3_card);

                ui.add_space(SP_16);
            });
    }

    /// Renders 3 equal-width dashboard cards using `StripBuilder` so column widths derive
    /// purely from available width with uniform `SP_12` gaps and matching row height.
    fn render_card_row(
        ui: &mut Ui,
        panels: [usize; 3],
        cols: usize,
        row_height: f32,
        mut render_card: impl FnMut(&mut Ui, usize),
    ) {
        let chunks: Vec<&[usize]> = panels.chunks(cols.max(1)).collect();
        let last_idx = chunks.len().saturating_sub(1);
        for (row_idx, chunk) in chunks.into_iter().enumerate() {
            let n = chunk.len();
            let avail_w = ui.available_width().max(1.0);
            ui.push_id(("dash_card_row", row_height.to_bits(), row_idx), |ui| {
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(avail_w, row_height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_min_height(row_height);
                        let mut sb = StripBuilder::new(ui).clip(false);
                        for i in 0..n {
                            if i > 0 {
                                sb = sb.size(Size::exact(SP_12));
                            }
                            sb = sb.size(Size::remainder());
                        }
                        sb.horizontal(|mut strip| {
                            for (i, &panel) in chunk.iter().enumerate() {
                                if i > 0 {
                                    strip.empty();
                                }
                                strip.cell(|ui| {
                                    render_card(ui, panel);
                                });
                            }
                        });
                    },
                );
            });
            if row_idx < last_idx {
                ui.add_space(SP_12);
            }
        }
    }

    fn render_kpi_grid(ui: &mut Ui, specs: &[KpiSpec], cols: usize) {
        let cols = cols.max(1).min(specs.len().max(1));
        let has_any_spark = specs.iter().any(|s| s.spark_data.len() >= 2);
        let row_h = if has_any_spark {
            KPI_HEIGHT_WITH_SPARK
        } else {
            KPI_HEIGHT_COMPACT
        };

        let chunks: Vec<&[KpiSpec]> = specs.chunks(cols).collect();
        let last = chunks.len().saturating_sub(1);
        for (idx, chunk) in chunks.into_iter().enumerate() {
            let n = chunk.len();
            let avail_w = ui.available_width().max(1.0);
            ui.push_id(("kpi_strip", idx), |ui| {
                ui.allocate_ui_with_layout(
                    egui::Vec2::new(avail_w, row_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_min_height(row_h);
                        let mut sb = StripBuilder::new(ui).clip(false);
                        for i in 0..n {
                            if i > 0 {
                                sb = sb.size(Size::exact(SP_12));
                            }
                            sb = sb.size(Size::remainder());
                        }
                        sb.horizontal(|mut strip| {
                            for (i, spec) in chunk.iter().enumerate() {
                                if i > 0 {
                                    strip.empty();
                                }
                                strip.cell(|ui| {
                                    let spark = if spec.spark_data.len() >= 2 {
                                        Some(SparklineSpec {
                                            data: &spec.spark_data,
                                            color: spec.spark_color,
                                            min_label: spec.spark_min.clone(),
                                            max_label: spec.spark_max.clone(),
                                            last_label: spec.spark_last.clone(),
                                        })
                                    } else {
                                        None
                                    };
                                    HeroStatTile::show(
                                        ui,
                                        spec.icon,
                                        spec.label,
                                        &spec.value,
                                        spec.value_color,
                                        &spec.subtitle,
                                        spec.tooltip,
                                        row_h,
                                        spark,
                                    );
                                });
                            }
                        });
                    },
                );
            });
            if idx < last {
                ui.add_space(SP_12);
            }
        }
    }

    fn pdr_series(packets: &[Packet]) -> (Vec<f32>, String, String, String) {
        if packets.len() < 4 {
            return (Vec::new(), String::new(), String::new(), String::new());
        }
        let bins = 8usize;
        let chunk = (packets.len() / bins).max(1);
        let mut vals = Vec::with_capacity(bins);
        for grp in packets.chunks(chunk).take(bins) {
            let rx = grp
                .iter()
                .filter(|pk| pk.status == PacketStatus::Delivered)
                .count();
            vals.push((rx as f32 / grp.len().max(1) as f32) * 100.0);
        }
        if vals.len() < 2 {
            return (Vec::new(), String::new(), String::new(), String::new());
        }
        let min_v = vals.iter().copied().fold(f32::INFINITY, f32::min);
        let max_v = vals.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        if (max_v - min_v).abs() < 0.05 {
            // Avoid meaningless flat sparklines
            return (Vec::new(), String::new(), String::new(), String::new());
        }
        let last_v = vals.last().copied().unwrap_or(0.0);
        (
            vals,
            format!("{min_v:.0}%"),
            format!("{max_v:.0}%"),
            format!("{last_v:.0}%"),
        )
    }

    fn latency_series(packets: &[Packet]) -> (Vec<f32>, String, String, String) {
        let lats: Vec<f32> = packets
            .iter()
            .filter_map(|pk| {
                if pk.status == PacketStatus::Delivered {
                    pk.transmission_start_ms
                        .zip(pk.completed_at_ms)
                        .map(|(s, e)| e.saturating_sub(s) as f32)
                } else {
                    None
                }
            })
            .collect();
        if lats.len() < 2 {
            return (Vec::new(), String::new(), String::new(), String::new());
        }
        let slice = &lats[lats.len().saturating_sub(12)..];
        let min_v = slice.iter().copied().fold(f32::INFINITY, f32::min);
        let max_v = slice.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        if (max_v - min_v).abs() < 0.05 {
            return (Vec::new(), String::new(), String::new(), String::new());
        }
        let last_v = slice.last().copied().unwrap_or(0.0);
        (
            slice.to_vec(),
            format!("{min_v:.0}"),
            format!("{max_v:.0}"),
            format!("{last_v:.0} ms"),
        )
    }
}
