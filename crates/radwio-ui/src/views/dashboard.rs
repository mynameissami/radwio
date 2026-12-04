use crate::icons::Icons;
use crate::navigation::NavigationSection;
use crate::theme::Theme;
use crate::widgets::{
    provenance_badge, status_pill, DeviceStatusWidget, HeroStatTile, LivePacketStreamWidget,
    PerformanceMetricsChart, PowerWidget, Provenance, QuickControlsGrid, RecentActivityWidget,
    Status, TopologyCanvasWidget,
};
use egui::{
    Align, Color32, CursorIcon, Frame, Layout, Margin, Pos2, RichText, Sense, Stroke, Ui, Vec2,
};
use radwio_analytics::PacketStats;
use radwio_domain::prelude::*;
use radwio_hardware::{DeviceProfile, HardwareLogEntry, SerialPortInfo, WioE5DeviceInfo};
use radwio_import::PPK2Dataset;
use std::collections::HashMap;

/// Spec for a single dashboard hero stat tile, decoupled from layout so cards
/// can be arranged responsively without overflowing the viewport.
struct HeroCardSpec {
    icon: &'static str,
    label: &'static str,
    value: String,
    delta: String,
    delta_dir: Option<bool>,
    color: Color32,
    spark: Vec<f32>,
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
        is_running: bool,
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
        on_run_toggle: &mut bool,
        on_stop: &mut bool,
        on_reset: &mut bool,
        on_add_node: &mut bool,
        on_remove_node: &mut bool,
        on_configure: &mut bool,
        on_export: &mut bool,
        on_hw_connect_toggle: &mut bool,
        on_hw_refresh_ports: &mut bool,
        on_hw_query_info: &mut bool,
    ) {
        let p = Theme::p();

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(6.0);

                // ── ROW 1: Hero Banner Card (monochrome badge, proper LTR button layout) ──
                Frame::new()
                    .fill(p.bg_card)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(10)
                    .inner_margin(Margin::symmetric(14, 12))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            ui.spacing_mut().item_spacing.y = 8.0;

                            Frame::new()
                                .fill(p.bg_raised)
                                .stroke(Stroke::new(1.0, p.border))
                                .corner_radius(10)
                                .inner_margin(Margin::same(8))
                                .show(ui, |ui| {
                                    Icons::show_icon_box(
                                        ui,
                                        "antenna",
                                        22.0,
                                        p.text_primary,
                                        Color32::TRANSPARENT,
                                        0,
                                    );
                                });

                            ui.vertical(|ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new("radwio")
                                            .size(20.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.add_space(6.0);
                                    provenance_badge(
                                        ui,
                                        if is_simulation_mode {
                                            Provenance::Simulation
                                        } else {
                                            Provenance::Hardware
                                        },
                                    );
                                    if is_simulation_mode {
                                        let band_text = if enforce_duty_cycle {
                                            format!("{} · DC Enforced", regional_band.label())
                                        } else {
                                            regional_band.label().to_string()
                                        };
                                        status_pill(
                                            ui,
                                            &band_text,
                                            if enforce_duty_cycle {
                                                Status::Ok
                                            } else {
                                                Status::Neutral
                                            },
                                        );
                                    } else {
                                        status_pill(ui, device_profile.label(), Status::Accent);
                                        if discovered_ports.len() >= 2 {
                                            status_pill(
                                                ui,
                                                &format!("{} Wio-E5 Nodes", discovered_ports.len()),
                                                Status::Ok,
                                            );
                                        }
                                    }
                                });
                                ui.label(
                                    RichText::new(if is_simulation_mode {
                                        "Software-Defined LoRa Network Simulator (Discrete-Event Engine)"
                                    } else {
                                        "Physical Wio-E5 Hardware Telemetry & PPK2 Power Workbench"
                                    })
                                    .size(11.5)
                                    .color(p.text_secondary),
                                );
                            });

                            // CTA wraps to next line on narrow widths instead of overflowing.
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                if is_simulation_mode {
                                    let (btn_icon, run_text) = if is_running {
                                        ("pause", "Pause Simulation")
                                    } else {
                                        ("play", "Run Simulation")
                                    };
                                    if Self::hero_cta_button(ui, btn_icon, run_text, true) {
                                        *on_run_toggle = true;
                                    }
                                } else {
                                    let can_conn =
                                        is_hardware_connected || !serial_port.trim().is_empty();
                                    let btn_text = if is_hardware_connected {
                                        "Disconnect Hardware"
                                    } else {
                                        "Connect Wio-E5"
                                    };
                                    if Self::hero_cta_button(ui, "plug", btn_text, can_conn) {
                                        *on_hw_connect_toggle = true;
                                    }
                                }
                            });
                        });
                    });

                ui.add_space(8.0);

                // ── ROW 2: 5 Hero Stat Cards (responsive exact-fit columns — no horizontal overflow) ──
                let mut hero_specs: Vec<HeroCardSpec> = Vec::with_capacity(5);
                if is_simulation_mode {
                    let active_nodes = topology
                        .nodes
                        .values()
                        .filter(|n| n.status == NodeStatus::Active)
                        .count();
                    let node_spark = vec![0.4_f32; topology.nodes.len().max(2)];
                    hero_specs.push(HeroCardSpec {
                        icon: "mesh",
                        label: "Nodes",
                        value: format!("{}", topology.nodes.len()),
                        delta: format!("{} active", active_nodes),
                        delta_dir: None,
                        color: p.accent,
                        spark: node_spark,
                    });

                    let tx_spark = Self::packet_sparkline(packets, false);
                    hero_specs.push(HeroCardSpec {
                        icon: "send",
                        label: "Packets Sent",
                        value: format!("{}", stats.total_transmitted),
                        delta: format!("{} in flight", active_transmissions.len()),
                        delta_dir: None,
                        color: p.accent_blue,
                        spark: tx_spark,
                    });

                    let rx_spark = Self::packet_sparkline(packets, true);
                    hero_specs.push(HeroCardSpec {
                        icon: "check",
                        label: "Packets Received",
                        value: format!("{}", stats.total_received),
                        delta: format!("{} lost", stats.total_lost + stats.total_collided),
                        delta_dir: None,
                        color: p.accent_green,
                        spark: rx_spark.clone(),
                    });

                    let pdr_val = if stats.total_transmitted > 0 {
                        format!("{:.1}%", stats.delivery_ratio * 100.0)
                    } else {
                        "—".to_string()
                    };
                    let pdr_dir = if stats.total_transmitted > 0 {
                        Some(stats.delivery_ratio >= 0.8)
                    } else {
                        None
                    };
                    hero_specs.push(HeroCardSpec {
                        icon: "shield",
                        label: "Delivery Ratio",
                        value: pdr_val,
                        delta: format!("{:.1}ms air", stats.total_airtime_ms),
                        delta_dir: pdr_dir,
                        color: p.accent_green,
                        spark: rx_spark,
                    });

                    let lat_val = if stats.total_received > 0 {
                        format!("{:.1} ms", stats.average_latency_ms)
                    } else {
                        "—".to_string()
                    };
                    let lat_sub = if stats.total_received > 0 {
                        format!(
                            "{:.0}-{:.0}ms",
                            stats.min_latency_ms, stats.max_latency_ms
                        )
                    } else {
                        "No RX yet".to_string()
                    };
                    let lat_spark = Self::latency_sparkline(packets);
                    hero_specs.push(HeroCardSpec {
                        icon: "clock",
                        label: "Avg Latency",
                        value: lat_val,
                        delta: lat_sub,
                        delta_dir: None,
                        color: p.accent_purple,
                        spark: lat_spark,
                    });
                } else {
                    let all_hw_logs = hardware_logs.iter().chain(secondary_hardware_logs.iter());
                    let tx_cmds = all_hw_logs
                        .clone()
                        .filter(|l| l.direction == "TX")
                        .count();
                    let rx_resps = all_hw_logs
                        .clone()
                        .filter(|l| l.direction == "RX")
                        .count();
                    let err_count = all_hw_logs.filter(|l| l.direction == "ERR").count();
                    let active_hw_nodes = usize::from(is_hardware_connected)
                        + usize::from(secondary_hardware_connected);
                    let active_hw_label = format!("{} active", active_hw_nodes);

                    hero_specs.push(HeroCardSpec {
                        icon: "plug",
                        label: "Serial Ports",
                        value: format!("{}", discovered_ports.len()),
                        delta: active_hw_label,
                        delta_dir: None,
                        color: p.accent_green,
                        spark: if discovered_ports.is_empty() {
                            Vec::new()
                        } else {
                            vec![0.4, 0.8]
                        },
                    });

                    hero_specs.push(HeroCardSpec {
                        icon: "send",
                        label: "AT Commands",
                        value: format!("{}", tx_cmds),
                        delta: "host TX".to_string(),
                        delta_dir: None,
                        color: p.accent_blue,
                        spark: if tx_cmds == 0 {
                            Vec::new()
                        } else {
                            vec![0.3, 0.7]
                        },
                    });

                    hero_specs.push(HeroCardSpec {
                        icon: "check",
                        label: "Parsed Responses",
                        value: format!("{}", rx_resps),
                        delta: format!("{} errors", err_count),
                        delta_dir: None,
                        color: p.accent,
                        spark: if rx_resps == 0 {
                            Vec::new()
                        } else {
                            vec![0.4, 0.9]
                        },
                    });

                    let fw = device_info.firmware.as_deref().unwrap_or("—");
                    let addr_sub = device_info.dev_addr.as_deref().unwrap_or("Unqueried");
                    hero_specs.push(HeroCardSpec {
                        icon: "chip",
                        label: "Wio-E5 Firmware",
                        value: fw.to_string(),
                        delta: addr_sub.to_string(),
                        delta_dir: None,
                        color: p.accent_purple,
                        spark: if device_info.firmware.is_some() {
                            vec![0.6, 0.6]
                        } else {
                            Vec::new()
                        },
                    });

                    let avg_curr = match ppk2_dataset {
                        Some(ds) => format!("{:.2} mA", ds.average_current_ma),
                        None => "—".to_string(),
                    };
                    let curr_sub = match ppk2_dataset {
                        Some(ds) => format!("{} samples", ds.sample_count),
                        None => "No PPK2".to_string(),
                    };
                    let ppk_spark = match ppk2_dataset {
                        Some(ds) => ds.normalized_waveform(12),
                        None => Vec::new(),
                    };
                    hero_specs.push(HeroCardSpec {
                        icon: "bolt",
                        label: "PPK2 Avg Current",
                        value: avg_curr,
                        delta: curr_sub,
                        delta_dir: None,
                        color: p.accent_orange,
                        spark: ppk_spark,
                    });
                }

                Self::render_hero_cards(ui, &hero_specs);

                ui.add_space(8.0);

                // ── ROW 3: Middle Section (responsive, no hardcoded card heights) ──
                let avail_w = ui.available_width().max(1.0);
                let cols = if avail_w >= 1100.0 {
                    3usize
                } else if avail_w >= 700.0 {
                    2usize
                } else {
                    1usize
                };

                let row3_panels: Vec<usize> = (0..3).collect();
                for (row_idx, chunk) in row3_panels.chunks(cols).enumerate() {
                    ui.columns(chunk.len(), |uis| {
                        for (i, &panel) in chunk.iter().enumerate() {
                            let ui = &mut uis[i];
                            match panel {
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
                                    );
                                }
                                _ => {
                                    DeviceStatusWidget::show(
                                        ui,
                                        is_hardware_connected,
                                        secondary_hardware_connected,
                                        device_profile,
                                        serial_port,
                                        discovered_ports,
                                        device_info,
                                        hardware_error,
                                        on_hw_connect_toggle,
                                        on_hw_refresh_ports,
                                        on_hw_query_info,
                                    );
                                }
                            }
                        }
                    });
                    if row_idx + 1 < row3_panels.chunks(cols).len() {
                        ui.add_space(8.0);
                    }
                }

                ui.add_space(8.0);

                // ── ROW 4: Bottom Section (responsive, natural card heights) ──
                let row4_panels: Vec<usize> = (0..3).collect();
                let row4_chunks: Vec<_> = row4_panels.chunks(cols).collect();
                for (row_idx, chunk) in row4_chunks.iter().enumerate() {
                    ui.columns(chunk.len(), |uis| {
                        for (i, &panel) in chunk.iter().enumerate() {
                            let ui = &mut uis[i];
                            match panel {
                                0 => {
                                    let mut on_view_all = false;
                                    LivePacketStreamWidget::show(
                                        ui,
                                        is_simulation_mode,
                                        packets,
                                        hardware_logs,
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
                                    let mut on_primary = false;
                                    let mut on_sec1 = false;
                                    let mut on_sec2 = false;
                                    let mut on_tile4 = false;
                                    let mut on_tile5 = false;
                                    let mut on_tile6 = false;

                                    QuickControlsGrid::show(
                                        ui,
                                        is_simulation_mode,
                                        is_running,
                                        !packets.is_empty() || virtual_time_ms > 0,
                                        is_hardware_connected,
                                        !serial_port.trim().is_empty(),
                                        &mut on_primary,
                                        &mut on_sec1,
                                        &mut on_sec2,
                                        &mut on_tile4,
                                        &mut on_tile5,
                                        &mut on_tile6,
                                        on_export,
                                    );

                                    if is_simulation_mode {
                                        if on_primary {
                                            *on_run_toggle = true;
                                        }
                                        if on_sec1 {
                                            *on_stop = true;
                                        }
                                        if on_sec2 {
                                            *on_reset = true;
                                        }
                                        if on_tile4 {
                                            *on_add_node = true;
                                        }
                                        if on_tile5 {
                                            *on_remove_node = true;
                                        }
                                        if on_tile6 {
                                            *on_configure = true;
                                        }
                                    } else {
                                        if on_primary {
                                            *on_hw_connect_toggle = true;
                                        }
                                        if on_sec1 {
                                            *on_hw_refresh_ports = true;
                                        }
                                        if on_sec2 {
                                            *on_hw_query_info = true;
                                        }
                                        if on_tile4 {
                                            *nav_target = NavigationSection::Hardware;
                                        }
                                        if on_tile5 {
                                            *nav_target = NavigationSection::PowerAnalysis;
                                        }
                                    }
                                }
                                _ => {
                                    RecentActivityWidget::show(
                                        ui,
                                        is_simulation_mode,
                                        events,
                                        hardware_logs,
                                    );
                                    ui.add_space(8.0);
                                    let mut on_power_details = false;
                                    PowerWidget::show(ui, ppk2_dataset, &mut on_power_details);
                                    if on_power_details {
                                        *nav_target = NavigationSection::PowerAnalysis;
                                    }
                                }
                            }
                        }
                    });
                    if row_idx + 1 < row4_chunks.len() {
                        ui.add_space(8.0);
                    }
                }

                ui.add_space(12.0);
            });
    }

    fn hero_cta_button(ui: &mut Ui, icon: &str, label: &str, enabled: bool) -> bool {
        let p = Theme::p();
        let size = Vec2::new(164.0, 34.0);
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, mut resp) = ui.allocate_exact_size(size, sense);
        if enabled {
            resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        }

        let (bg, border, fg) = if !enabled {
            (
                p.bg_raised,
                Stroke::new(1.0, p.border_subtle),
                p.text_disabled,
            )
        } else if resp.is_pointer_button_down_on() {
            (
                p.cta_pressed_bg,
                Stroke::new(1.0, p.text_primary),
                p.bg_base,
            )
        } else if resp.hovered() {
            (p.cta_hover_bg, Stroke::new(1.0, p.cta_hover_bg), p.bg_base)
        } else {
            (p.text_primary, Stroke::new(1.0, p.text_primary), p.bg_base)
        };

        let painter = ui.painter();
        painter.rect_filled(rect, 7.0, bg);
        painter.rect_stroke(rect, 7.0, border, egui::StrokeKind::Outside);

        let icon_center = Pos2::new(rect.left() + 20.0, rect.center().y);
        match icon {
            "play" => Icons::draw_play(painter, icon_center, 14.0, fg),
            "pause" => Icons::draw_pause(painter, icon_center, 14.0, fg),
            "plug" => Icons::draw_plug(painter, icon_center, 14.0, fg),
            _ => {}
        }
        painter.text(
            Pos2::new(rect.left() + 34.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(12.5),
            fg,
        );

        enabled && resp.clicked()
    }

    /// Renders the hero stat cards in a responsive grid.
    ///
    /// On wide viewports (>= 950px) the 5 cards fit exactly in one row using
    /// explicit column widths so the 5th card never spills past the right edge.
    /// On narrower viewports the cards wrap into a clean 3 + 2 two-row grid.
    fn render_hero_cards(ui: &mut Ui, specs: &[HeroCardSpec]) {
        let avail_w = ui.available_width().max(1.0);

        // Responsive columns: keep cards readable, avoid cramming/squishing.
        let cols = if avail_w >= 1200.0 {
            5usize
        } else if avail_w >= 900.0 {
            3usize
        } else if avail_w >= 560.0 {
            2usize
        } else {
            1usize
        };
        let cols = cols.min(specs.len().max(1));

        let chunks: Vec<&[HeroCardSpec]> = specs.chunks(cols).collect();
        let last = chunks.len().saturating_sub(1);
        for (idx, chunk) in chunks.into_iter().enumerate() {
            // Use fixed column count per row so widths stay consistent/aligned.
            ui.columns(cols, |col_uis| {
                for (i, spec) in chunk.iter().enumerate() {
                    HeroStatTile::show(
                        &mut col_uis[i],
                        spec.icon,
                        spec.label,
                        &spec.value,
                        &spec.delta,
                        spec.delta_dir,
                        spec.color,
                        &spec.spark,
                    );
                }
                // Leave remaining columns empty to preserve alignment on partial rows.
            });
            if idx < last {
                ui.add_space(8.0);
            }
        }
    }

    fn packet_sparkline(packets: &[Packet], delivered_only: bool) -> Vec<f32> {
        if packets.is_empty() {
            return vec![0.05; 8];
        }
        let bins = 8usize;
        let chunk = (packets.len() / bins).max(1);
        let mut counts = Vec::with_capacity(bins);
        for grp in packets.chunks(chunk).take(bins) {
            let c = if delivered_only {
                grp.iter()
                    .filter(|p| p.status == PacketStatus::Delivered)
                    .count()
            } else {
                grp.len()
            };
            counts.push(c as f32);
        }
        while counts.len() < 2 {
            counts.insert(0, 0.0);
        }
        let max_v = counts.iter().copied().fold(1.0_f32, f32::max);
        counts.into_iter().map(|v| (v / max_v).max(0.05)).collect()
    }

    fn latency_sparkline(packets: &[Packet]) -> Vec<f32> {
        let lats: Vec<f32> = packets
            .iter()
            .filter_map(|p| {
                if p.status == PacketStatus::Delivered {
                    p.transmission_start_ms
                        .zip(p.completed_at_ms)
                        .map(|(s, e)| e.saturating_sub(s) as f32)
                } else {
                    None
                }
            })
            .collect();
        if lats.len() < 2 {
            return vec![0.05; 8];
        }
        let slice = &lats[lats.len().saturating_sub(12)..];
        let max_v = slice.iter().copied().fold(1.0_f32, f32::max);
        slice.iter().map(|v| (v / max_v).max(0.05)).collect()
    }
}
