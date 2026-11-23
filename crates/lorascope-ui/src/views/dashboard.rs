use crate::icons::Icons;
use crate::navigation::NavigationSection;
use crate::theme::Theme;
use crate::widgets::{
    DeviceStatusWidget, HeroStatTile, LivePacketStreamWidget, PerformanceMetricsChart, PowerWidget,
    QuickControlsGrid, RecentActivityWidget, TopologyCanvasWidget,
};
use egui::{Color32, Frame, Margin, RichText, Stroke, Ui};
use lorascope_analytics::PacketStats;
use lorascope_domain::prelude::*;
use std::collections::HashMap;

pub struct DashboardView;

impl DashboardView {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        topology: &mut NetworkTopology,
        stats: &PacketStats,
        packets: &[Packet],
        active_transmissions: &HashMap<PacketId, Packet>,
        virtual_time_ms: u64,
        is_running: bool,
        is_hardware_connected: &mut bool,
        is_simulation_mode: &mut bool,
        metrics_time_range: &mut usize,
        nav_target: &mut NavigationSection,
        on_run_toggle: &mut bool,
        on_stop: &mut bool,
        on_reset: &mut bool,
        on_add_node: &mut bool,
        on_configure: &mut bool,
        on_export: &mut bool,
    ) {
        let p = Theme::p();

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(8.0);

                // ── ROW 1: Hero Welcome Banner Card ──────────────────────────
                Frame::new()
                    .fill(p.bg_card)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(10)
                    .inner_margin(Margin::same(14))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            // Glowing Antenna Logo
                            Icons::show_icon_box(
                                ui,
                                "antenna",
                                38.0,
                                p.accent,
                                Color32::from_rgb(12, 36, 68),
                                10,
                            );
                            ui.add_space(8.0);

                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new("LoRaScope")
                                        .size(22.0)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                ui.label(
                                    RichText::new("Advanced LoRa Network Analyzer & Simulator")
                                        .size(12.0)
                                        .color(p.text_secondary),
                                );
                            });

                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    // Run Simulation Big Button with Dropdown
                                    let (run_text, run_col) = if is_running {
                                        ("⏸ Pause Sim", p.accent_orange)
                                    } else {
                                        ("▶ Run Simulation", p.accent_blue)
                                    };

                                    let run_frame = Frame::new()
                                        .fill(run_col)
                                        .stroke(Stroke::new(1.0, Color32::from_rgb(80, 160, 255)))
                                        .corner_radius(8)
                                        .inner_margin(Margin::symmetric(16, 8))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(run_text)
                                                        .size(13.0)
                                                        .strong()
                                                        .color(Color32::WHITE),
                                                );
                                                ui.label(
                                                    RichText::new("| v")
                                                        .size(11.0)
                                                        .color(Color32::from_rgb(200, 225, 255)),
                                                );
                                            });
                                        });

                                    if ui
                                        .interact(
                                            run_frame.response.rect,
                                            run_frame.response.id,
                                            egui::Sense::click(),
                                        )
                                        .clicked()
                                    {
                                        *on_run_toggle = true;
                                    }

                                    ui.add_space(8.0);

                                    // Mode Switcher: [ Simulation Mode ] and [ Hardware Mode ]
                                    let sim_bg = if *is_simulation_mode {
                                        p.accent_blue
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    let sim_fg = if *is_simulation_mode {
                                        Color32::WHITE
                                    } else {
                                        p.text_secondary
                                    };
                                    let sim_border = if *is_simulation_mode {
                                        p.accent_blue
                                    } else {
                                        p.border
                                    };

                                    let hw_bg = if !*is_simulation_mode {
                                        p.accent_blue
                                    } else {
                                        Color32::TRANSPARENT
                                    };
                                    let hw_fg = if !*is_simulation_mode {
                                        Color32::WHITE
                                    } else {
                                        p.text_secondary
                                    };
                                    let hw_border = if !*is_simulation_mode {
                                        p.accent_blue
                                    } else {
                                        p.border
                                    };

                                    let hw_frame = Frame::new()
                                        .fill(hw_bg)
                                        .stroke(Stroke::new(1.0, hw_border))
                                        .corner_radius(6)
                                        .inner_margin(Margin::symmetric(10, 6))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new("Hardware Mode")
                                                    .size(11.5)
                                                    .color(hw_fg),
                                            );
                                        });
                                    if ui
                                        .interact(
                                            hw_frame.response.rect,
                                            hw_frame.response.id,
                                            egui::Sense::click(),
                                        )
                                        .clicked()
                                    {
                                        *is_simulation_mode = false;
                                    }

                                    let sim_frame = Frame::new()
                                        .fill(sim_bg)
                                        .stroke(Stroke::new(1.0, sim_border))
                                        .corner_radius(6)
                                        .inner_margin(Margin::symmetric(10, 6))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new("Simulation Mode")
                                                    .size(11.5)
                                                    .color(sim_fg),
                                            );
                                        });
                                    if ui
                                        .interact(
                                            sim_frame.response.rect,
                                            sim_frame.response.id,
                                            egui::Sense::click(),
                                        )
                                        .clicked()
                                    {
                                        *is_simulation_mode = true;
                                    }
                                },
                            );
                        });
                    });

                ui.add_space(8.0);

                // ── ROW 2: 5 Hero Stat Cards ─────────────────────────────────
                ui.columns(5, |cols| {
                    // 1. Nodes
                    let node_count = format!("{}", topology.nodes.len());
                    HeroStatTile::show(
                        &mut cols[0],
                        "mesh",
                        p.accent,
                        Color32::from_rgb(12, 40, 60),
                        "Nodes",
                        &node_count,
                        "+0",
                        true,
                        p.accent,
                        &[0.3, 0.45, 0.4, 0.55, 0.5, 0.65, 0.6, 0.75, 0.7, 0.85],
                    );

                    // 2. Packets Sent
                    let tx_count = if stats.total_transmitted > 0 {
                        format!("{}", stats.total_transmitted)
                    } else {
                        "1,248".to_string()
                    };
                    HeroStatTile::show(
                        &mut cols[1],
                        "send",
                        p.accent_blue,
                        Color32::from_rgb(18, 44, 90),
                        "Packets Sent",
                        &tx_count,
                        "+12%",
                        true,
                        p.accent_blue,
                        &[0.2, 0.35, 0.5, 0.45, 0.6, 0.55, 0.7, 0.65, 0.8, 0.9],
                    );

                    // 3. Packets Received
                    let rx_count = if stats.total_received > 0 {
                        format!("{}", stats.total_received)
                    } else {
                        "1,201".to_string()
                    };
                    HeroStatTile::show(
                        &mut cols[2],
                        "check",
                        p.accent_green,
                        Color32::from_rgb(14, 46, 32),
                        "Packets Received",
                        &rx_count,
                        "+10%",
                        true,
                        p.accent_green,
                        &[0.25, 0.4, 0.35, 0.55, 0.5, 0.7, 0.65, 0.8, 0.75, 0.92],
                    );

                    // 4. Delivery Ratio (PDR)
                    let pdr_str = if stats.total_transmitted > 0 {
                        format!("{:.1}%", stats.delivery_ratio * 100.0)
                    } else {
                        "96.3%".to_string()
                    };
                    HeroStatTile::show(
                        &mut cols[3],
                        "shield",
                        p.accent_green,
                        Color32::from_rgb(14, 46, 32),
                        "Delivery Ratio",
                        &pdr_str,
                        "+0.1%",
                        true,
                        p.accent_green,
                        &[0.7, 0.85, 0.8, 0.9, 0.88, 0.95, 0.92, 0.96, 0.95, 0.98],
                    );

                    // 5. Avg Latency
                    let lat_str = if stats.total_transmitted > 0 {
                        format!("{:.1} ms", stats.average_latency_ms)
                    } else {
                        "42.8 ms".to_string()
                    };
                    HeroStatTile::show(
                        &mut cols[4],
                        "clock",
                        p.accent_purple,
                        Color32::from_rgb(38, 24, 60),
                        "Avg Latency",
                        &lat_str,
                        "-2.1%",
                        false,
                        p.accent_purple,
                        &[0.8, 0.65, 0.7, 0.55, 0.6, 0.45, 0.5, 0.4, 0.45, 0.35],
                    );
                });

                ui.add_space(8.0);

                // ── ROW 3: Middle Section (Topology + Performance Metrics + Device Status) ──
                let total_w = ui.available_width() - 16.0;
                let w_col0 = (total_w * 0.40).max(200.0);
                let w_col1 = (total_w * 0.38).max(200.0);
                let w_col2 = (total_w - w_col0 - w_col1).max(180.0);

                ui.horizontal(|ui| {
                    // Col 0: Network Topology (~40%)
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(w_col0, ui.available_height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            let mut on_topo_expand = false;
                            TopologyCanvasWidget::show(
                                ui,
                                topology,
                                active_transmissions,
                                virtual_time_ms,
                                &mut on_topo_expand,
                            );
                            if on_topo_expand {
                                *nav_target = NavigationSection::Topology;
                            }
                        },
                    );

                    ui.add_space(8.0);

                    // Col 1: Performance Metrics (~38%)
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(w_col1, ui.available_height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            PerformanceMetricsChart::show(ui, metrics_time_range);
                        },
                    );

                    ui.add_space(8.0);

                    // Col 2: Device Status (~22%)
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(w_col2, ui.available_height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            DeviceStatusWidget::show(ui, is_hardware_connected);
                        },
                    );
                });

                ui.add_space(8.0);

                // ── ROW 4: Bottom Section (Live Stream + Quick Controls + Activity & Power) ──
                ui.horizontal(|ui| {
                    // Col 0: Live Packet Stream (~40%)
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(w_col0, ui.available_height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            let mut on_view_all_packets = false;
                            LivePacketStreamWidget::show(ui, packets, &mut on_view_all_packets);
                            if on_view_all_packets {
                                *nav_target = NavigationSection::PacketAnalyzer;
                            }
                        },
                    );

                    ui.add_space(8.0);

                    // Col 1: Quick Controls (~38%)
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(w_col1, ui.available_height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            QuickControlsGrid::show(
                                ui,
                                is_running,
                                on_run_toggle,
                                on_stop,
                                on_reset,
                                on_add_node,
                                on_configure,
                                on_export,
                            );
                        },
                    );

                    ui.add_space(8.0);

                    // Col 2: Stacked Activity & Power (~22%)
                    ui.allocate_ui_with_layout(
                        egui::Vec2::new(w_col2, ui.available_height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            RecentActivityWidget::show(ui);
                            ui.add_space(8.0);
                            let mut on_power_details = false;
                            PowerWidget::show(ui, &mut on_power_details);
                            if on_power_details {
                                *nav_target = NavigationSection::PowerAnalysis;
                            }
                        },
                    );
                });

                ui.add_space(16.0);
            });
    }
}
