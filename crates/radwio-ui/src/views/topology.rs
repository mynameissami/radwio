// TopologyView — unified world/screen transform canvas, auto-layouts, hardware registration,
// directional link quality visualization, packet pulse monitoring, and physical deployment metadata.

use crate::icons::Icons;
use crate::theme::Theme;
use crate::views::topology_canvas::{
    snap_world_point, CanvasInteractionState, TopologyUiState, ViewportTransform,
};
use crate::widgets::{primary_button, secondary_button, status_chip, Status};
use egui::{
    Align2, CursorIcon, FontId, Frame, Margin, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2,
};
use radwio_analytics::{LinkAnalyticsSnapshot, LinkQualityStatus};
use radwio_domain::prelude::*;
use radwio_hardware::{SerialPortInfo, WioE5DeviceInfo};
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Default)]
pub struct TopologyViewActions {
    pub topology_modified: bool,
    pub topology_preset_switch: Option<bool>,
    pub save_layout_name: Option<String>,
    pub load_layout: Option<SavedTopologyLayout>,
    pub duplicate_layout: Option<SavedTopologyLayout>,
    pub rename_layout: Option<(Uuid, String)>,
    pub delete_layout_id: Option<Uuid>,
    pub restore_default_layout: bool,
    pub refresh_serial_ports: bool,
    pub connect_hardware_port: Option<String>,
    pub register_hardware_device: Option<(String, String, NodeRole)>,
    pub toggle_device_in_topology: Option<Uuid>,
    pub delete_device_record: Option<Uuid>,
    pub add_remote_peer: Option<(String, NodeId, NodeRole)>,
    pub remove_remote_peer: Option<NodeId>,
}

pub struct TopologyView;

impl TopologyView {
    #[allow(clippy::too_many_arguments)]
    pub fn show(
        ui: &mut Ui,
        topology: &mut NetworkTopology,
        state: &mut TopologyUiState,
        selected_node_id: &mut Option<NodeId>,
        selected_packet_id: &mut Option<PacketId>,
        is_simulation_mode: bool,
        active_transmissions: &HashMap<PacketId, Packet>,
        recent_packets: &[Packet],
        virtual_time_ms: u64,
        link_analytics: &LinkAnalyticsSnapshot,
        saved_layouts: &[SavedTopologyLayout],
        discovered_ports: &[SerialPortInfo],
        registered_devices: &[RegisteredHardwareDevice],
        hardware_connected: bool,
        secondary_hardware_connected: bool,
        device_info: &WioE5DeviceInfo,
        secondary_device_info: &WioE5DeviceInfo,
    ) -> TopologyViewActions {
        let mut actions = TopologyViewActions::default();
        let p = Theme::p();

        ui.vertical(|ui| {
            // 1. Header bar
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Network Topology")
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                if is_simulation_mode {
                    status_chip(ui, "Simulation · Virtual", Status::Accent);
                } else {
                    status_chip(ui, "Hardware · Physical", Status::Ok);
                }
                if is_simulation_mode {
                    let in_flight = active_transmissions.len();
                    if in_flight > 0 {
                        status_chip(ui, &format!("{in_flight} transmitting"), Status::Accent);
                    } else {
                        status_chip(ui, "Channel idle", Status::Neutral);
                    }
                } else {
                    let connected_cnt =
                        usize::from(hardware_connected) + usize::from(secondary_hardware_connected);
                    let remote_cnt = topology
                        .nodes
                        .values()
                        .filter(|n| {
                            n.hardware_binding
                                .as_ref()
                                .is_some_and(|hb| hb.port_path.starts_with("Remote RF"))
                        })
                        .count();
                    let pill_label = if remote_cnt > 0 {
                        format!("{connected_cnt} local · {remote_cnt} remote")
                    } else {
                        format!("{connected_cnt} serial · {} ports", discovered_ports.len())
                    };
                    status_chip(
                        ui,
                        &pill_label,
                        if connected_cnt > 0 || remote_cnt > 0 {
                            Status::Ok
                        } else {
                            Status::Neutral
                        },
                    );
                }
                if topology.is_mesh {
                    status_chip(ui, "Mesh Routing", Status::Accent);
                } else {
                    status_chip(ui, "Star Topology", Status::Neutral);
                }
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "{:.0}% · Drag to pan · Scroll to zoom",
                            state.viewport.zoom * 100.0
                        ))
                        .size(11.5)
                        .color(p.text_secondary),
                    )
                    .wrap_mode(egui::TextWrapMode::Extend),
                );
            });

            if let Some(msg) = state.diagnostic_banner.clone() {
                ui.add_space(4.0);
                Frame::new()
                    .fill(p.status_warn_bg)
                    .stroke(Stroke::new(1.0, p.warn))
                    .corner_radius(6)
                    .inner_margin(Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&msg).size(11.5).color(p.warn));
                            if secondary_button(ui, "Dismiss").clicked() {
                                state.diagnostic_banner = None;
                            }
                        });
                    });
            }

            ui.add_space(6.0);

            // 2. Grouped Toolbar
            let mut fit_requested = false;
            let mut reset_requested = false;
            let mut center_gw_requested = false;
            let mut center_sel_requested = false;

            Frame::new()
                .fill(p.bg_card)
                .stroke(Stroke::new(1.0, p.border))
                .corner_radius(8)
                .inner_margin(Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                    ui.spacing_mut().button_padding = Vec2::new(8.0, 4.0);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);

                    // Row 1: Layouts & Viewport Controls
                    ui.horizontal_wrapped(|ui| {
                        // Topology / Layouts menu
                        ui.menu_button("Layouts ▾", |ui| {
                            ui.set_min_width(250.0);
                            if is_simulation_mode {
                                if ui.button("Preset: Default Star").clicked() {
                                    actions.topology_preset_switch = Some(false);
                                    state.needs_initial_fit = true;
                                    ui.close();
                                }
                                if ui.button("Preset: Multi-Hop Mesh").clicked() {
                                    actions.topology_preset_switch = Some(true);
                                    state.needs_initial_fit = true;
                                    ui.close();
                                }
                                ui.separator();
                            }
                            if ui.button("Restore Default Star Layout").clicked() {
                                actions.restore_default_layout = true;
                                state.needs_initial_fit = true;
                                ui.close();
                            }
                            ui.separator();
                            ui.label(
                                RichText::new("Save Current Layout")
                                    .size(11.0)
                                    .strong()
                                    .color(p.text_secondary),
                            );
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut state.layout_save_name)
                                        .hint_text("Layout name...")
                                        .desired_width(145.0),
                                );
                                ui.add_enabled_ui(
                                    !state.layout_save_name.trim().is_empty(),
                                    |ui| {
                                        if primary_button(ui, "Save").clicked() {
                                            actions.save_layout_name =
                                                Some(state.layout_save_name.trim().to_string());
                                            state.layout_save_name.clear();
                                            ui.close();
                                        }
                                    },
                                );
                            });
                            if !saved_layouts.is_empty() {
                                ui.separator();
                                ui.label(
                                    RichText::new("Saved Layouts")
                                        .size(11.0)
                                        .strong()
                                        .color(p.text_secondary),
                                );
                                for layout in saved_layouts {
                                    ui.horizontal(|ui| {
                                        if ui
                                            .button(format!(
                                                "{} ({})",
                                                layout.name, layout.topology_type
                                            ))
                                            .clicked()
                                        {
                                            actions.load_layout = Some(layout.clone());
                                            state.needs_initial_fit = true;
                                            ui.close();
                                        }
                                        if ui
                                            .small_button("Dup")
                                            .on_hover_text("Duplicate saved layout")
                                            .clicked()
                                        {
                                            actions.duplicate_layout = Some(layout.clone());
                                            ui.close();
                                        }
                                        if ui
                                            .small_button("Del")
                                            .on_hover_text("Delete layout")
                                            .clicked()
                                        {
                                            state.pending_delete_layout =
                                                Some((layout.id, layout.name.clone()));
                                            ui.close();
                                        }
                                    });
                                }
                            }
                        });

                        // Auto Layout menu
                        ui.menu_button("Auto Layout ▾", |ui| {
                            if ui.button("Star Arrangement").clicked() {
                                topology.apply_auto_layout(TopologyLayoutPreset::Star);
                                actions.topology_modified = true;
                                fit_requested = true;
                                ui.close();
                            }
                            if ui.button("Circular Arrangement").clicked() {
                                topology.apply_auto_layout(TopologyLayoutPreset::Circular);
                                actions.topology_modified = true;
                                fit_requested = true;
                                ui.close();
                            }
                            if ui.button("Force-Directed Relaxation").clicked() {
                                topology.apply_auto_layout(TopologyLayoutPreset::ForceDirected);
                                actions.topology_modified = true;
                                fit_requested = true;
                                ui.close();
                            }
                            ui.separator();
                            ui.add_enabled_ui(!topology.manual_positions.is_empty(), |ui| {
                                if ui.button("Restore Manual Positions").clicked() {
                                    if topology.restore_manual_positions() {
                                        actions.topology_modified = true;
                                        fit_requested = true;
                                    }
                                    ui.close();
                                }
                            });
                        });

                        ui.separator();

                        // Zoom & Viewport Controls
                        if secondary_button(ui, "Fit")
                            .on_hover_text("Fit entire topology into canvas")
                            .clicked()
                        {
                            fit_requested = true;
                        }
                        if secondary_button(ui, "Reset")
                            .on_hover_text("Reset zoom to 100% centered on gateway")
                            .clicked()
                        {
                            reset_requested = true;
                        }
                        if secondary_button(ui, "+").on_hover_text("Zoom in").clicked() {
                            state.viewport.zoom = (state.viewport.zoom * 1.2)
                                .clamp(ViewportTransform::MIN_ZOOM, ViewportTransform::MAX_ZOOM);
                        }
                        if secondary_button(ui, "−")
                            .on_hover_text("Zoom out")
                            .clicked()
                        {
                            state.viewport.zoom = (state.viewport.zoom / 1.2)
                                .clamp(ViewportTransform::MIN_ZOOM, ViewportTransform::MAX_ZOOM);
                        }
                        if secondary_button(ui, "GW")
                            .on_hover_text("Center view on Gateway (GW)")
                            .clicked()
                        {
                            center_gw_requested = true;
                        }
                        ui.add_enabled_ui(selected_node_id.is_some(), |ui| {
                            if secondary_button(ui, "Sel")
                                .on_hover_text("Center view on selected node (Sel)")
                                .clicked()
                            {
                                center_sel_requested = true;
                            }
                        });

                        if matches!(
                            state.interaction,
                            CanvasInteractionState::MeasuringDistance {
                                start_world: Some(_),
                                ..
                            }
                        ) {
                            ui.separator();
                            if secondary_button(ui, "Clear Measure")
                                .on_hover_text("Clear active distance measurement line")
                                .clicked()
                            {
                                state.interaction = if state.measure_tool_active {
                                    CanvasInteractionState::MeasuringDistance {
                                        start_world: None,
                                        end_world: None,
                                    }
                                } else {
                                    CanvasInteractionState::Idle
                                };
                            }
                        }
                    });

                    ui.separator();

                    // Row 2: Layers, Tools & Mode Actions
                    ui.horizontal_wrapped(|ui| {
                        Self::toolbar_toggle(
                            ui,
                            &mut topology.visual_config.show_grid,
                            "Grid",
                            "Toggle background grid",
                        );
                        Self::toolbar_toggle(
                            ui,
                            &mut topology.visual_config.snap_to_grid,
                            "Snap",
                            "Snap dragged nodes to grid",
                        );
                        Self::toolbar_toggle(
                            ui,
                            &mut topology.visual_config.show_range_rings,
                            "Rings",
                            "Toggle gateway visual scale rings",
                        );
                        Self::toolbar_toggle(
                            ui,
                            &mut topology.visual_config.show_link_quality,
                            "Quality",
                            "Toggle link quality coloring and badges",
                        );
                        if topology.visual_config.show_link_quality {
                            ui.label(
                                RichText::new("Color links by:")
                                    .size(11.5)
                                    .color(p.text_secondary),
                            );
                            egui::ComboBox::from_id_salt("topo_qual_metric_cb")
                                .width(68.0)
                                .selected_text(topology.visual_config.quality_metric.label())
                                .show_ui(ui, |ui| {
                                    for &m in LinkQualityMetric::all() {
                                        ui.selectable_value(
                                            &mut topology.visual_config.quality_metric,
                                            m,
                                            m.label(),
                                        );
                                    }
                                });
                        }
                        Self::toolbar_toggle(
                            ui,
                            &mut topology.visual_config.show_packet_animation,
                            "Pulses",
                            "Toggle live packet pulse animations",
                        );
                        if Self::toolbar_toggle(
                            ui,
                            &mut state.measure_tool_active,
                            "Measure",
                            "Measure canvas distance between two points",
                        ) {
                            state.interaction = if state.measure_tool_active {
                                CanvasInteractionState::MeasuringDistance {
                                    start_world: None,
                                    end_world: None,
                                }
                            } else {
                                CanvasInteractionState::Idle
                            };
                        }
                        Self::toolbar_toggle(
                            ui,
                            &mut topology.visual_config.show_deployment_view,
                            "Physical",
                            "Toggle Physical Deployment coordinates & site metadata panel",
                        );

                        ui.separator();

                        // Node & Link Addition Controls (strictly separated by Simulation vs Hardware Mode)
                        if is_simulation_mode {
                            if secondary_button(ui, "+ Node")
                                .on_hover_text("Add virtual End Node")
                                .clicked()
                            {
                                let next_id =
                                    topology.nodes.keys().map(|k| k.0).max().unwrap_or(1) + 1;
                                let anchor = topology
                                    .coordinator()
                                    .map(|c| c.position)
                                    .unwrap_or((350.0, 250.0));
                                let angle = (topology.nodes.len() as f32 * 65.0).to_radians();
                                let pos = (
                                    anchor.0 + 175.0 * angle.cos(),
                                    anchor.1 + 175.0 * angle.sin(),
                                );
                                let node = Node::new_end_node(
                                    next_id,
                                    format!("Node-{:02}", next_id),
                                    pos,
                                );
                                if let Err(e) = topology.add_node(node) {
                                    state.diagnostic_banner = Some(e.to_string());
                                } else {
                                    *selected_node_id = Some(NodeId(next_id));
                                    state.needs_initial_fit = true;
                                    actions.topology_modified = true;
                                }
                            }
                            if secondary_button(ui, "+ Relay").clicked() {
                                let next_id =
                                    topology.nodes.keys().map(|k| k.0).max().unwrap_or(1) + 1;
                                let anchor = topology
                                    .coordinator()
                                    .map(|c| c.position)
                                    .unwrap_or((350.0, 250.0));
                                let angle = (topology.nodes.len() as f32 * 50.0).to_radians();
                                let pos = (
                                    anchor.0 + 115.0 * angle.cos(),
                                    anchor.1 + 115.0 * angle.sin(),
                                );
                                topology.is_mesh = true;
                                let node =
                                    Node::new_relay(next_id, format!("Relay-{:02}", next_id), pos);
                                if let Err(e) = topology.add_node(node) {
                                    state.diagnostic_banner = Some(e.to_string());
                                } else {
                                    *selected_node_id = Some(NodeId(next_id));
                                    state.needs_initial_fit = true;
                                    actions.topology_modified = true;
                                }
                            }
                            if topology.coordinator().is_none()
                                && secondary_button(ui, "+ Gateway").clicked()
                            {
                                let next_id =
                                    topology.nodes.keys().map(|k| k.0).max().unwrap_or(0) + 1;
                                let node = Node::new_gateway(
                                    next_id,
                                    format!("Gateway-{:02}", next_id),
                                    (350.0, 250.0),
                                );
                                topology.coordinator_id = node.id;
                                if topology.add_node(node).is_ok() {
                                    *selected_node_id = Some(NodeId(next_id));
                                    actions.topology_modified = true;
                                }
                            }
                            let can_remove =
                                selected_node_id.is_some_and(|id| id != topology.coordinator_id);
                            ui.add_enabled_ui(can_remove, |ui| {
                                if secondary_button(ui, "Remove")
                                    .on_hover_text("Remove selected node (gateway preserved)")
                                    .clicked()
                                {
                                    if let Some(id) = *selected_node_id {
                                        if topology.remove_node(id).is_ok() {
                                            *selected_node_id = None;
                                            state.multi_selected_nodes.retain(|&m| m != id);
                                            actions.topology_modified = true;
                                        }
                                    }
                                }
                            });
                        } else {
                            // Hardware Mode discovery & registration popup
                            if secondary_button(ui, "Scan Ports")
                                .on_hover_text("Discover available USB/serial LoRa interfaces")
                                .clicked()
                            {
                                actions.refresh_serial_ports = true;
                            }
                            ui.menu_button("Register Device ▾", |ui| {
                                ui.set_min_width(300.0);
                                ui.label(
                                    RichText::new("Discovered Serial Ports")
                                        .size(11.5)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                if discovered_ports.is_empty() {
                                    ui.label(
                                        RichText::new("No serial ports found — click Scan Ports.")
                                            .size(11.0)
                                            .color(p.text_secondary),
                                    );
                                } else {
                                    egui::ComboBox::from_id_salt("hw_topo_port_cb")
                                        .width(220.0)
                                        .selected_text(if state.new_hw_port.is_empty() {
                                            discovered_ports[0].path.as_str()
                                        } else {
                                            state.new_hw_port.as_str()
                                        })
                                        .show_ui(ui, |ui| {
                                            for port in discovered_ports {
                                                ui.selectable_value(
                                                    &mut state.new_hw_port,
                                                    port.path.clone(),
                                                    format!("{} ({})", port.path, port.description),
                                                );
                                            }
                                        });
                                }
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Name").size(11.5));
                                    ui.add(
                                        egui::TextEdit::singleline(&mut state.new_hw_label)
                                            .hint_text("e.g. Wio-E5 Gateway")
                                            .desired_width(140.0),
                                    );
                                });
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Logical Role").size(11.5));
                                    egui::ComboBox::from_id_salt("hw_topo_role_cb")
                                        .width(120.0)
                                        .selected_text(state.new_hw_role.label())
                                        .show_ui(ui, |ui| {
                                            for role in [
                                                NodeRole::Gateway,
                                                NodeRole::EndNode,
                                                NodeRole::Relay,
                                                NodeRole::Unknown,
                                            ] {
                                                ui.selectable_value(
                                                    &mut state.new_hw_role,
                                                    role,
                                                    role.label(),
                                                );
                                            }
                                        });
                                });
                                ui.horizontal(|ui| {
                                    let chosen_port = if state.new_hw_port.is_empty() {
                                        discovered_ports
                                            .first()
                                            .map(|sp| sp.path.clone())
                                            .unwrap_or_default()
                                    } else {
                                        state.new_hw_port.clone()
                                    };
                                    ui.add_enabled_ui(!chosen_port.is_empty(), |ui| {
                                        if primary_button(ui, "Add to Topology").clicked() {
                                            let label = if state.new_hw_label.trim().is_empty() {
                                                format!("Wio ({})", chosen_port)
                                            } else {
                                                state.new_hw_label.trim().to_string()
                                            };
                                            actions.register_hardware_device = Some((
                                                chosen_port.clone(),
                                                label,
                                                state.new_hw_role,
                                            ));
                                            state.new_hw_label.clear();
                                            ui.close();
                                        }
                                        if secondary_button(ui, "Connect Port").clicked() {
                                            actions.connect_hardware_port = Some(chosen_port);
                                            ui.close();
                                        }
                                    });
                                });

                                if !registered_devices.is_empty() {
                                    ui.separator();
                                    ui.label(
                                        RichText::new("Registered Devices")
                                            .size(11.5)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    for dev in registered_devices {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} · {} ({})",
                                                    dev.label,
                                                    dev.port_path,
                                                    dev.logical_role.label()
                                                ))
                                                .size(11.0),
                                            );
                                            let toggle_lbl =
                                                if dev.in_topology { "Hide" } else { "Place" };
                                            if ui.small_button(toggle_lbl).clicked() {
                                                actions.toggle_device_in_topology = Some(dev.id);
                                                ui.close();
                                            }
                                            if ui.small_button("Forget").clicked() {
                                                actions.delete_device_record = Some(dev.id);
                                                ui.close();
                                            }
                                        });
                                    }
                                }

                                ui.separator();
                                ui.label(
                                    RichText::new("Remote Peer (Separate PC)")
                                        .size(11.5)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                ui.label(
                                    RichText::new(
                                        "Add a Wio-E5 connected to another computer over LoRa RF.",
                                    )
                                    .size(10.5)
                                    .color(p.text_secondary),
                                );
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Label").size(11.5));
                                    ui.add(
                                        egui::TextEdit::singleline(&mut state.new_remote_label)
                                            .hint_text("e.g. Remote-Node-2")
                                            .desired_width(140.0),
                                    );
                                });
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Node ID").size(11.5));
                                    ui.add(
                                        egui::DragValue::new(&mut state.new_remote_id)
                                            .range(1..=254),
                                    );
                                    egui::ComboBox::from_id_salt("hw_topo_remote_role_cb")
                                        .width(110.0)
                                        .selected_text(state.new_remote_role.label())
                                        .show_ui(ui, |ui| {
                                            for role in [
                                                NodeRole::EndNode,
                                                NodeRole::Gateway,
                                                NodeRole::Relay,
                                                NodeRole::Unknown,
                                            ] {
                                                ui.selectable_value(
                                                    &mut state.new_remote_role,
                                                    role,
                                                    role.label(),
                                                );
                                            }
                                        });
                                });
                                if secondary_button(ui, "Add Remote Peer").clicked() {
                                    let nid = NodeId(state.new_remote_id.max(1));
                                    let lbl = state.new_remote_label.trim().to_string();
                                    actions.add_remote_peer =
                                        Some((lbl, nid, state.new_remote_role));
                                    state.new_remote_label.clear();
                                    state.new_remote_id = (nid.0 + 1).min(254);
                                    ui.close();
                                }

                                let remote_nodes: Vec<(NodeId, String)> = topology
                                    .nodes
                                    .values()
                                    .filter(|n| {
                                        n.hardware_binding
                                            .as_ref()
                                            .is_some_and(|hb| hb.port_path.starts_with("Remote RF"))
                                    })
                                    .map(|n| (n.id, n.name.clone()))
                                    .collect();
                                if !remote_nodes.is_empty() {
                                    for (rid, rname) in remote_nodes {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{rname} (ID {}) · RF",
                                                    rid.0
                                                ))
                                                .size(11.0),
                                            );
                                            if ui.small_button("Remove").clicked() {
                                                actions.remove_remote_peer = Some(rid);
                                                ui.close();
                                            }
                                        });
                                    }
                                }
                            });
                        }

                        // Link creator menu (supports Configured / Bidirectional links)
                        if topology.nodes.len() >= 2 {
                            ui.menu_button("Link ▾", |ui| {
                                ui.set_min_width(220.0);
                                let node_ids: Vec<NodeId> =
                                    topology.nodes.keys().copied().collect();
                                let src = state.link_create_source.unwrap_or(node_ids[0]);
                                let dst = state
                                    .link_create_dest
                                    .unwrap_or(node_ids[node_ids.len().min(1)]);
                                let mut s_mut = src;
                                let mut d_mut = dst;
                                ui.horizontal(|ui| {
                                    ui.label("From:");
                                    egui::ComboBox::from_id_salt("link_src_cb")
                                        .width(120.0)
                                        .selected_text(
                                            topology
                                                .get_node(s_mut)
                                                .map(|n| n.name.as_str())
                                                .unwrap_or("—"),
                                        )
                                        .show_ui(ui, |ui| {
                                            for &id in &node_ids {
                                                if let Some(n) = topology.get_node(id) {
                                                    ui.selectable_value(&mut s_mut, id, &n.name);
                                                }
                                            }
                                        });
                                });
                                ui.horizontal(|ui| {
                                    ui.label("To:");
                                    egui::ComboBox::from_id_salt("link_dst_cb")
                                        .width(120.0)
                                        .selected_text(
                                            topology
                                                .get_node(d_mut)
                                                .map(|n| n.name.as_str())
                                                .unwrap_or("—"),
                                        )
                                        .show_ui(ui, |ui| {
                                            for &id in &node_ids {
                                                if let Some(n) = topology.get_node(id) {
                                                    ui.selectable_value(&mut d_mut, id, &n.name);
                                                }
                                            }
                                        });
                                });
                                state.link_create_source = Some(s_mut);
                                state.link_create_dest = Some(d_mut);
                                ui.horizontal(|ui| {
                                    ui.selectable_value(
                                        &mut state.link_create_dir,
                                        LinkDirection::Bidirectional,
                                        "Bidirectional",
                                    );
                                    ui.selectable_value(
                                        &mut state.link_create_dir,
                                        LinkDirection::Unidirectional,
                                        "Directional",
                                    );
                                });
                                ui.add_enabled_ui(s_mut != d_mut, |ui| {
                                    if primary_button(ui, "Add Link").clicked() {
                                        let rel = if is_simulation_mode {
                                            LinkRelationship::Simulated
                                        } else {
                                            LinkRelationship::Configured
                                        };
                                        topology.add_configured_link(
                                            s_mut,
                                            d_mut,
                                            state.link_create_dir,
                                            rel,
                                        );
                                        state.selected_link_id = Some(LinkId::new(s_mut, d_mut));
                                        *selected_node_id = None;
                                        actions.topology_modified = true;
                                        ui.close();
                                    }
                                });
                            });
                        }
                    });
                });

            // Confirmation dialog for deleting a saved layout
            if let Some((del_id, del_name)) = state.pending_delete_layout.clone() {
                ui.add_space(4.0);
                Frame::new()
                    .fill(p.status_err_bg)
                    .stroke(Stroke::new(1.0, p.err))
                    .corner_radius(6)
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("Delete saved layout '{}'?", del_name))
                                    .size(12.0)
                                    .strong()
                                    .color(p.err),
                            );
                            if primary_button(ui, "Confirm Delete").clicked() {
                                actions.delete_layout_id = Some(del_id);
                                state.pending_delete_layout = None;
                            }
                            if secondary_button(ui, "Cancel").clicked() {
                                state.pending_delete_layout = None;
                            }
                        });
                    });
            }

            // 3. Optional Physical Deployment View (Phase 9 — strictly user-entered coordinates)
            if topology.visual_config.show_deployment_view {
                ui.add_space(6.0);
                Self::show_physical_deployment_strip(
                    ui,
                    topology,
                    *selected_node_id,
                    &mut actions.topology_modified,
                );
            }

            ui.add_space(6.0);

            // 4. Interactive Canvas
            let canvas_size = ui.available_size().max(Vec2::new(180.0, 180.0));
            let (response, painter) = ui.allocate_painter(canvas_size, Sense::click_and_drag());
            let to_screen = response.rect;
            let origin = to_screen.min;

            if state.needs_initial_fit || fit_requested {
                state
                    .viewport
                    .fit_to_topology(to_screen.size(), topology, 28.0);
                state.needs_initial_fit = false;
            }
            if reset_requested {
                state.viewport.reset_view(to_screen.size(), topology);
            }
            if center_gw_requested {
                if let Some(gw) = topology.coordinator() {
                    state.viewport.center_on_world_point(
                        to_screen.size(),
                        Pos2::new(gw.position.0, gw.position.1),
                    );
                }
            }
            if center_sel_requested {
                if let Some(sel_id) = *selected_node_id {
                    if let Some(n) = topology.get_node(sel_id) {
                        state.viewport.center_on_world_point(
                            to_screen.size(),
                            Pos2::new(n.position.0, n.position.1),
                        );
                    }
                }
            }

            // Mouse-wheel cursor-centered zoom
            if response.hovered() {
                let zoom_delta = ui.input(|i| i.zoom_delta());
                let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
                let factor = if (zoom_delta - 1.0).abs() > 0.001 {
                    zoom_delta
                } else if scroll_y.abs() > 0.5 {
                    (1.0 + scroll_y * 0.0025).clamp(0.7, 1.4)
                } else {
                    1.0
                };
                if (factor - 1.0).abs() > 0.001 {
                    if let Some(cursor) = response.hover_pos() {
                        state
                            .viewport
                            .zoom_around_screen_point(origin, cursor, factor);
                    }
                }
            }

            // Pointer Interaction State Machine
            let pointer = ui.input(|i| i.pointer.clone());
            let shift_held = ui.input(|i| i.modifiers.shift);
            let hover_pos = response.hover_pos();

            if pointer.primary_pressed() && response.hovered() {
                if let Some(pos) = hover_pos {
                    if state.measure_tool_active {
                        let w = state.viewport.screen_to_world(origin, pos);
                        state.interaction = CanvasInteractionState::MeasuringDistance {
                            start_world: Some(w),
                            end_world: Some(w),
                        };
                    } else if let Some(hit_id) = state.viewport.hit_test_node(origin, pos, topology)
                    {
                        let node_pos = topology
                            .get_node(hit_id)
                            .map(|n| Pos2::new(n.position.0, n.position.1))
                            .unwrap_or_default();
                        let ptr_world = state.viewport.screen_to_world(origin, pos);
                        if shift_held {
                            if state.multi_selected_nodes.contains(&hit_id) {
                                state.multi_selected_nodes.retain(|&id| id != hit_id);
                            } else {
                                state.multi_selected_nodes.push(hit_id);
                            }
                        } else if !state.multi_selected_nodes.contains(&hit_id) {
                            state.multi_selected_nodes.clear();
                        }
                        *selected_node_id = Some(hit_id);
                        state.selected_link_id = None;
                        *selected_packet_id = None;
                        state.interaction = CanvasInteractionState::DraggingNode {
                            node_id: hit_id,
                            drag_offset_world: node_pos - ptr_world,
                        };
                    } else if let Some(hit_link) =
                        state.viewport.hit_test_link(origin, pos, topology)
                    {
                        state.selected_link_id = Some(hit_link);
                        *selected_node_id = None;
                        *selected_packet_id = None;
                        state.multi_selected_nodes.clear();
                        state.interaction = CanvasInteractionState::Idle;
                    } else if shift_held {
                        let w = state.viewport.screen_to_world(origin, pos);
                        state.interaction = CanvasInteractionState::BoxSelecting {
                            start_world: w,
                            current_world: w,
                        };
                    } else {
                        state.interaction = CanvasInteractionState::Panning {
                            last_pointer_pos: pos,
                        };
                    }
                }
            } else if pointer.button_pressed(egui::PointerButton::Middle) && response.hovered() {
                if let Some(pos) = hover_pos {
                    state.interaction = CanvasInteractionState::Panning {
                        last_pointer_pos: pos,
                    };
                }
            }

            if pointer.primary_down() || pointer.button_down(egui::PointerButton::Middle) {
                if let Some(curr_pos) = pointer.interact_pos().or(hover_pos) {
                    match &mut state.interaction {
                        CanvasInteractionState::Panning { last_pointer_pos } => {
                            let delta = curr_pos - *last_pointer_pos;
                            state.viewport.pan += delta;
                            *last_pointer_pos = curr_pos;
                        }
                        CanvasInteractionState::DraggingNode {
                            node_id,
                            drag_offset_world,
                        } => {
                            let target_world = snap_world_point(
                                state.viewport.screen_to_world(origin, curr_pos)
                                    + *drag_offset_world,
                                topology.visual_config.snap_to_grid,
                                topology.visual_config.grid_spacing_px,
                            );
                            let dragged_id = *node_id;
                            if let Some(prev_pos) =
                                topology.get_node(dragged_id).map(|n| n.position)
                            {
                                let dx = target_world.x - prev_pos.0;
                                let dy = target_world.y - prev_pos.1;
                                if dx.abs() > 0.01 || dy.abs() > 0.01 {
                                    if state.multi_selected_nodes.len() > 1
                                        && state.multi_selected_nodes.contains(&dragged_id)
                                    {
                                        for &id in &state.multi_selected_nodes {
                                            let updated_pos = topology.get_node_mut(id).map(|n| {
                                                n.position.0 += dx;
                                                n.position.1 += dy;
                                                n.position
                                            });
                                            if let Some(pos) = updated_pos {
                                                topology.manual_positions.insert(id, pos);
                                            }
                                        }
                                    } else {
                                        let updated_pos =
                                            topology.get_node_mut(dragged_id).map(|n| {
                                                n.position = (target_world.x, target_world.y);
                                                n.position
                                            });
                                        if let Some(pos) = updated_pos {
                                            topology.manual_positions.insert(dragged_id, pos);
                                        }
                                    }
                                    if topology.is_mesh {
                                        topology.rebuild_links();
                                    }
                                    actions.topology_modified = true;
                                }
                            }
                        }
                        CanvasInteractionState::BoxSelecting { current_world, .. } => {
                            *current_world = state.viewport.screen_to_world(origin, curr_pos);
                        }
                        CanvasInteractionState::MeasuringDistance { end_world, .. } => {
                            *end_world = Some(state.viewport.screen_to_world(origin, curr_pos));
                        }
                        CanvasInteractionState::Idle => {}
                    }
                }
            } else {
                // Finalize box-select on release, keep measurement visible until cleared
                match state.interaction.clone() {
                    CanvasInteractionState::BoxSelecting {
                        start_world,
                        current_world,
                    } => {
                        let box_rect = Rect::from_two_pos(start_world, current_world);
                        state.multi_selected_nodes = topology
                            .nodes
                            .iter()
                            .filter(|(_, n)| {
                                box_rect.contains(Pos2::new(n.position.0, n.position.1))
                            })
                            .map(|(&id, _)| id)
                            .collect();
                        *selected_node_id = state.multi_selected_nodes.first().copied();
                        state.interaction = CanvasInteractionState::Idle;
                    }
                    CanvasInteractionState::MeasuringDistance { .. } => {}
                    CanvasInteractionState::Panning { .. } => {
                        if response.clicked() && !shift_held {
                            *selected_node_id = None;
                            state.selected_link_id = None;
                            state.multi_selected_nodes.clear();
                        }
                        state.interaction = CanvasInteractionState::Idle;
                    }
                    _ => {
                        state.interaction = CanvasInteractionState::Idle;
                    }
                }
            }

            // Paint Canvas (strictly clipped to `to_screen`)
            let canvas_painter = painter.with_clip_rect(to_screen);
            canvas_painter.rect_filled(to_screen, 0.0, p.bg_base);

            let gw_world = topology
                .coordinator()
                .map(|c| Pos2::new(c.position.0, c.position.1))
                .unwrap_or(Pos2::new(350.0, 250.0));
            let coord_screen = state.viewport.world_to_screen(origin, gw_world);

            // Adaptive World Grid using shared ViewportTransform
            if topology.visual_config.show_grid {
                let mut step_world = topology.visual_config.grid_spacing_px.max(16.0);
                while step_world * state.viewport.zoom < 18.0 {
                    step_world *= 2.0;
                }
                while step_world * state.viewport.zoom > 56.0 {
                    step_world *= 0.5;
                }
                let tl_w = state.viewport.screen_to_world(origin, to_screen.min);
                let br_w = state.viewport.screen_to_world(origin, to_screen.max);
                let start_x = (tl_w.x / step_world).floor() * step_world;
                let start_y = (tl_w.y / step_world).floor() * step_world;
                let mut wx = start_x;
                while wx <= br_w.x {
                    let sx = state.viewport.world_to_screen(origin, Pos2::new(wx, 0.0)).x;
                    let mut wy = start_y;
                    while wy <= br_w.y {
                        let sy = state.viewport.world_to_screen(origin, Pos2::new(0.0, wy)).y;
                        canvas_painter.circle_filled(Pos2::new(sx, sy), 1.1, p.canvas_dot);
                        wy += step_world;
                    }
                    wx += step_world;
                }
            }

            // Concentric visual scale rings (never confused with calibrated physical meters)
            if topology.visual_config.show_range_rings {
                let ring_stroke = Stroke::new(1.0, p.border_subtle);
                for &r_world in &[80.0_f32, 160.0, 240.0, 320.0] {
                    let r_screen = r_world * state.viewport.zoom;
                    canvas_painter.circle_stroke(coord_screen, r_screen, ring_stroke);
                    // Place ring distance labels on the 45° upper-right diagonal so they never
                    // collide with cardinal star/mesh nodes (e.g. Node-05 above the gateway).
                    let diag = std::f32::consts::FRAC_1_SQRT_2;
                    canvas_painter.text(
                        Pos2::new(
                            coord_screen.x + r_screen * diag + 4.0,
                            coord_screen.y - r_screen * diag - 2.0,
                        ),
                        Align2::LEFT_BOTTOM,
                        format!("{:.0} u", r_world),
                        FontId::monospace(9.5),
                        p.text_disabled,
                    );
                }
                canvas_painter.line_segment(
                    [
                        Pos2::new(coord_screen.x, to_screen.top()),
                        Pos2::new(coord_screen.x, to_screen.bottom()),
                    ],
                    Stroke::new(1.0, p.border_subtle),
                );
                canvas_painter.line_segment(
                    [
                        Pos2::new(to_screen.left(), coord_screen.y),
                        Pos2::new(to_screen.right(), coord_screen.y),
                    ],
                    Stroke::new(1.0, p.border_subtle),
                );
                canvas_painter.text(
                    Pos2::new(to_screen.left() + 10.0, to_screen.bottom() - 8.0),
                    Align2::LEFT_BOTTOM,
                    "u = visual canvas units (not calibrated meters)",
                    FontId::proportional(10.0),
                    p.text_disabled,
                );
            }
            // Role legend in bottom-right corner so node badges (EN / RL / GW) are self-explanatory.
            canvas_painter.text(
                Pos2::new(to_screen.right() - 10.0, to_screen.bottom() - 8.0),
                Align2::RIGHT_BOTTOM,
                "Antenna = Gateway · RL = Relay · EN = End node",
                FontId::proportional(10.0),
                p.text_muted,
            );

            // Draw Links (directional offsets, Configured vs Observed vs Simulated, quality status, clickable pulses)
            for link in &topology.links {
                let (Some(src_node), Some(dst_node)) = (
                    topology.get_node(link.source),
                    topology.get_node(link.destination),
                ) else {
                    continue;
                };
                let src_screen = state
                    .viewport
                    .world_to_screen(origin, Pos2::new(src_node.position.0, src_node.position.1));
                let dst_screen = state
                    .viewport
                    .world_to_screen(origin, Pos2::new(dst_node.position.0, dst_node.position.1));

                let dir_vec = dst_screen - src_screen;
                let len = dir_vec.length();
                if len < 2.0 {
                    continue;
                }
                let unit = dir_vec / len;
                let perp = Vec2::new(-unit.y, unit.x);

                // Offset opposite link halves slightly when reverse link also exists
                let has_reverse = topology.links.iter().any(|other| {
                    other.source == link.destination && other.destination == link.source
                });
                let offset = if has_reverse { perp * 3.5 } else { Vec2::ZERO };
                let a = src_screen + offset;
                let b = dst_screen + offset;

                let is_selected_link = state.selected_link_id == Some(link.id());
                let dir_metrics = link_analytics.directional.get(&link.id());
                let q_status = dir_metrics.map(|m| m.quality_status).unwrap_or_else(|| {
                    if !link.active {
                        LinkQualityStatus::Inactive
                    } else {
                        LinkQualityStatus::Unknown
                    }
                });

                let base_color = if is_selected_link {
                    p.accent
                } else if !link.active {
                    p.border_subtle
                } else if topology.visual_config.show_link_quality {
                    match q_status {
                        LinkQualityStatus::Good => p.ok,
                        LinkQualityStatus::Degraded => p.warn,
                        LinkQualityStatus::Poor => p.err,
                        LinkQualityStatus::Inactive => p.text_disabled,
                        LinkQualityStatus::Unknown => p.border_bright,
                    }
                } else if src_node.status == NodeStatus::Active
                    && dst_node.status == NodeStatus::Active
                {
                    p.border_bright
                } else {
                    p.border_subtle
                };

                let stroke_w = if is_selected_link { 2.8 } else { 1.5 };
                match link.relationship {
                    LinkRelationship::Configured => {
                        Self::draw_dashed_line(
                            &canvas_painter,
                            a,
                            b,
                            6.0,
                            5.0,
                            Stroke::new(stroke_w, base_color),
                        );
                    }
                    LinkRelationship::Simulated | LinkRelationship::Observed => {
                        canvas_painter.line_segment([a, b], Stroke::new(stroke_w, base_color));
                    }
                }

                // Directional arrowhead near destination node perimeter
                let dst_r = ViewportTransform::node_visual_radius(dst_node) * state.viewport.zoom;
                if len > dst_r + 12.0 {
                    let tip = b - unit * (dst_r + 3.0);
                    let arrow_len = 7.0;
                    let arrow_w = 3.5;
                    let base = tip - unit * arrow_len;
                    canvas_painter.line_segment(
                        [tip, base + perp * arrow_w],
                        Stroke::new(stroke_w, base_color),
                    );
                    canvas_painter.line_segment(
                        [tip, base - perp * arrow_w],
                        Stroke::new(stroke_w, base_color),
                    );
                }

                // Link quality label at midpoint (when Quality enabled or link selected)
                if topology.visual_config.show_link_quality || is_selected_link {
                    if let Some(m) = dir_metrics {
                        let label_txt = match topology.visual_config.quality_metric {
                            LinkQualityMetric::Pdr => m
                                .pdr_pct
                                .map(|v| format!("{v:.0}%"))
                                .unwrap_or_else(|| "—".to_string()),
                            LinkQualityMetric::Rssi => m
                                .avg_rssi_dbm
                                .map(|v| format!("{v:.0} dBm"))
                                .unwrap_or_else(|| "—".to_string()),
                            LinkQualityMetric::Snr => m
                                .avg_snr_db
                                .map(|v| format!("{v:+.1} dB"))
                                .unwrap_or_else(|| "—".to_string()),
                            LinkQualityMetric::PacketLoss => m
                                .packet_loss_pct
                                .map(|v| format!("-{v:.0}%"))
                                .unwrap_or_else(|| "—".to_string()),
                        };
                        if label_txt != "—" || is_selected_link {
                            let mid = Pos2::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
                            let badge_r = Rect::from_center_size(mid, Vec2::new(52.0, 16.0));
                            canvas_painter.rect_filled(badge_r, 4.0, p.bg_panel);
                            canvas_painter.rect_stroke(
                                badge_r,
                                4.0,
                                Stroke::new(1.0, base_color),
                                egui::StrokeKind::Outside,
                            );
                            canvas_painter.text(
                                mid,
                                Align2::CENTER_CENTER,
                                label_txt,
                                FontId::monospace(9.5),
                                if is_selected_link {
                                    p.accent
                                } else {
                                    p.text_primary
                                },
                            );
                        }
                    }
                }

                // Packet flow animations along link (throttled to <= 24 concurrent packets for scalability)
                if topology.visual_config.show_packet_animation {
                    for pkt in active_transmissions.values().take(24) {
                        if pkt.header.source_id == link.source
                            && pkt.header.destination_id == link.destination
                        {
                            if let Some(start) = pkt.transmission_start_ms {
                                let elapsed = virtual_time_ms.saturating_sub(start) as f32;
                                let airtime = pkt.header.airtime_ms.max(1.0) as f32;
                                let t = (elapsed / airtime).clamp(0.0, 1.0);
                                let pulse = Pos2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                                canvas_painter.line_segment([a, pulse], Stroke::new(2.2, p.accent));
                                canvas_painter.circle_filled(pulse, 5.5, p.accent);
                                canvas_painter.text(
                                    Pos2::new(pulse.x, pulse.y - 10.0),
                                    Align2::CENTER_BOTTOM,
                                    format!(
                                        "TX SF{} #{:02}",
                                        pkt.header.spreading_factor.value(),
                                        pkt.header.sequence_number
                                    ),
                                    FontId::monospace(9.5),
                                    p.accent,
                                );
                                if response.clicked()
                                    && hover_pos.is_some_and(|hp| hp.distance(pulse) <= 12.0)
                                {
                                    *selected_packet_id = Some(pkt.id);
                                    *selected_node_id = None;
                                    state.selected_link_id = None;
                                }
                            }
                        }
                    }

                    // Show most recent completed/lost/ACK packet marker on this link (capped)
                    if let Some(last_pkt) = recent_packets.iter().rev().take(30).find(|pk| {
                        pk.header.source_id == link.source
                            && pk.header.destination_id == link.destination
                    }) {
                        let t = match last_pkt.status {
                            PacketStatus::Delivered => 0.82,
                            PacketStatus::Lost | PacketStatus::Collided => 0.52,
                            _ => continue,
                        };
                        let marker = Pos2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                        let (mcol, tag) = match last_pkt.status {
                            PacketStatus::Delivered if last_pkt.ack_received => (p.ok, "ACK"),
                            PacketStatus::Delivered => (p.ok, "RX"),
                            PacketStatus::Collided => (p.warn, "COL"),
                            PacketStatus::Lost => (p.err, "LOST"),
                            _ => (p.text_disabled, ""),
                        };
                        canvas_painter.circle_filled(marker, 4.0, mcol);
                        if response.clicked()
                            && hover_pos.is_some_and(|hp| hp.distance(marker) <= 11.0)
                        {
                            *selected_packet_id = Some(last_pkt.id);
                            *selected_node_id = None;
                            state.selected_link_id = None;
                        } else if hover_pos.is_some_and(|hp| hp.distance(marker) <= 11.0) {
                            canvas_painter.text(
                                Pos2::new(marker.x, marker.y - 10.0),
                                Align2::CENTER_BOTTOM,
                                format!("{} #{}", tag, last_pkt.header.sequence_number),
                                FontId::monospace(9.5),
                                mcol,
                            );
                        }
                    }
                }
            }

            // Draw Box-Select rectangle if active
            if let CanvasInteractionState::BoxSelecting {
                start_world,
                current_world,
            } = state.interaction
            {
                let sa = state.viewport.world_to_screen(origin, start_world);
                let sb = state.viewport.world_to_screen(origin, current_world);
                let r = Rect::from_two_pos(sa, sb);
                canvas_painter.rect_filled(r, 2.0, p.chart_selection_bg);
                canvas_painter.rect_stroke(
                    r,
                    2.0,
                    Stroke::new(1.2, p.accent),
                    egui::StrokeKind::Outside,
                );
            }

            // Draw Distance Measurement overlay if active (pill-backed, offset above nodes so text never collides)
            if let CanvasInteractionState::MeasuringDistance {
                start_world: Some(sw),
                end_world: Some(ew),
            } = state.interaction
            {
                let sa = state.viewport.world_to_screen(origin, sw);
                let sb = state.viewport.world_to_screen(origin, ew);
                canvas_painter.line_segment([sa, sb], Stroke::new(2.0, p.accent_orange));
                canvas_painter.circle_filled(sa, 4.0, p.accent_orange);
                canvas_painter.circle_filled(sb, 4.0, p.accent_orange);
                let dist_units = sw.distance(ew);
                let label_text = format!("{dist_units:.1} canvas u (visual)");
                let font = FontId::monospace(10.5);
                let galley = canvas_painter.layout_no_wrap(label_text, font, p.accent_orange);
                let pad = Vec2::new(7.0, 3.0);
                let badge_size = galley.size() + pad * 2.0;
                let anchor_y = sa.y.min(sb.y) - 34.0;
                let center_x = ((sa.x + sb.x) * 0.5).clamp(
                    to_screen.left() + badge_size.x * 0.5 + 8.0,
                    (to_screen.right() - badge_size.x * 0.5 - 8.0)
                        .max(to_screen.left() + badge_size.x * 0.5 + 8.0),
                );
                let center_y = anchor_y.clamp(
                    to_screen.top() + badge_size.y * 0.5 + 6.0,
                    (to_screen.bottom() - badge_size.y * 0.5 - 6.0)
                        .max(to_screen.top() + badge_size.y * 0.5 + 6.0),
                );
                let badge_rect = Rect::from_center_size(Pos2::new(center_x, center_y), badge_size);
                canvas_painter.rect_filled(badge_rect, 5.0, p.bg_panel);
                canvas_painter.rect_stroke(
                    badge_rect,
                    5.0,
                    Stroke::new(1.0, p.accent_orange),
                    egui::StrokeKind::Outside,
                );
                canvas_painter.galley(badge_rect.min + pad, galley, p.accent_orange);
            }

            // Draw Nodes
            let hovered_node_id = hover_pos.and_then(|hp| {
                if to_screen.contains(hp) {
                    state.viewport.hit_test_node(origin, hp, topology)
                } else {
                    None
                }
            });

            if hovered_node_id.is_some() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            } else if matches!(state.interaction, CanvasInteractionState::Panning { .. }) {
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            }

            for node in topology.nodes.values() {
                let node_pos = state
                    .viewport
                    .world_to_screen(origin, Pos2::new(node.position.0, node.position.1));
                let is_selected = *selected_node_id == Some(node.id);
                let is_multi_sel = state.multi_selected_nodes.contains(&node.id);
                let is_hovered = hovered_node_id == Some(node.id);
                let radius = (ViewportTransform::node_visual_radius(node) * state.viewport.zoom)
                    .clamp(10.0, 44.0);

                if is_selected || is_multi_sel {
                    canvas_painter.circle_stroke(
                        node_pos,
                        radius + 5.0,
                        Stroke::new(2.0, p.accent),
                    );
                }

                // Honest visual status colors: in Hardware Mode do not treat unverified USB connection as green Active RF
                let (fill, border) = if !is_simulation_mode {
                    let link_ok = node
                        .hardware_binding
                        .as_ref()
                        .is_some_and(|hb| hb.link_observed);
                    match node.status {
                        NodeStatus::Active if link_ok => (p.node_gateway_bg, p.ok),
                        NodeStatus::Active => (p.bg_raised, p.accent),
                        NodeStatus::Sleeping => (p.node_sleeping_bg, p.warn),
                        NodeStatus::Offline => (p.bg_raised, p.text_disabled),
                    }
                } else {
                    match node.status {
                        NodeStatus::Active => match node.role {
                            NodeRole::Gateway => (p.node_gateway_bg, p.accent),
                            NodeRole::Relay => (p.node_relay_bg, p.accent_blue),
                            NodeRole::EndNode => (p.bg_raised, p.ok),
                            NodeRole::Unknown => (p.bg_raised, p.text_secondary),
                        },
                        NodeStatus::Sleeping => (p.node_sleeping_bg, p.warn),
                        NodeStatus::Offline => (p.bg_raised, p.text_disabled),
                    }
                };

                match node.role {
                    NodeRole::Relay => {
                        // Diamond marker for Relays
                        let pts = vec![
                            Pos2::new(node_pos.x, node_pos.y - radius),
                            Pos2::new(node_pos.x + radius, node_pos.y),
                            Pos2::new(node_pos.x, node_pos.y + radius),
                            Pos2::new(node_pos.x - radius, node_pos.y),
                        ];
                        canvas_painter.add(egui::Shape::convex_polygon(
                            pts,
                            fill,
                            Stroke::new(
                                if is_selected { 2.0 } else { 1.4 },
                                if is_hovered && !is_selected {
                                    p.text_primary
                                } else {
                                    border
                                },
                            ),
                        ));
                    }
                    NodeRole::Gateway => {
                        canvas_painter.circle_filled(node_pos, radius, fill);
                        canvas_painter.circle_stroke(
                            node_pos,
                            radius,
                            Stroke::new(if is_selected { 2.2 } else { 1.6 }, border),
                        );
                        if node.status == NodeStatus::Active {
                            canvas_painter.circle_stroke(
                                node_pos,
                                radius + 8.0,
                                Stroke::new(0.9, p.node_gateway_ring),
                            );
                        }
                        Icons::draw_antenna(&canvas_painter, node_pos, radius * 0.85, border);
                    }
                    NodeRole::EndNode | NodeRole::Unknown => {
                        canvas_painter.circle_filled(node_pos, radius, fill);
                        let sw = if is_selected {
                            2.0
                        } else if is_hovered {
                            1.5
                        } else {
                            1.1
                        };
                        let sc = if is_hovered && !is_selected {
                            p.text_primary
                        } else {
                            border
                        };
                        canvas_painter.circle_stroke(node_pos, radius, Stroke::new(sw, sc));
                    }
                }

                // Role badge inside non-gateway nodes
                if node.role != NodeRole::Gateway {
                    let glyph = match node.role {
                        NodeRole::Relay => "RL",
                        NodeRole::EndNode => "EN",
                        NodeRole::Unknown => "?",
                        NodeRole::Gateway => "GW",
                    };
                    canvas_painter.text(
                        node_pos,
                        Align2::CENTER_CENTER,
                        glyph,
                        FontId::proportional((radius * 0.62).clamp(8.5, 13.0)),
                        if is_selected { p.accent } else { border },
                    );
                }

                // Name label below node with subtle backing so it stays readable over links/rings
                let label_color = if is_selected {
                    p.accent
                } else {
                    p.text_primary
                };
                let source_suffix = if !is_simulation_mode {
                    node.hardware_binding
                        .as_ref()
                        .map(|hb| {
                            if hb.port_path.starts_with("Remote RF") {
                                " · Remote RF"
                            } else {
                                " · Local USB"
                            }
                        })
                        .unwrap_or("")
                } else {
                    ""
                };
                let display_name = format!("{}{}", node.name, source_suffix);
                let label_galley = canvas_painter.layout_no_wrap(
                    display_name,
                    FontId::proportional(11.0),
                    label_color,
                );
                let label_pad = Vec2::new(5.0, 1.5);
                let label_center = Pos2::new(node_pos.x, node_pos.y + radius + 12.0);
                let label_rect =
                    Rect::from_center_size(label_center, label_galley.size() + label_pad * 2.0);
                canvas_painter.rect_filled(label_rect, 4.0, p.bg_base.gamma_multiply(0.88));
                canvas_painter.galley(label_rect.min + label_pad, label_galley, label_color);
            }

            // Hover tooltip drawn last so it always sits above nodes/links and stays clamped inside canvas
            if let Some(hid) = hovered_node_id {
                if let Some(node) = topology.get_node(hid) {
                    let node_pos = state
                        .viewport
                        .world_to_screen(origin, Pos2::new(node.position.0, node.position.1));
                    let radius = ViewportTransform::node_visual_radius(node) * state.viewport.zoom;
                    let tip_w = 196.0;
                    let tip_h = 74.0;
                    let tx = (node_pos.x + radius + 12.0)
                        .min(to_screen.right() - tip_w - 8.0)
                        .max(to_screen.left() + 8.0);
                    let ty = (node_pos.y - 34.0)
                        .clamp(to_screen.top() + 8.0, to_screen.bottom() - tip_h - 8.0);
                    let tr = Rect::from_min_size(Pos2::new(tx, ty), Vec2::new(tip_w, tip_h));
                    canvas_painter.rect_filled(tr, 6.0, p.bg_panel);
                    canvas_painter.rect_stroke(
                        tr,
                        6.0,
                        Stroke::new(1.0, p.border),
                        egui::StrokeKind::Outside,
                    );
                    canvas_painter.text(
                        Pos2::new(tr.left() + 8.0, tr.top() + 6.0),
                        Align2::LEFT_TOP,
                        format!("{} (Node-{})", node.name, node.id.0),
                        FontId::proportional(12.0),
                        p.accent,
                    );
                    canvas_painter.text(
                        Pos2::new(tr.left() + 8.0, tr.top() + 23.0),
                        Align2::LEFT_TOP,
                        format!("{} · {:?}", node.role.label(), node.status),
                        FontId::proportional(11.0),
                        p.text_secondary,
                    );
                    let sig = link_analytics.per_node_signal.get(&node.id);
                    let rssi_line = sig
                        .and_then(|s| s.avg_rssi_dbm)
                        .map(|r| format!("RSSI {r:.0} dBm"))
                        .unwrap_or_else(|| "RSSI Not measured".to_string());
                    canvas_painter.text(
                        Pos2::new(tr.left() + 8.0, tr.top() + 39.0),
                        Align2::LEFT_TOP,
                        rssi_line,
                        FontId::proportional(11.0),
                        p.text_disabled,
                    );
                    canvas_painter.text(
                        Pos2::new(tr.left() + 8.0, tr.top() + 55.0),
                        Align2::LEFT_TOP,
                        format!("Tx: {} · Rx: {}", node.packets_sent, node.packets_received),
                        FontId::proportional(11.0),
                        p.ok,
                    );
                }
            }

            // Hardware bench status pill in corner of canvas in Hardware Mode
            if !is_simulation_mode
                && device_info.port.is_none()
                && secondary_device_info.port.is_none()
                && topology.nodes.is_empty()
            {
                let note_rect = Rect::from_min_size(
                    Pos2::new(to_screen.left() + 10.0, to_screen.top() + 10.0),
                    Vec2::new(330.0, 24.0),
                );
                canvas_painter.rect_filled(note_rect, 4.0, p.bg_panel);
                canvas_painter.rect_stroke(
                    note_rect,
                    4.0,
                    Stroke::new(1.0, p.border),
                    egui::StrokeKind::Outside,
                );
                canvas_painter.text(
                    note_rect.center(),
                    Align2::CENTER_CENTER,
                    "Hardware Mode — use Register Device to map physical radios",
                    FontId::proportional(10.5),
                    p.text_secondary,
                );
            }
        });

        actions
    }

    fn draw_dashed_line(
        painter: &egui::Painter,
        a: Pos2,
        b: Pos2,
        dash: f32,
        gap: f32,
        stroke: Stroke,
    ) {
        let diff = b - a;
        let total = diff.length();
        if total < 1.0 {
            return;
        }
        let unit = diff / total;
        let mut t = 0.0;
        while t < total {
            let end = (t + dash).min(total);
            painter.line_segment([a + unit * t, a + unit * end], stroke);
            t += dash + gap;
        }
    }

    fn toolbar_toggle(ui: &mut Ui, value: &mut bool, label: &str, tooltip: &str) -> bool {
        let p = Theme::p();
        let active = *value;
        // Visually distinguish toggles from one-shot action buttons with a leading on/off dot.
        let dot = if active { "● " } else { "○ " };
        let fill = if active {
            p.status_accent_bg
        } else {
            p.transparent
        };
        let stroke = if active {
            Stroke::new(1.0, p.accent)
        } else {
            Stroke::new(1.0, p.border_subtle)
        };
        let fg = if active {
            p.accent_text
        } else {
            p.text_secondary
        };
        let resp = ui
            .add(
                egui::Button::new(
                    RichText::new(format!("{dot}{label}"))
                        .size(12.0)
                        .color(fg)
                        .strong(),
                )
                .wrap_mode(egui::TextWrapMode::Extend)
                .fill(fill)
                .stroke(stroke)
                .corner_radius(12),
            )
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(tooltip);
        if resp.clicked() {
            *value = !*value;
            true
        } else {
            false
        }
    }

    fn show_physical_deployment_strip(
        ui: &mut Ui,
        topology: &mut NetworkTopology,
        selected_node_id: Option<NodeId>,
        modified: &mut bool,
    ) {
        let p = Theme::p();
        Frame::new()
            .fill(p.bg_card)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(8)
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);

                let gw_deploy = topology
                    .coordinator()
                    .and_then(|c| c.physical_deployment.clone());

                let sel_summary = selected_node_id.and_then(|sel_id| {
                    let node = topology.get_node(sel_id)?;
                    let dist_text = match (
                        node.physical_deployment.as_ref(),
                        gw_deploy.as_ref(),
                    ) {
                        (Some(dep), Some(g)) if sel_id != topology.coordinator_id => dep
                            .physical_distance_m(g)
                            .map(|d| format!("Dist to GW: {d:.1} m"))
                            .unwrap_or_else(|| "Dist to GW: Not measured".to_string()),
                        _ if sel_id == topology.coordinator_id => {
                            "Reference Gateway".to_string()
                        }
                        _ => "Dist to GW: Not measured".to_string(),
                    };
                    Some((node.name.clone(), dist_text))
                });

                // Row 1: Header + right-aligned single-line distance badge
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Physical Deployment Metadata")
                            .size(12.5)
                            .strong()
                            .color(p.text_primary),
                    );
                    status_chip(ui, "Independent of canvas px", Status::Neutral);
                    if let Some((ref name, ref dist_text)) = sel_summary {
                        status_chip(ui, name, Status::Ok);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            status_chip(ui, dist_text, Status::Accent);
                        });
                    }
                });

                let Some(sel_id) = selected_node_id else {
                    ui.label(
                        RichText::new(
                            "Select a node on the canvas to edit physical meters (x, y, height, antenna, LoS).",
                        )
                        .size(11.5)
                        .color(p.text_secondary),
                    );
                    return;
                };

                // Row 2: Compact wrapped field editor
                if let Some(node) = topology.get_node_mut(sel_id) {
                    let dep = node
                        .physical_deployment
                        .get_or_insert_with(PhysicalDeployment::default);

                    ui.horizontal_wrapped(|ui| {
                        let (mut xm, mut ym) = dep.coordinates_m.unwrap_or((0.0, 0.0));
                        let mut has_coords = dep.coordinates_m.is_some();
                        if ui.checkbox(&mut has_coords, "Coords (m)").changed() {
                            dep.coordinates_m = if has_coords { Some((xm, ym)) } else { None };
                            *modified = true;
                        }
                        if has_coords {
                            ui.label(RichText::new("X:").size(12.0).color(p.text_secondary));
                            if ui
                                .add(egui::DragValue::new(&mut xm).speed(0.5).suffix(" m"))
                                .changed()
                            {
                                dep.coordinates_m = Some((xm, ym));
                                *modified = true;
                            }
                            ui.label(RichText::new("Y:").size(12.0).color(p.text_secondary));
                            if ui
                                .add(egui::DragValue::new(&mut ym).speed(0.5).suffix(" m"))
                                .changed()
                            {
                                dep.coordinates_m = Some((xm, ym));
                                *modified = true;
                            }
                        }

                        let mut h_m = dep.height_m.unwrap_or(1.5);
                        ui.label(RichText::new("Height:").size(12.0).color(p.text_secondary));
                        if ui
                            .add(
                                egui::DragValue::new(&mut h_m)
                                    .speed(0.1)
                                    .range(0.0..=200.0)
                                    .suffix(" m"),
                            )
                            .changed()
                        {
                            dep.height_m = Some(h_m);
                            *modified = true;
                        }

                        ui.label(RichText::new("Env:").size(12.0).color(p.text_secondary));
                        egui::ComboBox::from_id_salt("dep_env_cb")
                            .width(102.0)
                            .selected_text(dep.environment.label())
                            .show_ui(ui, |ui| {
                                for &env in DeploymentEnvironment::all() {
                                    if ui
                                        .selectable_value(&mut dep.environment, env, env.label())
                                        .changed()
                                    {
                                        *modified = true;
                                    }
                                }
                            });

                        ui.label(RichText::new("LoS:").size(12.0).color(p.text_secondary));
                        egui::ComboBox::from_id_salt("dep_los_cb")
                            .width(120.0)
                            .selected_text(dep.line_of_sight.label())
                            .show_ui(ui, |ui| {
                                for &los in LineOfSight::all() {
                                    if ui
                                        .selectable_value(&mut dep.line_of_sight, los, los.label())
                                        .changed()
                                    {
                                        *modified = true;
                                    }
                                }
                            });

                        ui.label(RichText::new("Antenna:").size(12.0).color(p.text_secondary));
                        if ui
                            .add(
                                egui::TextEdit::singleline(&mut dep.antenna_info)
                                    .hint_text("e.g. 2dBi whip")
                                    .desired_width(115.0),
                            )
                            .changed()
                        {
                            *modified = true;
                        }
                    });
                }
            });
    }
}
