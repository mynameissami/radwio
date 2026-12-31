use crate::paths;
use chrono::Local;
use crossbeam_channel::{Receiver, Sender};
use eframe::egui::{self, RichText};
use radwio_analytics::{LinkAnalyticsSnapshot, NetworkAnalytics, PacketStats, PingSample};
use radwio_domain::prelude::*;
use radwio_hardware::{
    DeviceProfile, HardwareLogEntry, HardwareSessionLog, SerialPortInfo, WioE5DeviceInfo,
};
use radwio_import::{PPK2Dataset, PowerSample};
use radwio_simulation::SimulationConfig;
use radwio_storage::SavedPowerDataset;
use radwio_ui::prelude::*;
use radwio_ui::views::settings::{SettingsView, UpdateInfo};
use std::collections::HashMap;

use std::time::Instant;

use crate::worker::{WorkerCommand, WorkerResponse};

fn sim_packet_csv_header() -> &'static str {
    "id,seq,created_ms,completed_ms,src,dst,sf,airtime_ms,status,source,rssi_dbm,snr_db,payload\n"
}

fn sim_packet_csv_row(pk: &Packet) -> String {
    format!(
        "{},{},{},{},{},{},SF{},{:.2},{:?},{},{},{},\"{}\"\n",
        pk.id,
        pk.header.sequence_number,
        pk.created_at_ms,
        pk.completed_at_ms
            .map(|v| v.to_string())
            .unwrap_or_default(),
        pk.header.source_id.0,
        pk.header.destination_id.0,
        pk.header.spreading_factor.value(),
        pk.header.airtime_ms,
        pk.status,
        pk.source.as_str(),
        pk.rssi_dbm.map(|v| format!("{:.1}", v)).unwrap_or_default(),
        pk.snr_db.map(|v| format!("{:.1}", v)).unwrap_or_default(),
        pk.payload_preview.replace('"', "\"\""),
    )
}

fn hardware_rx_csv_header() -> &'static str {
    "id,seq,created_ms,src,dst,hop_count,status,source,rssi_dbm,snr_db,payload\n"
}

fn hardware_rx_csv_row(pk: &Packet) -> String {
    format!(
        "{},{},{},{},{},{},{:?},{},{},{},\"{}\"\n",
        pk.id,
        pk.header.sequence_number,
        pk.created_at_ms,
        pk.header.source_id.0,
        pk.header.destination_id.0,
        pk.hop_count,
        pk.status,
        pk.source.as_str(),
        pk.rssi_dbm.map(|v| format!("{:.1}", v)).unwrap_or_default(),
        pk.snr_db.map(|v| format!("{:.1}", v)).unwrap_or_default(),
        pk.payload_preview.replace('"', "\"\""),
    )
}

fn hardware_log_csv_header() -> &'static str {
    "timestamp,direction,safety,source,text\n"
}

fn hardware_log_csv_row(entry: &HardwareLogEntry) -> String {
    format!(
        "{},{},{},Hardware,\"{}\"\n",
        entry.timestamp.to_rfc3339(),
        entry.direction,
        entry.safety.map(|s| s.label()).unwrap_or("System"),
        entry.text.trim().replace('"', "\"\""),
    )
}

fn unique_hw_node_name(port: &str, fallback_idx: u32) -> String {
    let base = port
        .rsplit(['/', '\\'])
        .next()
        .filter(|s| !s.is_empty())
        .unwrap_or("");
    if !base.is_empty() {
        format!("Wio-E5 {base}")
    } else {
        format!("Wio-E5 Node-{fallback_idx}")
    }
}

/// Canonical port_path marker for a hardware node attached to a separate computer
/// and linked over LoRa RF rather than a local USB serial port.
const REMOTE_RF_PORT_LABEL: &str = "Remote RF (separate host)";

#[derive(Debug, Clone)]
pub struct RemotePeerInfo {
    pub label: String,
    pub role: NodeRole,
    pub observed_via_rx: bool,
    pub packets_sent: u64,
    pub packets_received: u64,
    pub last_activity_label: Option<String>,
}

pub struct RadwioApp {
    // Navigation & Layout
    pub navigation: NavigationSection,
    pub bottom_tab: BottomTab,
    pub playback: PlaybackState,
    pub speed_factor: f64,
    pub is_simulation_mode: bool,
    pub show_left_panel: bool,
    pub show_right_panel: bool,
    pub show_bottom_panel: bool,
    pub metrics_time_range: usize,

    // Timing
    pub last_frame_time: Instant,
    pub virtual_time_ms: u64,
    pub accumulated_advance_ms: f64,

    // Core Simulation Domain Data & Separated Hardware Topology
    pub topology: NetworkTopology,
    pub hw_topology: NetworkTopology,
    pub topo_state: TopologyUiState,
    pub bottom_state: BottomPanelState,
    pub saved_layouts: Vec<SavedTopologyLayout>,
    pub experiment_topologies: HashMap<uuid::Uuid, NetworkTopology>,
    pub registered_devices: Vec<RegisteredHardwareDevice>,
    pub sim_config: SimulationConfig,
    pub active_transmissions: HashMap<PacketId, Packet>,
    pub packets: Vec<Packet>,
    pub events: Vec<SimulationEventRecord>,
    pub stats: PacketStats,
    pub experiments: Vec<Experiment>,

    // Selections & Forms
    pub selected_node_id: Option<NodeId>,
    pub selected_packet_id: Option<PacketId>,
    pub selected_inject_node_id: Option<NodeId>,
    pub inject_payload: String,
    pub filters: AnalyzerFilters,
    pub comm_test: CommTestState,
    pub comm_tx_next_at: Option<Instant>,
    pub ping_pending: Option<(u32, Instant, String)>,
    pub ping_remaining: u32,

    // Experiment Metadata
    pub seed: u64,
    pub batch_event_count: usize,
    pub current_exp_name: String,
    pub current_exp_desc: String,
    pub save_dialog_open: bool,
    pub exp_compare_a: Option<uuid::Uuid>,
    pub exp_compare_b: Option<uuid::Uuid>,
    pub editing_notes_id: Option<uuid::Uuid>,
    pub editing_notes_buf: String,

    // Real Hardware State (no hardcoded placeholders)
    pub hardware_connected: bool,
    pub serial_port: String,
    pub baud_rate: u32,
    pub discovered_ports: Vec<SerialPortInfo>,
    pub device_info: WioE5DeviceInfo,
    pub hardware_logs: Vec<HardwareLogEntry>,
    pub hardware_session: HardwareSessionLog,
    pub hardware_error: Option<String>,
    pub hw_command_input: String,
    pub hw_pending_confirmation: Option<String>,
    pub hw_regional_band: String,
    pub hw_antenna_verified: bool,
    pub hw_device_profile: DeviceProfile,
    pub applied_rf_band: String,
    pub applied_rf_antenna_verified: bool,
    pub hardware_packets: Vec<Packet>,
    pub hardware_events: Vec<SimulationEventRecord>,
    pub hw_event_seq: u64,

    // Secondary Hardware Node (Dual Wio-E5 support on same PC)
    pub secondary_hardware_connected: bool,
    pub secondary_serial_port: String,
    pub secondary_device_info: WioE5DeviceInfo,
    pub secondary_hardware_logs: Vec<HardwareLogEntry>,
    pub secondary_hardware_session: HardwareSessionLog,

    // Remote Hardware Peers (Wio-E5 nodes connected on separate PCs, linked via RF)
    pub remote_hw_peers: std::collections::BTreeMap<NodeId, RemotePeerInfo>,
    pub secondary_hardware_error: Option<String>,
    pub active_hw_node_target: usize,
    pub node1_test_mode_armed: bool,
    pub node2_test_mode_armed: bool,
    pub node1_rx_armed: bool,
    pub node2_rx_armed: bool,

    // Real PPK2 Dataset State
    pub ppk2_csv_path: String,
    pub ppk2_device_name: String,
    pub ppk2_supply_voltage_v: f64,
    pub ppk2_notes: String,
    pub ppk2_dataset: Option<PPK2Dataset>,
    pub ppk2_import_error: Option<String>,
    pub ppk2_window_selection: Option<(f32, f32)>,
    pub ppk2_battery_mah: f64,
    pub saved_power_datasets: Vec<SavedPowerDataset>,

    // Reports Export Feedback
    pub export_status: Option<String>,

    // Storage & Worker Channels
    pub db_path: String,
    pub tx_worker: Sender<WorkerCommand>,
    pub rx_worker: Receiver<WorkerResponse>,

    // Theme & UI Feedback
    pub theme_mode: ThemeMode,
    pub last_worker_error: Option<String>,

    // Update checking (non-blocking via background worker)
    pub latest_github_version: Option<String>,
    pub latest_release_url: Option<String>,
    pub update_check_error: Option<String>,
    pub update_check_in_flight: bool,
    pub update_checked_once: bool,
}

impl RadwioApp {
    pub fn new(
        tx_worker: Sender<WorkerCommand>,
        rx_worker: Receiver<WorkerResponse>,
        db_path: String,
    ) -> Self {
        let topology = NetworkTopology::create_default_star();
        let mut hw_topology = NetworkTopology::new(NodeId(1));
        hw_topology.name = "Physical Hardware Topology".to_string();
        Self {
            navigation: NavigationSection::Dashboard,
            bottom_tab: BottomTab::PacketLog,
            playback: PlaybackState::Paused,
            speed_factor: 1.0,
            is_simulation_mode: true,
            show_left_panel: true,
            show_right_panel: true,
            show_bottom_panel: true,
            metrics_time_range: 0,
            last_frame_time: Instant::now(),
            virtual_time_ms: 0,
            accumulated_advance_ms: 0.0,
            topology,
            hw_topology,
            topo_state: TopologyUiState::default(),
            bottom_state: BottomPanelState::default(),
            saved_layouts: Vec::new(),
            experiment_topologies: HashMap::new(),
            registered_devices: Vec::new(),
            sim_config: SimulationConfig::default(),
            active_transmissions: HashMap::new(),
            packets: Vec::new(),
            events: Vec::new(),
            stats: PacketStats::default(),
            experiments: Vec::new(),
            selected_node_id: None,
            selected_packet_id: None,
            selected_inject_node_id: Some(NodeId(2)),
            inject_payload: "CMD:PING".to_string(),
            filters: AnalyzerFilters::default(),
            comm_test: CommTestState::default(),
            comm_tx_next_at: None,
            ping_pending: None,
            ping_remaining: 0,
            seed: 1337,
            batch_event_count: 100,
            current_exp_name: "Star Network Run".to_string(),
            current_exp_desc: "Baseline star simulation run".to_string(),
            save_dialog_open: false,
            exp_compare_a: None,
            exp_compare_b: None,
            editing_notes_id: None,
            editing_notes_buf: String::new(),
            hardware_connected: false,
            serial_port: String::new(),
            baud_rate: 9600,
            discovered_ports: Vec::new(),
            device_info: WioE5DeviceInfo::default(),
            hardware_logs: Vec::new(),
            hardware_session: HardwareSessionLog::default(),
            hardware_error: None,
            hw_command_input: String::new(),
            hw_pending_confirmation: None,
            hw_regional_band: "Unspecified — Check Local Allocation".to_string(),
            hw_antenna_verified: false,
            hw_device_profile: DeviceProfile::default(),
            applied_rf_band: String::new(),
            applied_rf_antenna_verified: false,
            hardware_packets: Vec::new(),
            theme_mode: Theme::mode(),
            last_worker_error: None,
            latest_github_version: None,
            latest_release_url: None,
            update_check_error: None,
            update_check_in_flight: false,
            update_checked_once: false,
            hardware_events: Vec::new(),
            hw_event_seq: 0,
            secondary_hardware_connected: false,
            secondary_serial_port: String::new(),
            secondary_device_info: WioE5DeviceInfo::default(),
            secondary_hardware_logs: Vec::new(),
            secondary_hardware_session: HardwareSessionLog::default(),
            remote_hw_peers: std::collections::BTreeMap::new(),
            secondary_hardware_error: None,
            active_hw_node_target: 0,
            node1_test_mode_armed: false,
            node2_test_mode_armed: false,
            node1_rx_armed: false,
            node2_rx_armed: false,
            ppk2_csv_path: String::new(),
            ppk2_device_name: "Unspecified Device".to_string(),
            ppk2_supply_voltage_v: 3.3,
            ppk2_notes: String::new(),
            ppk2_dataset: None,
            ppk2_import_error: None,
            ppk2_window_selection: None,
            ppk2_battery_mah: 1200.0,
            saved_power_datasets: Vec::new(),
            export_status: None,
            db_path,
            tx_worker,
            rx_worker,
        }
    }

    fn poll_worker_responses(&mut self) {
        while let Ok(resp) = self.rx_worker.try_recv() {
            match resp {
                WorkerResponse::SimulationUpdate {
                    virtual_time_ms,
                    new_events,
                    new_packets,
                    active_transmissions,
                    node_counters,
                } => {
                    self.virtual_time_ms = virtual_time_ms;
                    self.events = new_events;
                    self.packets = new_packets;
                    self.active_transmissions = active_transmissions;
                    for (id, (tx, rx, airtime)) in node_counters {
                        if let Some(node) = self.topology.get_node_mut(id) {
                            node.packets_sent = tx;
                            node.packets_received = rx;
                            node.total_airtime_ms = airtime;
                        }
                    }
                    if self.is_simulation_mode {
                        self.stats = PacketStats::compute_from_packets(&self.packets);
                        if self
                            .sim_config
                            .sim_duration_limit_ms
                            .is_some_and(|lim| virtual_time_ms >= lim)
                        {
                            self.playback = PlaybackState::Paused;
                        }
                    }
                }
                WorkerResponse::BatchDone {
                    virtual_time_ms,
                    events_processed,
                } => {
                    tracing::info!(
                        "Batch run complete: {} events, virtual time: {} ms",
                        events_processed,
                        virtual_time_ms
                    );
                    if self.is_simulation_mode {
                        self.stats = PacketStats::compute_from_packets(&self.packets);
                        if self
                            .sim_config
                            .sim_duration_limit_ms
                            .is_some_and(|lim| virtual_time_ms >= lim)
                        {
                            self.playback = PlaybackState::Paused;
                        }
                    }
                }
                WorkerResponse::ExperimentSaved(_exp) => {
                    self.last_worker_error = None;
                    tracing::info!("Experiment successfully saved to SQLite database");
                }
                WorkerResponse::ExperimentLoaded {
                    experiment,
                    topology,
                    packets,
                } => {
                    if let Some(t) = topology {
                        self.sim_config.mesh_routing_enabled = t.is_mesh;
                        self.topology = t;
                    }
                    self.packets = packets;
                    self.events.clear();
                    self.active_transmissions.clear();
                    self.virtual_time_ms = 0;
                    self.playback = PlaybackState::Paused;
                    self.seed = experiment.seed;
                    self.current_exp_name = experiment.name;
                    self.current_exp_desc = experiment.description;
                    self.stats = PacketStats::compute_from_packets(&self.packets);
                }
                WorkerResponse::ExperimentsList(list) => {
                    self.experiments = list;
                }
                WorkerResponse::PowerDatasetsList(list) => {
                    self.saved_power_datasets = list;
                }
                WorkerResponse::PowerDatasetSaved(name) => {
                    self.ppk2_import_error = None;
                    tracing::info!("Saved PPK2 dataset '{}' to SQLite", name);
                }
                WorkerResponse::SerialPortsDiscovered(ports) => {
                    if self.serial_port.is_empty() {
                        if let Some(first) = ports.first() {
                            self.serial_port = first.path.clone();
                        }
                    }
                    if self.secondary_serial_port.is_empty() {
                        if let Some(second) = ports.get(1) {
                            self.secondary_serial_port = second.path.clone();
                        }
                    }
                    self.discovered_ports = ports;
                }
                WorkerResponse::HardwareStateUpdate {
                    connected,
                    device_info,
                    logs,
                    session,
                    error,
                } => {
                    self.hardware_connected = connected;
                    self.device_info = device_info;
                    self.hardware_logs = logs;
                    self.hardware_session = session;
                    self.hardware_error = error;
                    if !connected {
                        self.applied_rf_band.clear();
                        self.applied_rf_antenna_verified = false;
                        self.node1_test_mode_armed = false;
                        self.node1_rx_armed = false;
                    }
                    self.rebuild_hardware_topology();
                }
                WorkerResponse::SecondaryHardwareStateUpdate {
                    connected,
                    device_info,
                    logs,
                    session,
                    error,
                } => {
                    self.secondary_hardware_connected = connected;
                    self.secondary_device_info = device_info;
                    self.secondary_hardware_logs = logs;
                    self.secondary_hardware_session = session;
                    self.secondary_hardware_error = error;
                    if !connected {
                        self.node2_test_mode_armed = false;
                        self.node2_rx_armed = false;
                    }
                    self.rebuild_hardware_topology();
                }
                WorkerResponse::HardwareRxPackets(pkts) => {
                    for pk in &pkts {
                        self.record_hw_event(SimulationEvent::PacketReceived {
                            packet_id: pk.id,
                            source_id: pk.header.source_id,
                            destination_id: pk.header.destination_id,
                            rssi_dbm: pk.rssi_dbm.unwrap_or(0.0),
                            snr_db: pk.snr_db.unwrap_or(0.0),
                            timestamp_ms: pk.created_at_ms,
                        });
                        // Auto-register any remote RF peer (separate PC) so both devices appear in topology
                        if self.hw_topology.get_node(pk.header.source_id).is_none() {
                            self.ensure_remote_hw_peer(
                                pk.header.source_id,
                                None,
                                NodeRole::EndNode,
                                true,
                            );
                        }
                        if self
                            .hw_topology
                            .get_node(pk.header.destination_id)
                            .is_none()
                        {
                            self.ensure_remote_hw_peer(
                                pk.header.destination_id,
                                None,
                                NodeRole::EndNode,
                                true,
                            );
                        }
                        let rx_label = match (pk.rssi_dbm, pk.snr_db) {
                            (Some(rssi), Some(snr)) => {
                                Some(format!("RX {rssi:.0} dBm / {snr:.1} dB"))
                            }
                            (Some(rssi), None) => Some(format!("RX {rssi:.0} dBm")),
                            (None, Some(snr)) => Some(format!("RX SNR {snr:.1} dB")),
                            (None, None) => Some("RX packet observed".to_string()),
                        };
                        if let Some(peer) = self.remote_hw_peers.get_mut(&pk.header.source_id) {
                            peer.observed_via_rx = true;
                            peer.packets_sent += 1;
                            peer.last_activity_label = rx_label.clone();
                        }
                        if let Some(peer) = self.remote_hw_peers.get_mut(&pk.header.destination_id)
                        {
                            peer.observed_via_rx = true;
                            peer.packets_received += 1;
                            peer.last_activity_label = rx_label.clone();
                        }
                        if let Some(src_n) = self.hw_topology.get_node_mut(pk.header.source_id) {
                            src_n.packets_sent += 1;
                            src_n.status = NodeStatus::Active;
                            if let Some(ref mut hb) = src_n.hardware_binding {
                                hb.link_observed = true;
                                if hb.port_path == REMOTE_RF_PORT_LABEL {
                                    hb.connection_state_label = "Observed via RF".to_string();
                                }
                                if rx_label.is_some() {
                                    hb.last_activity_label = rx_label.clone();
                                }
                            }
                        }
                        if let Some(dst_n) = self.hw_topology.get_node_mut(pk.header.destination_id)
                        {
                            dst_n.packets_received += 1;
                            dst_n.status = NodeStatus::Active;
                            if let Some(ref mut hb) = dst_n.hardware_binding {
                                hb.link_observed = true;
                                if hb.port_path == REMOTE_RF_PORT_LABEL {
                                    hb.connection_state_label = "Observed via RF".to_string();
                                }
                                if rx_label.is_some() {
                                    hb.last_activity_label = rx_label;
                                }
                            }
                        }
                        if self.hw_topology.get_node(pk.header.source_id).is_some()
                            && self
                                .hw_topology
                                .get_node(pk.header.destination_id)
                                .is_some()
                        {
                            self.hw_topology.add_configured_link(
                                pk.header.source_id,
                                pk.header.destination_id,
                                LinkDirection::Unidirectional,
                                LinkRelationship::Observed,
                            );
                            if let Some(link) = self.hw_topology.links.iter_mut().find(|l| {
                                l.source == pk.header.source_id
                                    && l.destination == pk.header.destination_id
                            }) {
                                link.relationship = LinkRelationship::Observed;
                                link.active = true;
                            }
                        }
                    }
                    self.hardware_packets.extend(pkts);
                    if !self.is_simulation_mode {
                        self.stats = PacketStats::compute_from_packets(&self.hardware_packets);
                    }
                }
                WorkerResponse::TopologyLayoutsList(list) => {
                    self.saved_layouts = list;
                }
                WorkerResponse::ExperimentTopologies(map) => {
                    self.experiment_topologies = map;
                }
                WorkerResponse::RegisteredDevicesList(list) => {
                    self.registered_devices = list;
                    self.rebuild_hardware_topology();
                }
                WorkerResponse::UpdateCheckResult(res) => {
                    self.update_check_in_flight = false;
                    self.update_checked_once = true;
                    match res {
                        Ok(Some(info)) => {
                            self.latest_github_version = Some(info.version);
                            self.latest_release_url = Some(info.url);
                            self.update_check_error = None;
                        }
                        Ok(None) => {
                            self.latest_github_version = None;
                            self.latest_release_url = None;
                            self.update_check_error = None;
                        }
                        Err(err) => {
                            self.update_check_error = Some(err);
                        }
                    }
                }
                WorkerResponse::Error(err) => {
                    tracing::error!("Worker error: {}", err);
                    self.last_worker_error = Some(err);
                }
            }
        }
    }

    fn record_hw_event(&mut self, event: SimulationEvent) {
        self.hw_event_seq += 1;
        self.hardware_events.push(SimulationEventRecord {
            seq_id: self.hw_event_seq,
            event,
            source_category: DataSource::Hardware,
            recorded_at: chrono::Utc::now(),
        });
    }

    fn rf_cfg_command(&self) -> String {
        let freq_mhz = if self.hw_regional_band.starts_with("US915")
            || self.hw_regional_band.starts_with("AU915")
        {
            915
        } else if self.hw_regional_band.starts_with("AS923") {
            923
        } else if self.hw_regional_band.starts_with("IN865") {
            865
        } else if self.hw_regional_band.starts_with("CN470") {
            470
        } else {
            868
        };
        format!("AT+TEST=RFCFG,{},SF7,125,8,8,14,ON,OFF,OFF", freq_mhz)
    }

    fn arm_node_test_mode(&mut self, is_node1: bool, start_rx: bool) {
        let rf_cfg = self.rf_cfg_command();
        let send_cmd = |cmd: String| {
            if is_node1 {
                let _ = self.tx_worker.send(WorkerCommand::SendHardwareCommand {
                    raw: cmd,
                    confirmed: true,
                });
            } else {
                let _ = self
                    .tx_worker
                    .send(WorkerCommand::SendSecondaryHardwareCommand {
                        raw: cmd,
                        confirmed: true,
                    });
            }
        };
        let was_rx = if is_node1 {
            self.node1_rx_armed
        } else {
            self.node2_rx_armed
        };
        if was_rx {
            send_cmd("AT".to_string());
            if is_node1 {
                self.node1_rx_armed = false;
            } else {
                self.node2_rx_armed = false;
            }
        }
        let already_test = if is_node1 {
            self.node1_test_mode_armed
        } else {
            self.node2_test_mode_armed
        };
        if !already_test {
            send_cmd("AT+MODE=TEST".to_string());
            send_cmd(rf_cfg);
            if is_node1 {
                self.node1_test_mode_armed = true;
            } else {
                self.node2_test_mode_armed = true;
            }
        }
        if start_rx {
            send_cmd("AT+TEST=RXLRPKT".to_string());
            if is_node1 {
                self.node1_rx_armed = true;
            } else {
                self.node2_rx_armed = true;
            }
        }
    }

    fn send_comm_packet(&mut self, seq: u32, bytes: &[u8]) {
        let now_label = Local::now().format("%H:%M:%S").to_string();
        let preview = String::from_utf8_lossy(bytes).into_owned();
        if self.is_simulation_mode {
            let src_id = self
                .topology
                .end_nodes()
                .first()
                .map(|n| n.id)
                .unwrap_or(NodeId(2));
            let _ = self
                .tx_worker
                .send(WorkerCommand::InjectPacket(src_id, preview.clone()));
            self.comm_test.tx_history.push(TxHistoryEntry {
                seq,
                payload_preview: preview,
                status: "Injected (Sim)".to_string(),
                timestamp_label: now_label,
                error: None,
            });
        } else if !self.hardware_connected && !self.secondary_hardware_connected {
            self.comm_test.tx_history.push(TxHistoryEntry {
                seq,
                payload_preview: preview,
                status: "Failed".to_string(),
                timestamp_label: now_label,
                error: Some("No Wio-E5 hardware connected".to_string()),
            });
        } else {
            let use_node1 = self.hardware_connected && self.comm_test.node1_role.can_tx();
            let use_node2 = !use_node1
                && self.secondary_hardware_connected
                && self.comm_test.node2_role.can_tx();

            if !use_node1 && !use_node2 {
                self.comm_test.tx_history.push(TxHistoryEntry {
                    seq,
                    payload_preview: preview,
                    status: "Blocked".to_string(),
                    timestamp_label: now_label,
                    error: Some("Connected Wio-E5 node(s) set to RX-only mode".to_string()),
                });
                return;
            }

            let (supports_raw_lora_test, supports_lorawan_at, readiness) = if use_node1 {
                (
                    self.device_info.capabilities.supports_raw_lora_test,
                    self.device_info.capabilities.supports_lorawan_at,
                    radwio_hardware::evaluate_rf_readiness(
                        &self.device_info,
                        &self.hw_regional_band,
                        self.hw_antenna_verified,
                    ),
                )
            } else {
                (
                    self.secondary_device_info
                        .capabilities
                        .supports_raw_lora_test,
                    self.secondary_device_info.capabilities.supports_lorawan_at,
                    radwio_hardware::evaluate_rf_readiness(
                        &self.secondary_device_info,
                        &self.hw_regional_band,
                        self.hw_antenna_verified,
                    ),
                )
            };
            if !supports_raw_lora_test && !supports_lorawan_at {
                self.comm_test.tx_history.push(TxHistoryEntry {
                    seq,
                    payload_preview: preview,
                    status: "Blocked".to_string(),
                    timestamp_label: now_label,
                    error: Some("Device capabilities do not support TX commands".to_string()),
                });
                return;
            }
            if !readiness.ready {
                self.comm_test.tx_history.push(TxHistoryEntry {
                    seq,
                    payload_preview: preview,
                    status: "Blocked (RF Gate)".to_string(),
                    timestamp_label: now_label,
                    error: Some(readiness.blockers.join("; ")),
                });
                return;
            }

            let is_safe_str = bytes
                .iter()
                .all(|&b| (32..127).contains(&b) && b != b'"' && b != b',' && b != b'\\');
            let hex_upper: String = bytes.iter().map(|b| format!("{:02X}", b)).collect();
            if supports_raw_lora_test {
                // Ensure TX node is in TEST mode (and leaves RX if listening)
                self.arm_node_test_mode(use_node1, false);
                // Ensure peer RX node (if connected & RX-capable) is listening in RXLRPKT
                if self.comm_test.continuous_rx_enabled {
                    if use_node1
                        && self.secondary_hardware_connected
                        && self.comm_test.node2_role.can_rx()
                        && self
                            .secondary_device_info
                            .capabilities
                            .supports_raw_lora_test
                        && !self.node2_rx_armed
                    {
                        self.arm_node_test_mode(false, true);
                    } else if !use_node1
                        && self.hardware_connected
                        && self.comm_test.node1_role.can_rx()
                        && self.device_info.capabilities.supports_raw_lora_test
                        && !self.node1_rx_armed
                    {
                        self.arm_node_test_mode(true, true);
                    }
                }
            }

            let cmd = if supports_raw_lora_test {
                if is_safe_str {
                    format!("AT+TEST=TXLRSTR,\"{}\"", preview)
                } else {
                    format!("AT+TEST=TXLRPKT,\"{}\"", hex_upper)
                }
            } else {
                format!("AT+MSGHEX=\"{}\"", hex_upper)
            };
            if use_node1 {
                self.node1_rx_armed = false;
                let _ = self.tx_worker.send(WorkerCommand::SendHardwareCommand {
                    raw: cmd,
                    confirmed: true,
                });
            } else {
                self.node2_rx_armed = false;
                let _ = self
                    .tx_worker
                    .send(WorkerCommand::SendSecondaryHardwareCommand {
                        raw: cmd,
                        confirmed: true,
                    });
            }
            let node_label = if use_node1 {
                self.hw_topology
                    .get_node(NodeId(1))
                    .map(|n| n.name.clone())
                    .unwrap_or_else(|| unique_hw_node_name(&self.serial_port, 1))
            } else {
                self.hw_topology
                    .get_node(NodeId(2))
                    .map(|n| n.name.clone())
                    .unwrap_or_else(|| unique_hw_node_name(&self.secondary_serial_port, 2))
            };
            self.comm_test.tx_history.push(TxHistoryEntry {
                seq,
                payload_preview: preview,
                status: format!("Sent ({})", node_label),
                timestamp_label: now_label,
                error: None,
            });
            let src_id = if use_node1 { NodeId(1) } else { NodeId(2) };
            let dst_id = if use_node1 { NodeId(2) } else { NodeId(1) };
            // In separate-PC mode, the peer radio isn't attached over local USB; show it as a
            // Configured remote peer so both devices appear in the topology (upgraded to Observed on RX).
            if self.hw_topology.get_node(dst_id).is_none() {
                self.ensure_remote_hw_peer(dst_id, None, NodeRole::EndNode, false);
            }
            self.record_hw_event(SimulationEvent::TransmissionStarted {
                packet_id: PacketId::new_v4(),
                source_id: src_id,
                destination_id: dst_id,
                airtime_ms: 0.0,
                timestamp_ms: chrono::Utc::now().timestamp_millis().max(0) as u64,
            });
        }
    }

    fn drive_comm_test_and_ping(&mut self) {
        let rf_ready = self.hw_antenna_verified
            && self.hw_regional_band != "Unspecified — Check Local Allocation";

        if self.comm_test.apply_node1_role {
            self.comm_test.apply_node1_role = false;
            self.record_hw_event(SimulationEvent::NodeStatusChanged {
                node_id: NodeId(1),
                old_status: NodeStatus::Active,
                new_status: if self.comm_test.node1_role.can_rx()
                    || self.comm_test.node1_role.can_tx()
                {
                    NodeStatus::Active
                } else {
                    NodeStatus::Sleeping
                },
                timestamp_ms: chrono::Utc::now().timestamp_millis().max(0) as u64,
            });
            if self.hardware_connected && self.device_info.capabilities.supports_raw_lora_test {
                if self.comm_test.node1_role.can_rx() {
                    self.arm_node_test_mode(true, true);
                } else if self.node1_rx_armed {
                    let _ = self.tx_worker.send(WorkerCommand::SendHardwareCommand {
                        raw: "AT".to_string(),
                        confirmed: false,
                    });
                    self.node1_rx_armed = false;
                }
            } else {
                self.node1_rx_armed = false;
            }
        }
        if self.comm_test.apply_node2_role {
            self.comm_test.apply_node2_role = false;
            self.record_hw_event(SimulationEvent::NodeStatusChanged {
                node_id: NodeId(2),
                old_status: NodeStatus::Active,
                new_status: if self.comm_test.node2_role.can_rx()
                    || self.comm_test.node2_role.can_tx()
                {
                    NodeStatus::Active
                } else {
                    NodeStatus::Sleeping
                },
                timestamp_ms: chrono::Utc::now().timestamp_millis().max(0) as u64,
            });
            if self.secondary_hardware_connected
                && self
                    .secondary_device_info
                    .capabilities
                    .supports_raw_lora_test
            {
                if self.comm_test.node2_role.can_rx() {
                    self.arm_node_test_mode(false, true);
                } else if self.node2_rx_armed {
                    let _ = self
                        .tx_worker
                        .send(WorkerCommand::SendSecondaryHardwareCommand {
                            raw: "AT".to_string(),
                            confirmed: false,
                        });
                    self.node2_rx_armed = false;
                }
            } else {
                self.node2_rx_armed = false;
            }
        }

        if rf_ready && self.comm_test.continuous_rx_enabled {
            if self.hardware_connected
                && self.comm_test.node1_role.can_rx()
                && !self.comm_test.node1_role.can_tx()
                && self.device_info.capabilities.supports_raw_lora_test
                && !self.node1_rx_armed
            {
                self.arm_node_test_mode(true, true);
            }
            if self.secondary_hardware_connected
                && self.comm_test.node2_role.can_rx()
                && (!self.comm_test.node2_role.can_tx() || self.hardware_connected)
                && self
                    .secondary_device_info
                    .capabilities
                    .supports_raw_lora_test
                && !self.node2_rx_armed
            {
                self.arm_node_test_mode(false, true);
            }
        }
        if self.comm_test.trigger_clear_history {
            self.comm_test.trigger_clear_history = false;
            self.comm_test.tx_history.clear();
            self.comm_test.ping_samples.clear();
            self.comm_test.expected_packets_override = None;
        }
        if self.comm_test.trigger_stop_burst {
            self.comm_test.trigger_stop_burst = false;
            self.comm_test.burst_remaining = 0;
            self.comm_tx_next_at = None;
        }
        if self.comm_test.trigger_send_once {
            self.comm_test.trigger_send_once = false;
            if let Ok(bytes) = self.comm_test.decoded_payload() {
                let seq = self.comm_test.next_seq;
                self.comm_test.next_seq = self.comm_test.next_seq.saturating_add(1);
                self.send_comm_packet(seq, &bytes);
            }
        }
        if self.comm_test.trigger_start_burst {
            self.comm_test.trigger_start_burst = false;
            self.comm_test.burst_remaining = self.comm_test.packet_count;
            self.comm_test.expected_packets_override = Some(self.comm_test.packet_count as u64);
            self.comm_tx_next_at = Some(Instant::now());
        }
        if self.comm_test.burst_remaining > 0 {
            if let Some(due) = self.comm_tx_next_at {
                if Instant::now() >= due {
                    if let Ok(bytes) = self.comm_test.decoded_payload() {
                        let seq = self.comm_test.next_seq;
                        self.comm_test.next_seq = self.comm_test.next_seq.saturating_add(1);
                        self.send_comm_packet(seq, &bytes);
                    }
                    self.comm_test.burst_remaining -= 1;
                    if self.comm_test.burst_remaining > 0 {
                        self.comm_tx_next_at = Some(
                            Instant::now()
                                + std::time::Duration::from_millis(self.comm_test.interval_ms),
                        );
                    } else {
                        self.comm_tx_next_at = None;
                    }
                }
            }
        }

        if self.comm_test.trigger_run_ping {
            self.comm_test.trigger_run_ping = false;
            self.ping_remaining = self.comm_test.ping_count;
            self.comm_test.ping_in_flight = true;
        }

        if let Some((seq, sent_at, ref token)) = self.ping_pending.clone() {
            let active_pkts = if self.is_simulation_mode {
                &self.packets
            } else {
                &self.hardware_packets
            };
            let matched = active_pkts.iter().any(|pk| {
                pk.payload_preview.contains(token)
                    && (pk.status == PacketStatus::Delivered || pk.source == DataSource::Hardware)
            });
            if matched {
                let rtt_ms = sent_at.elapsed().as_secs_f64() * 1000.0;
                self.comm_test.ping_samples.push(PingSample {
                    seq,
                    sent_at_ms: self.virtual_time_ms,
                    rtt_ms: Some(rtt_ms),
                    timed_out: false,
                    failed: false,
                    error: None,
                });
                self.ping_pending = None;
            } else if sent_at.elapsed().as_millis() as u64 >= self.comm_test.ping_timeout_ms {
                self.comm_test.ping_samples.push(PingSample {
                    seq,
                    sent_at_ms: self.virtual_time_ms,
                    rtt_ms: None,
                    timed_out: true,
                    failed: false,
                    error: Some("Ping timed out".to_string()),
                });
                self.ping_pending = None;
            }
        }

        if self.ping_pending.is_none() && self.ping_remaining > 0 {
            let seq = self.comm_test.next_seq;
            self.comm_test.next_seq = self.comm_test.next_seq.saturating_add(1);
            let token = format!("PING:{}", seq);
            self.send_comm_packet(seq, token.as_bytes());
            if let Some(last) = self.comm_test.tx_history.last() {
                if let Some(ref err) = last.error {
                    self.comm_test.ping_samples.push(PingSample {
                        seq,
                        sent_at_ms: self.virtual_time_ms,
                        rtt_ms: None,
                        timed_out: false,
                        failed: true,
                        error: Some(err.clone()),
                    });
                } else {
                    self.ping_pending = Some((seq, Instant::now(), token));
                    // Switch ping sender into RXLRPKT to listen for PONG reply (matching Wio-E5 Studio)
                    if !self.is_simulation_mode
                        && self.hardware_connected
                        && self.comm_test.node1_role.can_tx()
                        && self.device_info.capabilities.supports_raw_lora_test
                    {
                        self.arm_node_test_mode(true, true);
                    }
                }
            }
            self.ping_remaining -= 1;
            if self.ping_remaining == 0 && self.ping_pending.is_none() {
                self.comm_test.ping_in_flight = false;
            }
        } else if self.ping_pending.is_none() && self.ping_remaining == 0 {
            self.comm_test.ping_in_flight = false;
        }
    }

    fn ensure_remote_hw_peer(
        &mut self,
        peer_id: NodeId,
        label: Option<String>,
        role: NodeRole,
        observed_via_rx: bool,
    ) {
        // Never duplicate a node already bound to a local USB serial port.
        let is_local = self.hw_topology.get_node(peer_id).is_some_and(|n| {
            n.hardware_binding
                .as_ref()
                .is_some_and(|hb| hb.port_path != REMOTE_RF_PORT_LABEL)
        });
        if is_local {
            return;
        }
        let default_label = format!("Remote-Node-{}", peer_id.0);
        let entry = self
            .remote_hw_peers
            .entry(peer_id)
            .or_insert_with(|| RemotePeerInfo {
                label: label.clone().unwrap_or(default_label),
                role,
                observed_via_rx,
                packets_sent: 0,
                packets_received: 0,
                last_activity_label: None,
            });
        if let Some(custom_lbl) = label {
            if !custom_lbl.trim().is_empty() {
                entry.label = custom_lbl.trim().to_string();
            }
        }
        if observed_via_rx {
            entry.observed_via_rx = true;
        }
        self.rebuild_hardware_topology();
    }

    fn rebuild_hardware_topology(&mut self) {
        let mut topo = NetworkTopology::new(NodeId(1));
        topo.name = "Physical Hardware Topology".to_string();
        topo.is_mesh = false;

        // Preserve any existing user-configured canvas positions, notes, groups, and physical deployment data
        let prev_nodes = self.hw_topology.nodes.clone();
        let prev_links = self.hw_topology.links.clone();
        topo.visual_config = self.hw_topology.visual_config.clone();

        let make_binding = |port: &str,
                            connected: bool,
                            info: &WioE5DeviceInfo,
                            dev_id: Option<uuid::Uuid>,
                            existing_observed: bool|
         -> HardwareNodeBinding {
            let caps = if info.capabilities.supports_raw_lora_test {
                "AT+TEST + LoRaWAN"
            } else if info.capabilities.supports_lorawan_at {
                "LoRaWAN AT only"
            } else {
                "Unknown"
            };
            HardwareNodeBinding {
                device_record_id: dev_id,
                port_path: port.to_string(),
                profile_label: info.profile.label().to_string(),
                firmware: info.firmware.clone(),
                dev_addr: info.dev_addr.clone(),
                dev_eui: info.dev_eui.clone(),
                connection_state_label: if connected {
                    info.connection_state.label().to_string()
                } else {
                    "Disconnected".to_string()
                },
                capabilities_summary: caps.to_string(),
                operating_mode: info.mode.clone(),
                regional_band: info.region.clone(),
                supports_raw_lora: Some(info.capabilities.supports_raw_lora_test),
                supports_lorawan: Some(info.capabilities.supports_lorawan_at),
                battery_mv: None,
                last_activity_label: None,
                link_observed: existing_observed,
            }
        };

        let mut next_id = 1u32;
        let mut gw_assigned = false;

        // 1. Registered devices (persisted in SQLite, separate from transient canvas coordinates)
        for dev in &self.registered_devices {
            if !dev.in_topology {
                continue;
            }
            let nid = dev.assigned_node_id.unwrap_or_else(|| {
                let id = NodeId(next_id);
                next_id += 1;
                id
            });
            next_id = next_id.max(nid.0 + 1);

            let prev = prev_nodes.get(&nid);
            let pos = prev.map(|p| p.position).unwrap_or_else(|| {
                let idx = topo.nodes.len() as f32;
                if dev.logical_role == NodeRole::Gateway {
                    (350.0, 250.0)
                } else {
                    let ang = (idx * 75.0).to_radians();
                    (350.0 + 170.0 * ang.cos(), 250.0 + 170.0 * ang.sin())
                }
            });

            let mut node = match dev.logical_role {
                NodeRole::Gateway => {
                    gw_assigned = true;
                    topo.coordinator_id = nid;
                    Node::new_gateway(nid.0, &dev.label, pos)
                }
                NodeRole::Relay => Node::new_relay(nid.0, &dev.label, pos),
                NodeRole::EndNode => Node::new_end_node(nid.0, &dev.label, pos),
                NodeRole::Unknown => Node::new_unknown_hardware(nid.0, &dev.label, pos),
            };
            node.source_kind = DataSource::Hardware;
            node.notes = dev.notes.clone();
            if let Some(p) = prev {
                node.group = p.group.clone();
                if !p.notes.is_empty() {
                    node.notes = p.notes.clone();
                }
                node.physical_deployment = p.physical_deployment.clone();
                node.packets_sent = p.packets_sent;
                node.packets_received = p.packets_received;
            }

            let is_primary = !self.serial_port.is_empty() && dev.port_path == self.serial_port;
            let is_secondary = !self.secondary_serial_port.is_empty()
                && dev.port_path == self.secondary_serial_port;
            let (connected, info_ref) = if is_primary {
                (self.hardware_connected, &self.device_info)
            } else if is_secondary {
                (
                    self.secondary_hardware_connected,
                    &self.secondary_device_info,
                )
            } else {
                (false, &WioE5DeviceInfo::default())
            };

            node.status = if connected
                && (info_ref.connection_state.is_healthy()
                    || node.packets_sent > 0
                    || node.packets_received > 0)
            {
                NodeStatus::Active
            } else if connected {
                NodeStatus::Sleeping
            } else {
                NodeStatus::Offline
            };
            let existing_observed = prev
                .and_then(|p| p.hardware_binding.as_ref())
                .is_some_and(|hb| hb.link_observed);
            node.hardware_binding = Some(make_binding(
                &dev.port_path,
                connected,
                info_ref,
                Some(dev.id),
                existing_observed,
            ));
            topo.nodes.insert(nid, node);
        }

        // 2. Auto-map active connected USB serial ports if not already mapped by a registered device
        let already_mapped = |port: &str, nodes: &std::collections::BTreeMap<NodeId, Node>| {
            nodes.values().any(|n| {
                n.hardware_binding
                    .as_ref()
                    .is_some_and(|hb| hb.port_path == port)
            })
        };

        if self.hardware_connected
            && !self.serial_port.is_empty()
            && !already_mapped(&self.serial_port, &topo.nodes)
        {
            let nid = NodeId(next_id);
            next_id += 1;
            let prev = prev_nodes.get(&nid);
            let pos = prev.map(|p| p.position).unwrap_or(
                if self.secondary_hardware_connected || !self.remote_hw_peers.is_empty() {
                    (240.0, 250.0)
                } else {
                    (350.0, 250.0)
                },
            );
            let primary_default = unique_hw_node_name(&self.serial_port, nid.0);
            let prev_name_unique = prev
                .map(|p| p.name.as_str())
                .filter(|name| !topo.nodes.values().any(|n| n.name == *name));
            let display_name = prev_name_unique
                .filter(|n| !n.starts_with("Wio-Node-"))
                .unwrap_or(&primary_default);
            let mut node = if !gw_assigned {
                topo.coordinator_id = nid;
                Node::new_gateway(nid.0, display_name, pos)
            } else {
                Node::new_end_node(nid.0, display_name, pos)
            };
            node.source_kind = DataSource::Hardware;
            let existing_observed = prev
                .and_then(|p| p.hardware_binding.as_ref())
                .is_some_and(|hb| hb.link_observed);
            node.packets_sent = prev.map(|p| p.packets_sent).unwrap_or(0);
            node.packets_received = prev.map(|p| p.packets_received).unwrap_or(0);
            node.status = if self.device_info.connection_state.is_healthy()
                || existing_observed
                || node.packets_sent > 0
                || node.packets_received > 0
            {
                NodeStatus::Active
            } else {
                NodeStatus::Sleeping
            };
            node.hardware_binding = Some(make_binding(
                &self.serial_port,
                true,
                &self.device_info,
                None,
                existing_observed,
            ));
            topo.nodes.insert(nid, node);
        }

        if self.secondary_hardware_connected
            && !self.secondary_serial_port.is_empty()
            && !already_mapped(&self.secondary_serial_port, &topo.nodes)
        {
            let nid = NodeId(next_id);
            let prev = prev_nodes.get(&nid);
            let pos = prev.map(|p| p.position).unwrap_or((460.0, 250.0));
            let sec_default = unique_hw_node_name(&self.secondary_serial_port, nid.0);
            let prev_name_unique = prev
                .map(|p| p.name.as_str())
                .filter(|name| !topo.nodes.values().any(|n| n.name == *name));
            let display_name = prev_name_unique
                .filter(|n| !n.starts_with("Wio-Node-"))
                .unwrap_or(&sec_default);
            let mut node = Node::new_end_node(nid.0, display_name, pos);
            node.source_kind = DataSource::Hardware;
            let existing_observed = prev
                .and_then(|p| p.hardware_binding.as_ref())
                .is_some_and(|hb| hb.link_observed);
            node.packets_sent = prev.map(|p| p.packets_sent).unwrap_or(0);
            node.packets_received = prev.map(|p| p.packets_received).unwrap_or(0);
            node.status = if self.secondary_device_info.connection_state.is_healthy()
                || existing_observed
                || node.packets_sent > 0
                || node.packets_received > 0
            {
                NodeStatus::Active
            } else {
                NodeStatus::Sleeping
            };
            node.hardware_binding = Some(make_binding(
                &self.secondary_serial_port,
                true,
                &self.secondary_device_info,
                None,
                existing_observed,
            ));
            topo.nodes.insert(nid, node);
        }

        // 3. Remote RF peers (devices connected on separate PCs, linked over LoRa RF)
        let remote_ids: Vec<NodeId> = self.remote_hw_peers.keys().copied().collect();
        for peer_id in remote_ids {
            if topo.nodes.contains_key(&peer_id) {
                continue;
            }
            let Some(peer) = self.remote_hw_peers.get(&peer_id) else {
                continue;
            };
            let prev = prev_nodes.get(&peer_id);
            let pos = prev.map(|p| p.position).unwrap_or_else(|| {
                let total_after = topo.nodes.len() + 1;
                if total_after == 2 {
                    (460.0, 250.0)
                } else {
                    let idx = topo.nodes.len() as f32;
                    let ang = (idx * 75.0).to_radians();
                    (350.0 + 170.0 * ang.cos(), 250.0 + 170.0 * ang.sin())
                }
            });
            let mut node = match peer.role {
                NodeRole::Gateway => Node::new_gateway(peer_id.0, &peer.label, pos),
                NodeRole::Relay => Node::new_relay(peer_id.0, &peer.label, pos),
                NodeRole::EndNode => Node::new_end_node(peer_id.0, &peer.label, pos),
                NodeRole::Unknown => Node::new_unknown_hardware(peer_id.0, &peer.label, pos),
            };
            node.source_kind = DataSource::Hardware;
            node.status =
                if peer.observed_via_rx || peer.packets_sent > 0 || peer.packets_received > 0 {
                    NodeStatus::Active
                } else {
                    NodeStatus::Sleeping
                };
            node.packets_sent = prev.map(|p| p.packets_sent).unwrap_or(peer.packets_sent);
            node.packets_received = prev
                .map(|p| p.packets_received)
                .unwrap_or(peer.packets_received);
            if let Some(p) = prev {
                node.group = p.group.clone();
                node.notes = p.notes.clone();
                node.physical_deployment = p.physical_deployment.clone();
            }
            node.hardware_binding = Some(HardwareNodeBinding {
                device_record_id: None,
                port_path: REMOTE_RF_PORT_LABEL.to_string(),
                profile_label: "Wio-E5 Remote Peer".to_string(),
                firmware: None,
                dev_addr: None,
                dev_eui: None,
                connection_state_label: if peer.observed_via_rx {
                    "Observed via RF".to_string()
                } else {
                    "Remote Peer (Configured)".to_string()
                },
                capabilities_summary: "Connected on separate PC (LoRa RF link)".to_string(),
                operating_mode: Some("RF Peer".to_string()),
                regional_band: None,
                supports_raw_lora: Some(true),
                supports_lorawan: None,
                battery_mv: None,
                last_activity_label: peer.last_activity_label.clone(),
                link_observed: peer.observed_via_rx,
            });
            topo.nodes.insert(peer_id, node);
        }

        // Preserve Configured and Observed links whose endpoints still exist
        for link in prev_links {
            if topo.nodes.contains_key(&link.source) && topo.nodes.contains_key(&link.destination) {
                topo.links.push(link);
            }
        }
        // If exactly 1 local node sits at the old solo center (350,250) and a remote peer just appeared,
        // nudge it left to (240,250) so both devices sit clearly side by side.
        if prev_nodes.len() == 1 && topo.nodes.len() == 2 {
            let coord_id = topo.coordinator_id;
            if let Some(gw) = topo.nodes.get_mut(&coord_id) {
                if (gw.position.0 - 350.0).abs() < 1.0 && (gw.position.1 - 250.0).abs() < 1.0 {
                    gw.position = (240.0, 250.0);
                }
            }
        }
        // Ensure a Configured star edge when primary+secondary or remote peers exist without explicit link yet
        if topo.links.is_empty() && topo.nodes.len() >= 2 {
            let coord_id = topo.coordinator_id;
            let others: Vec<NodeId> = topo
                .nodes
                .keys()
                .copied()
                .filter(|&id| id != coord_id)
                .collect();
            for other in others {
                topo.add_configured_link(
                    other,
                    coord_id,
                    LinkDirection::Bidirectional,
                    LinkRelationship::Configured,
                );
            }
        }

        self.hw_topology = topo;
    }

    fn collect_diagnostics(&self, link_snap: &LinkAnalyticsSnapshot) -> Vec<DiagnosticEntry> {
        let mut out = Vec::new();
        if let Some(ref err) = self.last_worker_error {
            out.push(DiagnosticEntry {
                category: "Worker".to_string(),
                severity: DiagnosticSeverity::Error,
                message: err.clone(),
                source: "Runtime".to_string(),
            });
        }
        if let Some(ref err) = self.hardware_error {
            out.push(DiagnosticEntry {
                category: "Serial".to_string(),
                severity: DiagnosticSeverity::Error,
                message: err.clone(),
                source: "Node 1".to_string(),
            });
        }
        if let Some(ref err) = self.secondary_hardware_error {
            out.push(DiagnosticEntry {
                category: "Serial".to_string(),
                severity: DiagnosticSeverity::Error,
                message: err.clone(),
                source: "Node 2".to_string(),
            });
        }
        if !self.is_simulation_mode {
            if self.hardware_connected && !self.device_info.capabilities.supports_raw_lora_test {
                out.push(DiagnosticEntry {
                    category: "Capability".to_string(),
                    severity: DiagnosticSeverity::Warn,
                    message:
                        "AT+TEST raw LoRa unsupported on Node 1 firmware; restricted to LoRaWAN AT."
                            .to_string(),
                    source: "Hardware".to_string(),
                });
            }
            for entry in self.hardware_logs.iter().rev().take(20) {
                if entry.direction == "ERR" {
                    out.push(DiagnosticEntry {
                        category: "AT Error".to_string(),
                        severity: DiagnosticSeverity::Warn,
                        message: entry.text.clone(),
                        source: "Node 1".to_string(),
                    });
                }
            }
            for entry in self.secondary_hardware_logs.iter().rev().take(20) {
                if entry.direction == "ERR" {
                    out.push(DiagnosticEntry {
                        category: "AT Error".to_string(),
                        severity: DiagnosticSeverity::Warn,
                        message: entry.text.clone(),
                        source: "Node 2".to_string(),
                    });
                }
            }
        }
        if link_snap.missing_sequence_count > 0 {
            out.push(DiagnosticEntry {
                category: "Sequence Gap".to_string(),
                severity: DiagnosticSeverity::Warn,
                message: format!(
                    "{} missing sequence number(s) detected across active links.",
                    link_snap.missing_sequence_count
                ),
                source: if self.is_simulation_mode {
                    "Simulation"
                } else {
                    "Hardware"
                }
                .to_string(),
            });
        }
        for (lid, m) in &link_snap.directional {
            if m.is_stale {
                out.push(DiagnosticEntry {
                    category: "Stale Link".to_string(),
                    severity: DiagnosticSeverity::Warn,
                    message: format!("Link {lid} has no recent packet activity."),
                    source: m
                        .source
                        .map(|s| s.as_str())
                        .unwrap_or("Telemetry")
                        .to_string(),
                });
            }
        }
        out
    }

    fn export_session_csv(&mut self) {
        if let Err(e) = std::fs::create_dir_all("exports") {
            self.export_status = Some(format!("Failed to create exports directory: {}", e));
            return;
        }
        let stamp = Local::now().format("%Y%m%d_%H%M%S");
        if self.is_simulation_mode {
            let path = format!("exports/sim_packets_{}.csv", stamp);
            let mut csv = String::from(sim_packet_csv_header());
            for pk in &self.packets {
                csv.push_str(&sim_packet_csv_row(pk));
            }
            match std::fs::write(&path, csv) {
                Ok(()) => self.export_status = Some(format!("Exported CSV -> {}", path)),
                Err(e) => self.export_status = Some(format!("Export failed: {}", e)),
            }
        } else {
            let mut exported_paths = Vec::new();
            if !self.hardware_logs.is_empty() {
                let path = format!("exports/hardware_logs_{}.csv", stamp);
                let mut csv = String::from(hardware_log_csv_header());
                for entry in &self.hardware_logs {
                    csv.push_str(&hardware_log_csv_row(entry));
                }
                if let Err(e) = std::fs::write(&path, csv) {
                    self.export_status = Some(format!("Export failed: {}", e));
                    return;
                }
                exported_paths.push(path);
            }
            if !self.hardware_packets.is_empty() {
                let path = format!("exports/hardware_rx_packets_{}.csv", stamp);
                let mut csv = String::from(hardware_rx_csv_header());
                for pk in &self.hardware_packets {
                    csv.push_str(&hardware_rx_csv_row(pk));
                }
                if let Err(e) = std::fs::write(&path, csv) {
                    self.export_status = Some(format!("Export failed: {}", e));
                    return;
                }
                exported_paths.push(path);
            }
            self.export_status = Some(format!("Exported HW CSV -> {}", exported_paths.join(", ")));
        }
    }

    fn export_session_markdown(&mut self) {
        if let Err(e) = std::fs::create_dir_all("exports") {
            self.export_status = Some(format!("Failed to create exports directory: {}", e));
            return;
        }
        let stamp = Local::now().format("%Y%m%d_%H%M%S");
        let path = format!("exports/report_{}.md", stamp);
        let mut md = String::new();
        md.push_str("# radwio Engineering Report\n\n");
        md.push_str(&format!(
            "- **Generated:** {}\n- **Session Mode:** {}\n\n",
            Local::now().to_rfc3339(),
            if self.is_simulation_mode {
                "Simulation (Virtual Discrete-Event Engine)"
            } else {
                "Hardware (Physical Wio-E5 Interface)"
            }
        ));

        if self.is_simulation_mode {
            let analytics = NetworkAnalytics::compute(
                &self.topology,
                &self.packets,
                &self.events,
                self.virtual_time_ms,
                DataSource::Simulation,
            );
            md.push_str("## Simulation Configuration & Assumptions\n\n");
            md.push_str(&format!(
                "- **RNG Seed:** `{}`\n- **Topology Mode:** {}\n- **Virtual Time:** `{} ms`\n- **Collision Modeling:** {} (Capture: {}, threshold {:.1} dB)\n- **ACK / Retries:** {} (max retries {}, timeout {} ms)\n- **Mesh Routing:** {} (max hops {})\n- **Channel Model:** Path-loss exponent `{:.2}`, Rayleigh/shadow fading std `{:.1} dB`\n\n",
                self.seed,
                if self.topology.is_mesh { "Multi-Hop Mesh" } else { "Star" },
                self.virtual_time_ms,
                self.sim_config.collision_modeling,
                self.sim_config.capture_effect,
                self.sim_config.capture_threshold_db,
                self.sim_config.acks_enabled,
                self.sim_config.max_retries,
                self.sim_config.ack_timeout_ms,
                self.sim_config.mesh_routing_enabled,
                self.sim_config.max_hops,
                self.sim_config.path_loss_exponent,
                self.sim_config.fading_std_db,
            ));

            md.push_str("## Network Performance Summary\n\n");
            md.push_str(&format!(
                "- **Total Packets:** {}\n- **Delivered:** {} ({:.1}% PDR)\n- **Collisions:** {} | **Sensitivity Drops:** {} | **Route/Hop Drops:** {} | **Timeouts:** {} | **Channel Loss:** {}\n- **Retries:** {} | **Duplicates Filtered:** {} | **Mesh Relays:** {} | **ACKs RX:** {}\n- **Latency:** avg `{:.1} ms` (min `{:.1} ms`, max `{:.1} ms`)\n\n",
                analytics.packet_stats.total_transmitted,
                analytics.packet_stats.total_received,
                analytics.packet_stats.delivery_ratio * 100.0,
                analytics.loss_breakdown.collision,
                analytics.loss_breakdown.sensitivity_or_snr,
                analytics.loss_breakdown.routing_or_hop_limit,
                analytics.loss_breakdown.ack_timeout,
                analytics.loss_breakdown.channel_loss,
                analytics.total_retries,
                analytics.total_duplicates,
                analytics.total_forwards,
                analytics.ack_received_count,
                analytics.packet_stats.average_latency_ms,
                analytics.packet_stats.min_latency_ms,
                analytics.packet_stats.max_latency_ms,
            ));

            md.push_str("### Per-Node Metrics\n\n");
            md.push_str("| Node | Role | TX | RX | FWD | Retries | Airtime (ms) | Duty Cycle | PDR |\n| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |\n");
            for na in &analytics.per_node {
                md.push_str(&format!(
                    "| {} ({}) | {:?} | {} | {} | {} | {} | {:.1} | {:.2}% | {:.1}% |\n",
                    na.name,
                    na.node_id,
                    na.role,
                    na.packets_sent,
                    na.packets_received,
                    na.packets_forwarded,
                    na.retries,
                    na.airtime_ms,
                    na.duty_cycle_pct,
                    na.delivery_ratio * 100.0
                ));
            }
            md.push('\n');
        } else {
            md.push_str("## Physical Hardware Session (`DataSource::Hardware`)\n\n");
            md.push_str(&format!(
                "- **Connected:** {}\n- **Port / Baud:** `{}` @ `{} bps`\n- **Selected Regional Plan:** `{}`\n- **Firmware / DevAddr / Mode / Region / DR:** `{}` / `{}` / `{}` / `{}` / `{}`\n- **Captured Air RX Frames:** `{}`\n\n",
                self.hardware_connected,
                if self.serial_port.is_empty() { "None" } else { &self.serial_port },
                self.baud_rate,
                self.hw_regional_band,
                self.device_info.firmware.as_deref().unwrap_or("—"),
                self.device_info.dev_addr.as_deref().unwrap_or("—"),
                self.device_info.mode.as_deref().unwrap_or("—"),
                self.device_info.region.as_deref().unwrap_or("—"),
                self.device_info.data_rate.as_deref().unwrap_or("—"),
                self.hardware_packets.len(),
            ));
            if !self.hardware_packets.is_empty() {
                md.push_str("| Seq | Src | Dst | RSSI (dBm) | SNR (dB) | Payload |\n| ---: | --- | --- | ---: | ---: | --- |\n");
                for pk in &self.hardware_packets {
                    md.push_str(&format!(
                        "| #{} | {} | {} | {} | {} | {} |\n",
                        pk.header.sequence_number,
                        pk.header.source_id,
                        pk.header.destination_id,
                        pk.rssi_dbm
                            .map(|v| format!("{:.1}", v))
                            .unwrap_or_else(|| "—".into()),
                        pk.snr_db
                            .map(|v| format!("{:.1}", v))
                            .unwrap_or_else(|| "—".into()),
                        pk.payload_preview,
                    ));
                }
                md.push('\n');
            }
        }

        if let Some(ref ds) = self.ppk2_dataset {
            md.push_str("## Attached Power Measurement (`DataSource::ImportedMeasurement`)\n\n");
            md.push_str(&format!(
                "- **Dataset:** `{}`\n- **Measured Device:** `{}` @ `{:.2} V`\n- **Samples / Span:** `{}` samples over `{:.3} s`\n- **Current:** Avg `{:.2} mA` | Peak `{:.2} mA` | Min `{:.2} mA`\n- **Integrated Charge / Energy:** `{:.5} mAh` / `{:.5} mWh`\n- **Notes:** {}\n\n",
                ds.name,
                ds.device_name,
                ds.supply_voltage_v,
                ds.sample_count,
                ds.duration_sec,
                ds.average_current_ma,
                ds.max_current_ma,
                ds.min_current_ma,
                ds.total_charge_mah,
                ds.energy_mwh(),
                if ds.notes.is_empty() { "—" } else { &ds.notes },
            ));
        }

        match std::fs::write(&path, md) {
            Ok(()) => self.export_status = Some(format!("Exported Markdown Report -> {}", path)),
            Err(e) => self.export_status = Some(format!("Markdown export error: {}", e)),
        }
    }

    fn export_session_json(&mut self) {
        if let Err(e) = std::fs::create_dir_all("exports") {
            self.export_status = Some(format!("Failed to create exports directory: {}", e));
            return;
        }
        let stamp = Local::now().format("%Y%m%d_%H%M%S");
        let path = format!("exports/session_{}.json", stamp);
        let payload = if self.is_simulation_mode {
            serde_json::json!({
                "source": "Simulation",
                "seed": self.seed,
                "virtual_time_ms": self.virtual_time_ms,
                "stats": self.stats,
                "topology": self.topology,
                "packets": self.packets,
            })
        } else {
            serde_json::json!({
                "source": "Hardware",
                "connected": self.hardware_connected,
                "regional_band": self.hw_regional_band,
                "device_info": self.device_info,
                "hardware_logs": self.hardware_logs,
                "hardware_rx_packets": self.hardware_packets,
                "ppk2_dataset": self.ppk2_dataset,
            })
        };
        match serde_json::to_string_pretty(&payload).map(|s| std::fs::write(&path, s)) {
            Ok(Ok(())) => self.export_status = Some(format!("Exported JSON -> {}", path)),
            Ok(Err(e)) => self.export_status = Some(format!("Export write error: {}", e)),
            Err(e) => self.export_status = Some(format!("Serialization error: {}", e)),
        }
    }
}

impl eframe::App for RadwioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx();
        Theme::apply_to_ctx(ctx);
        let p = Theme::p();
        // Sync persisted preference when cycled via the TopToolbar theme button.
        let active_mode = Theme::mode();
        if active_mode != self.theme_mode {
            self.theme_mode = active_mode;
            if let Err(err) = paths::save_theme_mode(active_mode) {
                tracing::warn!("Could not persist theme preference: {err}");
            }
        }

        self.poll_worker_responses();
        self.drive_comm_test_and_ping();

        let now = Instant::now();
        let delta_secs = now.duration_since(self.last_frame_time).as_secs_f64();
        self.last_frame_time = now;

        if self.is_simulation_mode && self.playback == PlaybackState::Running {
            let advance_ms = delta_secs * 1000.0 * self.speed_factor;
            self.accumulated_advance_ms += advance_ms;

            if self.accumulated_advance_ms >= 50.0 {
                let step_ms = self.accumulated_advance_ms.floor() as u64;
                self.accumulated_advance_ms -= step_ms as f64;
                let _ = self.tx_worker.send(WorkerCommand::AdvanceTime(step_ms));
            }
            ctx.request_repaint();
        } else if self.hardware_connected
            || self.secondary_hardware_connected
            || self.comm_test.burst_remaining > 0
            || self.comm_test.ping_in_flight
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(80));
        }

        let mut on_reset = false;
        let mut on_run_toggle = false;
        let mut on_stop = false;
        let mut on_add_node = false;
        let mut on_remove_node = false;
        let mut on_configure = false;
        let mut on_export = false;
        let mut on_hw_connect_toggle = false;
        let mut on_hw_refresh_ports = false;
        let mut on_hw_query_info = false;
        let mut on_hw_send_cmd: Option<(String, bool)> = None;
        let mut on_hw_clear_logs = false;
        let mut topology_modified = false;

        let clock_str = if self.is_simulation_mode {
            let total_secs = self.virtual_time_ms / 1000;
            let tenths = (self.virtual_time_ms % 1000) / 100;
            let hours = total_secs / 3600;
            let mins = (total_secs % 3600) / 60;
            let secs = total_secs % 60;
            format!("VIRT {:02}:{:02}:{:02}.{}", hours, mins, secs, tenths)
        } else {
            Local::now().format("LOCAL %H:%M:%S").to_string()
        };

        // 1. TOP PANEL: Breathable Global App Bar (sole Mode Switcher + Run/Stop/Reset + active experiment)
        let prev_mode = self.is_simulation_mode;
        let prev_nav = self.navigation;
        let mut on_top_primary_action = false;
        let mut on_open_experiments = false;
        let has_sim_activity = !self.packets.is_empty() || self.virtual_time_ms > 0;
        let top_frame = egui::Frame::new()
            .fill(p.bg_panel)
            .inner_margin(egui::Margin::symmetric(12, 10));
        egui::Panel::top("top_app_bar")
            .frame(top_frame)
            .min_size(52.0)
            .show(ui, |ui| {
                TopToolbar::show(
                    ui,
                    &mut self.playback,
                    &clock_str,
                    self.hardware_connected,
                    &mut self.is_simulation_mode,
                    &self.current_exp_name,
                    !self.serial_port.trim().is_empty(),
                    has_sim_activity,
                    &mut on_top_primary_action,
                    &mut on_stop,
                    &mut on_reset,
                    &mut on_open_experiments,
                    &mut self.show_left_panel,
                    &mut self.show_right_panel,
                    &mut self.show_bottom_panel,
                );
            });
        if on_open_experiments {
            self.navigation = NavigationSection::Experiments;
        }
        if on_top_primary_action {
            if self.is_simulation_mode {
                on_run_toggle = true;
            } else {
                on_hw_connect_toggle = true;
            }
        }
        // Pause simulation if switching to Hardware Mode so sim never silently mutates background stats,
        // and immediately recompute active session summary stats for the chosen mode.
        if prev_mode != self.is_simulation_mode {
            self.selected_node_id = None;
            self.selected_packet_id = None;
            self.topo_state.selected_link_id = None;
            self.topo_state.multi_selected_nodes.clear();
            self.topo_state.needs_initial_fit = true;
            if !self.is_simulation_mode {
                self.playback = PlaybackState::Paused;
                self.stats = PacketStats::compute_from_packets(&self.hardware_packets);
            } else {
                self.stats = PacketStats::compute_from_packets(&self.packets);
            }
        }

        // 2. BOTTOM STATUS BAR: unique session/engine metadata only (no duplicated KPIs or clock)
        let bot_frame = egui::Frame::new()
            .fill(p.bg_panel)
            .inner_margin(egui::Margin::symmetric(10, 5));
        egui::Panel::bottom("bottom_status_bar")
            .frame(bot_frame)
            .min_size(28.0)
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.add_space(8.0);
                    if self.is_simulation_mode {
                        let topo_kind = if self.topology.is_mesh {
                            "Mesh topology"
                        } else {
                            "Star topology"
                        };
                        let dc_mode = if self.sim_config.enforce_duty_cycle {
                            "DC Enforced"
                        } else {
                            "DC Advisory"
                        };
                        ui.label(
                            RichText::new(format!("Seed: {}", self.seed))
                                .size(12.0)
                                .family(egui::FontFamily::Monospace)
                                .color(p.text_secondary),
                        );
                        ui.add_space(8.0);
                        ui.label(RichText::new("│").size(12.0).color(p.border));
                        ui.add_space(8.0);
                        ui.label(RichText::new(topo_kind).size(12.0).color(p.text_secondary));
                        ui.add_space(8.0);
                        ui.label(RichText::new("│").size(12.0).color(p.border));
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(self.sim_config.regional_band.label())
                                .size(12.0)
                                .color(p.text_secondary),
                        );
                        ui.add_space(8.0);
                        ui.label(RichText::new("│").size(12.0).color(p.border));
                        ui.add_space(8.0);
                        ui.label(RichText::new(dc_mode).size(12.0).color(p.text_secondary));
                    } else {
                        let hw_label =
                            if self.hardware_connected && self.secondary_hardware_connected {
                                format!("{} (+1)", self.serial_port)
                            } else if self.hardware_connected {
                                self.serial_port.clone()
                            } else if self.secondary_hardware_connected {
                                self.secondary_serial_port.clone()
                            } else {
                                "No device".to_string()
                            };
                        ui.label(
                            RichText::new(hw_label)
                                .size(12.0)
                                .family(egui::FontFamily::Monospace)
                                .color(p.text_secondary),
                        );
                        ui.add_space(8.0);
                        ui.label(RichText::new("│").size(12.0).color(p.border));
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!("Baud: {} bps", self.baud_rate))
                                .size(12.0)
                                .family(egui::FontFamily::Monospace)
                                .color(p.text_secondary),
                        );
                    }
                });
            });

        let link_analytics = {
            let (topo_ref, pkts_ref, evs_ref, src_kind, now_ms) = if self.is_simulation_mode {
                (
                    &self.topology,
                    self.packets.as_slice(),
                    self.events.as_slice(),
                    DataSource::Simulation,
                    self.virtual_time_ms,
                )
            } else {
                let now_hw = chrono::Utc::now().timestamp_millis().max(0) as u64;
                (
                    &self.hw_topology,
                    self.hardware_packets.as_slice(),
                    self.hardware_events.as_slice(),
                    DataSource::Hardware,
                    now_hw,
                )
            };
            LinkAnalyticsSnapshot::compute(
                topo_ref,
                pkts_ref,
                evs_ref,
                topo_ref.visual_config.quality_metric,
                src_kind,
                now_ms,
                &self.topo_state.quality_thresholds,
            )
        };
        let diagnostics = self.collect_diagnostics(&link_analytics);

        // 3. LEFT PANEL: Navigation Sidebar
        if self.show_left_panel {
            egui::Panel::left("left_nav_panel")
                .exact_size(220.0)
                .resizable(false)
                .show(ui, |ui| {
                    let active_exp = if self.is_simulation_mode {
                        self.topology.name.as_str()
                    } else {
                        self.hw_topology.name.as_str()
                    };
                    let _ = active_exp;
                    NavigationSidebar::show(
                        ui,
                        &mut self.navigation,
                        &self.current_exp_name,
                        self.is_simulation_mode,
                        self.hardware_connected,
                        &self.serial_port,
                    );
                });
        }

        // 4. RIGHT PANEL: Inspector on non-dashboard views when a node/link/packet is selected
        if self.show_right_panel
            && self.navigation != NavigationSection::Dashboard
            && (self.selected_node_id.is_some()
                || self.topo_state.selected_link_id.is_some()
                || self.selected_packet_id.is_some())
        {
            let inspector_frame = egui::Frame::new()
                .fill(p.bg_panel)
                .inner_margin(egui::Margin::symmetric(14, 10));
            let max_insp_w = (ui.available_width() * 0.40).clamp(260.0, 420.0);
            let min_insp_w = 260.0_f32.min(max_insp_w);
            egui::Panel::right("right_inspector_panel")
                .frame(inspector_frame)
                .default_size(320.0_f32.min(max_insp_w))
                .min_size(min_insp_w)
                .max_size(max_insp_w)
                .resizable(true)
                .show(ui, |ui| {
                    let active_packets = if self.is_simulation_mode {
                        &self.packets
                    } else {
                        &self.hardware_packets
                    };
                    let sel_packet = self
                        .selected_packet_id
                        .and_then(|id| active_packets.iter().find(|p| p.id == id));
                    let active_topo = if self.is_simulation_mode {
                        &mut self.topology
                    } else {
                        &mut self.hw_topology
                    };
                    let insp_actions = RightInspector::show(
                        ui,
                        active_topo,
                        self.selected_node_id,
                        self.topo_state.selected_link_id,
                        sel_packet,
                        &link_analytics,
                        self.is_simulation_mode,
                        &self.device_info,
                        &self.secondary_device_info,
                    );
                    if insp_actions.node_mutated {
                        topology_modified = true;
                    }
                    if let Some(lid) = insp_actions.remove_link {
                        active_topo.remove_link(lid);
                        self.topo_state.selected_link_id = None;
                        topology_modified = true;
                    }
                    if let Some(lid) = insp_actions.toggle_link_active {
                        if let Some(l) = active_topo.links.iter_mut().find(|l| l.id() == lid) {
                            l.active = !l.active;
                            topology_modified = true;
                        }
                    }
                    if let Some(pid) = insp_actions.inspect_packet {
                        self.selected_packet_id = Some(pid);
                        self.selected_node_id = None;
                        self.topo_state.selected_link_id = None;
                    }
                });
        }

        // 5. BOTTOM PANEL: collapsed thin bar when empty; auto-expands on first packet unless overridden.
        if self.show_bottom_panel && self.navigation != NavigationSection::PacketAnalyzer {
            let active_packets = if self.is_simulation_mode {
                &self.packets
            } else {
                &self.hardware_packets
            };
            let active_events = if self.is_simulation_mode {
                &self.events
            } else {
                &self.hardware_events
            };
            let has_dock_data = !active_packets.is_empty() || !active_events.is_empty();
            if let Some(manual) = self.bottom_state.user_override {
                self.bottom_state.expanded = manual;
            } else {
                self.bottom_state.expanded = has_dock_data;
            }
            let active_topo = if self.is_simulation_mode {
                &self.topology
            } else {
                &self.hw_topology
            };

            let render_dock = |ui: &mut egui::Ui,
                               tab: &mut BottomTab,
                               state: &mut BottomPanelState,
                               topo: &NetworkTopology,
                               pkts: &[Packet],
                               evs: &[SimulationEventRecord],
                               diags: &[DiagnosticEntry],
                               snap: &LinkAnalyticsSnapshot,
                               is_sim: bool,
                               sel_pkt: &mut Option<PacketId>| {
                BottomPanel::show(
                    ui, tab, state, topo, pkts, evs, diags, snap, is_sim, sel_pkt,
                )
            };

            let bp_actions = if self.bottom_state.expanded {
                egui::Panel::bottom("bottom_panel_expanded")
                    .resizable(true)
                    .default_size(190.0)
                    .min_size(96.0)
                    .show(ui, |ui| {
                        render_dock(
                            ui,
                            &mut self.bottom_tab,
                            &mut self.bottom_state,
                            active_topo,
                            active_packets,
                            active_events,
                            &diagnostics,
                            &link_analytics,
                            self.is_simulation_mode,
                            &mut self.selected_packet_id,
                        )
                    })
                    .inner
            } else {
                egui::Panel::bottom("bottom_panel_collapsed")
                    .resizable(false)
                    .exact_size(32.0)
                    .show(ui, |ui| {
                        render_dock(
                            ui,
                            &mut self.bottom_tab,
                            &mut self.bottom_state,
                            active_topo,
                            active_packets,
                            active_events,
                            &diagnostics,
                            &link_analytics,
                            self.is_simulation_mode,
                            &mut self.selected_packet_id,
                        )
                    })
                    .inner
            };
            if let Some(pid) = bp_actions.selected_packet {
                self.selected_packet_id = Some(pid);
                self.selected_node_id = None;
                self.topo_state.selected_link_id = None;
            }
            if let Some(lid) = bp_actions.selected_link {
                self.topo_state.selected_link_id = Some(lid);
                self.selected_node_id = None;
                self.selected_packet_id = None;
            }
            if bp_actions.export_csv_requested {
                self.export_session_csv();
            }
        }

        // Auto-fit Topology canvas once each time the user opens the Topology tab.
        if prev_nav != self.navigation && self.navigation == NavigationSection::Topology {
            self.topo_state.needs_initial_fit = true;
        }

        // 6. CENTRAL PANEL: Active Workspace
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(err_msg) = self.last_worker_error.clone() {
                egui::Frame::new()
                    .fill(p.status_err_bg)
                    .stroke(egui::Stroke::new(1.0, p.err))
                    .corner_radius(6)
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("Operation error: {err_msg}"))
                                    .size(12.0)
                                    .strong()
                                    .color(p.err),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if secondary_button(ui, "Dismiss").clicked() {
                                        self.last_worker_error = None;
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(6.0);
            }

            match self.navigation {
                NavigationSection::Dashboard => {
                    let (dash_packets, dash_events) = if self.is_simulation_mode {
                        (self.packets.as_slice(), self.events.as_slice())
                    } else {
                        (
                            self.hardware_packets.as_slice(),
                            self.hardware_events.as_slice(),
                        )
                    };
                    let dash_topo = if self.is_simulation_mode {
                        &mut self.topology
                    } else {
                        &mut self.hw_topology
                    };
                    DashboardView::show(
                        ui,
                        dash_topo,
                        &self.stats,
                        dash_packets,
                        dash_events,
                        &self.active_transmissions,
                        self.virtual_time_ms,
                        self.playback == PlaybackState::Running,
                        self.hardware_connected,
                        self.secondary_hardware_connected,
                        self.is_simulation_mode,
                        self.sim_config.regional_band,
                        self.sim_config.enforce_duty_cycle,
                        self.hw_device_profile,
                        &mut self.serial_port,
                        &self.discovered_ports,
                        &self.device_info,
                        &self.secondary_device_info,
                        &self.hardware_logs,
                        &self.secondary_hardware_logs,
                        self.hardware_error.as_deref(),
                        self.ppk2_dataset.as_ref(),
                        &mut self.metrics_time_range,
                        &mut self.navigation,
                        &mut on_run_toggle,
                        &mut on_stop,
                        &mut on_reset,
                        &mut on_add_node,
                        &mut on_remove_node,
                        &mut on_configure,
                        &mut on_export,
                        &mut on_hw_connect_toggle,
                        &mut on_hw_refresh_ports,
                        &mut on_hw_query_info,
                    );
                }
                NavigationSection::Topology => {
                    let recent_pkts = if self.is_simulation_mode {
                        self.packets.as_slice()
                    } else {
                        self.hardware_packets.as_slice()
                    };
                    let active_topo = if self.is_simulation_mode {
                        &mut self.topology
                    } else {
                        &mut self.hw_topology
                    };
                    let topo_actions = TopologyView::show(
                        ui,
                        active_topo,
                        &mut self.topo_state,
                        &mut self.selected_node_id,
                        &mut self.selected_packet_id,
                        self.is_simulation_mode,
                        &self.active_transmissions,
                        recent_pkts,
                        self.virtual_time_ms,
                        &link_analytics,
                        &self.saved_layouts,
                        &self.discovered_ports,
                        &self.registered_devices,
                        self.hardware_connected,
                        self.secondary_hardware_connected,
                        &self.device_info,
                        &self.secondary_device_info,
                    );
                    if topo_actions.topology_modified {
                        topology_modified = true;
                    }
                    if let Some(is_mesh) = topo_actions.topology_preset_switch {
                        if self.is_simulation_mode {
                            self.playback = PlaybackState::Paused;
                            self.topology = if is_mesh {
                                NetworkTopology::create_default_mesh()
                            } else {
                                NetworkTopology::create_default_star()
                            };
                            self.sim_config.mesh_routing_enabled = is_mesh;
                            self.selected_node_id = None;
                            self.topo_state.selected_link_id = None;
                            self.selected_packet_id = None;
                            let _ = self
                                .tx_worker
                                .send(WorkerCommand::UpdateSimConfig(self.sim_config.clone()));
                            let _ = self
                                .tx_worker
                                .send(WorkerCommand::UpdateTopology(self.topology.clone()));
                            let _ = self.tx_worker.send(WorkerCommand::Reset);
                        }
                    }
                    if topo_actions.restore_default_layout {
                        if self.is_simulation_mode {
                            self.topology = NetworkTopology::create_default_star();
                            topology_modified = true;
                        } else {
                            self.hw_topology
                                .apply_auto_layout(TopologyLayoutPreset::Star);
                        }
                    }
                    if let Some(name) = topo_actions.save_layout_name {
                        let topo_snap = if self.is_simulation_mode {
                            self.topology.clone()
                        } else {
                            self.hw_topology.clone()
                        };
                        let now_utc = chrono::Utc::now();
                        let layout = SavedTopologyLayout {
                            id: uuid::Uuid::new_v4(),
                            name,
                            topology_type: if topo_snap.is_mesh {
                                "Mesh".to_string()
                            } else {
                                "Star".to_string()
                            },
                            topology: topo_snap,
                            created_at: now_utc,
                            updated_at: now_utc,
                        };
                        let _ = self
                            .tx_worker
                            .send(WorkerCommand::SaveTopologyLayout(layout));
                    }
                    if let Some(layout) = topo_actions.load_layout {
                        if self.is_simulation_mode {
                            self.topology = layout.topology;
                            self.sim_config.mesh_routing_enabled = self.topology.is_mesh;
                            let _ = self
                                .tx_worker
                                .send(WorkerCommand::UpdateSimConfig(self.sim_config.clone()));
                            topology_modified = true;
                        } else {
                            self.hw_topology = layout.topology;
                        }
                        self.selected_node_id = None;
                        self.topo_state.selected_link_id = None;
                    }
                    if let Some(mut layout) = topo_actions.duplicate_layout {
                        layout.id = uuid::Uuid::new_v4();
                        layout.name = format!("{} (Copy)", layout.name);
                        layout.updated_at = chrono::Utc::now();
                        let _ = self
                            .tx_worker
                            .send(WorkerCommand::SaveTopologyLayout(layout));
                    }
                    if let Some((uid, new_name)) = topo_actions.rename_layout {
                        if let Some(mut existing) =
                            self.saved_layouts.iter().find(|l| l.id == uid).cloned()
                        {
                            existing.name = new_name;
                            existing.updated_at = chrono::Utc::now();
                            let _ = self
                                .tx_worker
                                .send(WorkerCommand::SaveTopologyLayout(existing));
                        }
                    }
                    if let Some(del_id) = topo_actions.delete_layout_id {
                        let _ = self
                            .tx_worker
                            .send(WorkerCommand::DeleteTopologyLayout(del_id));
                    }
                    if topo_actions.refresh_serial_ports {
                        on_hw_refresh_ports = true;
                    }
                    if let Some(port) = topo_actions.connect_hardware_port {
                        self.serial_port = port;
                        if !self.hardware_connected {
                            on_hw_connect_toggle = true;
                        }
                    }
                    if let Some((port_path, label, role)) = topo_actions.register_hardware_device {
                        let assigned_id = self
                            .hw_topology
                            .nodes
                            .keys()
                            .map(|k| k.0)
                            .max()
                            .unwrap_or(0)
                            + 1;
                        let dev = RegisteredHardwareDevice {
                            id: uuid::Uuid::new_v4(),
                            port_path,
                            label,
                            logical_role: role,
                            notes: String::new(),
                            firmware: None,
                            dev_addr: None,
                            dev_eui: None,
                            supports_raw_lora: None,
                            supports_lorawan: None,
                            in_topology: true,
                            assigned_node_id: Some(NodeId(assigned_id)),
                            created_at: chrono::Utc::now(),
                            last_seen_at: None,
                        };
                        let _ = self
                            .tx_worker
                            .send(WorkerCommand::SaveRegisteredHardwareDevice(dev));
                    }
                    if let Some(dev_id) = topo_actions.toggle_device_in_topology {
                        if let Some(mut dev) = self
                            .registered_devices
                            .iter()
                            .find(|d| d.id == dev_id)
                            .cloned()
                        {
                            dev.in_topology = !dev.in_topology;
                            let _ = self
                                .tx_worker
                                .send(WorkerCommand::SaveRegisteredHardwareDevice(dev));
                        }
                    }
                    if let Some(dev_id) = topo_actions.delete_device_record {
                        let _ = self
                            .tx_worker
                            .send(WorkerCommand::DeleteRegisteredHardwareDevice(dev_id));
                    }
                    if let Some((label, peer_id, role)) = topo_actions.add_remote_peer {
                        let lbl = if label.trim().is_empty() {
                            None
                        } else {
                            Some(label)
                        };
                        self.ensure_remote_hw_peer(peer_id, lbl, role, false);
                    }
                    if let Some(peer_id) = topo_actions.remove_remote_peer {
                        self.remote_hw_peers.remove(&peer_id);
                        if self.selected_node_id == Some(peer_id) {
                            self.selected_node_id = None;
                        }
                        self.rebuild_hardware_topology();
                    }
                }
                NavigationSection::Simulator => {
                    let mut on_config_changed = false;
                    let mut on_step_once = false;
                    let mut on_reseed = false;
                    let mut on_sim_batch = false;
                    let mut on_switch_preset = None;
                    let mut on_inject = None;

                    SimulatorView::show(
                        ui,
                        &mut self.seed,
                        &mut self.speed_factor,
                        &mut self.sim_config,
                        &mut self.playback,
                        self.events.len(),
                        self.packets.len(),
                        &mut on_reset,
                        &mut on_config_changed,
                        &mut on_step_once,
                        &mut on_reseed,
                        &mut on_sim_batch,
                        &mut self.batch_event_count,
                        &mut self.topology,
                        &mut on_switch_preset,
                        &mut self.selected_inject_node_id,
                        &mut self.inject_payload,
                        &mut on_inject,
                    );

                    if on_config_changed {
                        let _ = self
                            .tx_worker
                            .send(WorkerCommand::UpdateSimConfig(self.sim_config.clone()));
                    }
                    if let Some(is_mesh) = on_switch_preset {
                        self.playback = PlaybackState::Paused;
                        self.topology = if is_mesh {
                            NetworkTopology::create_default_mesh()
                        } else {
                            NetworkTopology::create_default_star()
                        };
                        self.sim_config.mesh_routing_enabled = is_mesh;
                        self.selected_node_id = None;
                        self.selected_packet_id = None;
                        self.selected_inject_node_id = self
                            .topology
                            .nodes
                            .values()
                            .find(|n| n.role == NodeRole::EndNode)
                            .map(|n| n.id);
                        let _ = self
                            .tx_worker
                            .send(WorkerCommand::UpdateTopology(self.topology.clone()));
                        let _ = self
                            .tx_worker
                            .send(WorkerCommand::UpdateSimConfig(self.sim_config.clone()));
                        let _ = self.tx_worker.send(WorkerCommand::Reset);
                    }
                    if on_step_once {
                        self.playback = PlaybackState::Paused;
                        let _ = self.tx_worker.send(WorkerCommand::Step);
                    }
                    if on_reseed {
                        self.playback = PlaybackState::Paused;
                        let _ = self.tx_worker.send(WorkerCommand::Reseed(self.seed));
                    }
                    if on_sim_batch {
                        let _ = self
                            .tx_worker
                            .send(WorkerCommand::BatchRun(self.batch_event_count));
                    }
                    if let Some((node_id, payload)) = on_inject {
                        let _ = self
                            .tx_worker
                            .send(WorkerCommand::InjectPacket(node_id, payload));
                    }
                }
                NavigationSection::PacketAnalyzer => {
                    let (active_packets, active_events, data_source) = if self.is_simulation_mode {
                        (
                            self.packets.as_slice(),
                            self.events.as_slice(),
                            DataSource::Simulation,
                        )
                    } else {
                        (
                            self.hardware_packets.as_slice(),
                            self.hardware_events.as_slice(),
                            DataSource::Hardware,
                        )
                    };
                    let active_topo = if self.is_simulation_mode {
                        &self.topology
                    } else {
                        &self.hw_topology
                    };
                    AnalyzerView::show(
                        ui,
                        active_packets,
                        active_events,
                        active_topo,
                        self.virtual_time_ms,
                        data_source,
                        &mut self.filters,
                        &mut self.selected_packet_id,
                        &mut self.comm_test,
                    );
                }
                NavigationSection::Experiments => {
                    let mut on_load = None;
                    let mut on_commit_save = false;
                    let mut on_save_notes = None;
                    ExperimentsView::show(
                        ui,
                        &self.experiments,
                        &mut on_load,
                        &mut self.save_dialog_open,
                        &mut on_commit_save,
                        &mut self.current_exp_name,
                        &mut self.current_exp_desc,
                        &mut self.editing_notes_id,
                        &mut self.editing_notes_buf,
                        &mut on_save_notes,
                        &mut self.exp_compare_a,
                        &mut self.exp_compare_b,
                        &self.experiment_topologies,
                    );
                    if on_commit_save {
                        let (source, packets, topo_snap) = if self.is_simulation_mode {
                            (DataSource::Simulation, None, Some(self.topology.clone()))
                        } else {
                            (
                                DataSource::Hardware,
                                Some(self.hardware_packets.clone()),
                                Some(self.hw_topology.clone()),
                            )
                        };
                        let _ = self.tx_worker.send(WorkerCommand::SaveExperiment {
                            name: self.current_exp_name.clone(),
                            description: self.current_exp_desc.clone(),
                            seed: self.seed,
                            source,
                            packets,
                            topology: topo_snap,
                        });
                    }
                    if let Some((id, notes)) = on_save_notes {
                        let _ = self
                            .tx_worker
                            .send(WorkerCommand::UpdateExperimentNotes { id, notes });
                    }
                    if let Some(exp_id) = on_load {
                        let _ = self.tx_worker.send(WorkerCommand::LoadExperiment(exp_id));
                    }
                }
                NavigationSection::Hardware => {
                    let mut on_hw2_connect_toggle = false;
                    let mut on_hw2_send_cmd: Option<(String, bool)> = None;
                    HardwareView::show(
                        ui,
                        self.hardware_connected,
                        &mut self.serial_port,
                        &mut self.baud_rate,
                        &self.discovered_ports,
                        &self.device_info,
                        &mut self.hw_device_profile,
                        &self.hardware_logs,
                        &self.hardware_session,
                        &mut self.hw_command_input,
                        &mut self.hw_pending_confirmation,
                        &mut self.hw_regional_band,
                        &mut self.hw_antenna_verified,
                        self.hardware_error.as_deref(),
                        &mut on_hw_connect_toggle,
                        &mut on_hw_refresh_ports,
                        &mut on_hw_send_cmd,
                        &mut on_hw_clear_logs,
                        self.secondary_hardware_connected,
                        &mut self.secondary_serial_port,
                        &self.secondary_device_info,
                        &self.secondary_hardware_logs,
                        &self.secondary_hardware_session,
                        self.secondary_hardware_error.as_deref(),
                        &mut self.active_hw_node_target,
                        &mut on_hw2_connect_toggle,
                        &mut on_hw2_send_cmd,
                    );
                    if on_hw2_connect_toggle {
                        if self.secondary_hardware_connected {
                            let _ = self
                                .tx_worker
                                .send(WorkerCommand::DisconnectSecondaryHardware);
                        } else {
                            let _ = self
                                .tx_worker
                                .send(WorkerCommand::ConnectSecondaryHardware {
                                    port: self.secondary_serial_port.clone(),
                                    baud_rate: self.baud_rate,
                                });
                        }
                    }
                    if let Some((cmd, confirmed)) = on_hw2_send_cmd {
                        let _ = self
                            .tx_worker
                            .send(WorkerCommand::SendSecondaryHardwareCommand {
                                raw: cmd,
                                confirmed,
                            });
                        self.hw_command_input.clear();
                    }
                }
                NavigationSection::PowerAnalysis => {
                    let mut on_save_ds = false;
                    let mut on_load_saved = None;
                    let mut on_delete_saved = None;
                    PowerView::show(
                        ui,
                        &mut self.ppk2_csv_path,
                        &mut self.ppk2_device_name,
                        &mut self.ppk2_supply_voltage_v,
                        &mut self.ppk2_notes,
                        &mut self.ppk2_dataset,
                        &mut self.ppk2_import_error,
                        &mut self.ppk2_window_selection,
                        &mut self.ppk2_battery_mah,
                        &self.saved_power_datasets,
                        &mut on_save_ds,
                        &mut on_load_saved,
                        &mut on_delete_saved,
                    );
                    if on_save_ds {
                        if let Some(ref ds) = self.ppk2_dataset {
                            if let Ok(samples_json) = serde_json::to_string(&ds.samples) {
                                let saved = SavedPowerDataset {
                                    id: uuid::Uuid::new_v4(),
                                    experiment_id: None,
                                    name: ds.name.clone(),
                                    device_name: ds.device_name.clone(),
                                    supply_voltage_v: ds.supply_voltage_v,
                                    notes: ds.notes.clone(),
                                    sample_count: ds.sample_count,
                                    average_current_ma: ds.average_current_ma,
                                    max_current_ma: ds.max_current_ma,
                                    min_current_ma: ds.min_current_ma,
                                    duration_sec: ds.duration_sec,
                                    total_charge_mah: ds.total_charge_mah,
                                    samples_json,
                                    saved_at: chrono::Utc::now(),
                                };
                                let _ = self.tx_worker.send(WorkerCommand::SavePowerDataset(saved));
                            }
                        }
                    }
                    if let Some(load_id) = on_load_saved {
                        if let Some(item) =
                            self.saved_power_datasets.iter().find(|d| d.id == load_id)
                        {
                            match serde_json::from_str::<Vec<PowerSample>>(&item.samples_json) {
                                Ok(samples) => {
                                    self.ppk2_device_name = item.device_name.clone();
                                    self.ppk2_supply_voltage_v = item.supply_voltage_v;
                                    self.ppk2_notes = item.notes.clone();
                                    self.ppk2_window_selection = None;
                                    self.ppk2_import_error = None;
                                    self.ppk2_dataset = Some(PPK2Dataset {
                                        name: item.name.clone(),
                                        device_name: item.device_name.clone(),
                                        supply_voltage_v: item.supply_voltage_v,
                                        notes: item.notes.clone(),
                                        source: DataSource::ImportedMeasurement,
                                        sample_count: item.sample_count,
                                        average_current_ma: item.average_current_ma,
                                        max_current_ma: item.max_current_ma,
                                        min_current_ma: item.min_current_ma,
                                        duration_sec: item.duration_sec,
                                        total_charge_mah: item.total_charge_mah,
                                        samples,
                                    });
                                }
                                Err(e) => {
                                    self.ppk2_import_error =
                                        Some(format!("Failed to decode saved samples: {}", e));
                                }
                            }
                        }
                    }
                    if let Some(del_id) = on_delete_saved {
                        let _ = self
                            .tx_worker
                            .send(WorkerCommand::DeletePowerDataset(del_id));
                    }
                }
                NavigationSection::Reports => {
                    let mut on_csv = false;
                    let mut on_json = false;
                    let mut on_markdown = false;
                    let active_packets = if self.is_simulation_mode {
                        &self.packets
                    } else {
                        &self.hardware_packets
                    };
                    ReportsView::show(
                        ui,
                        self.is_simulation_mode,
                        self.sim_config.regional_band,
                        self.sim_config.enforce_duty_cycle,
                        &self.stats,
                        active_packets,
                        &self.hardware_packets,
                        &self.hardware_logs,
                        self.ppk2_dataset.as_ref(),
                        self.export_status.as_deref(),
                        &mut on_csv,
                        &mut on_json,
                        &mut on_markdown,
                    );
                    if on_csv {
                        self.export_session_csv();
                    }
                    if on_json {
                        self.export_session_json();
                    }
                    if on_markdown {
                        self.export_session_markdown();
                    }
                }
                NavigationSection::Settings => {
                    let mut on_theme_changed = false;
                    let mut on_check_updates = false;
                    SettingsView::show(
                        ui,
                        &self.db_path,
                        &mut self.theme_mode,
                        &mut on_theme_changed,
                        &UpdateInfo {
                            current_version: format!("v{}", env!("CARGO_PKG_VERSION")),
                            latest_version: self.latest_github_version.clone().unwrap_or_default(),
                            release_url: self.latest_release_url.clone().unwrap_or_default(),
                            is_checking: self.update_check_in_flight,
                            checked_once: self.update_checked_once,
                            error: self.update_check_error.clone(),
                        },
                        &mut on_check_updates,
                    );
                    if on_theme_changed {
                        Theme::set_mode(self.theme_mode);
                        Theme::apply_to_ctx(ui.ctx());
                        ui.ctx().request_repaint();
                        if let Err(err) = paths::save_theme_mode(self.theme_mode) {
                            self.last_worker_error = Some(err);
                        }
                    }
                    if on_check_updates && !self.update_check_in_flight {
                        self.update_check_in_flight = true;
                        self.update_check_error = None;
                        let _ = self.tx_worker.send(WorkerCommand::CheckForUpdates);
                    }
                }
            }
        });

        // Dispatch simulation quick controls
        if on_run_toggle {
            self.playback = match self.playback {
                PlaybackState::Paused => PlaybackState::Running,
                PlaybackState::Running => PlaybackState::Paused,
            };
        }
        if on_stop {
            self.playback = PlaybackState::Paused;
        }
        if on_reset {
            self.playback = PlaybackState::Paused;
            let _ = self.tx_worker.send(WorkerCommand::Reset);
        }
        if on_add_node {
            let next_id = (self.topology.nodes.keys().map(|k| k.0).max().unwrap_or(1)) + 1;
            let count = self.topology.nodes.len();
            let angle = (count as f32 * 65.0).to_radians();
            let pos = (350.0 + 170.0 * angle.cos(), 250.0 + 170.0 * angle.sin());
            let node = Node::new_end_node(next_id, format!("Node-{:02}", next_id), pos);
            let _ = self.topology.add_node(node);
            topology_modified = true;
        }
        if on_remove_node {
            // Remove the highest-numbered EndNode (never the gateway)
            let removable: Option<NodeId> = self
                .topology
                .nodes
                .iter()
                .filter(|(_, n)| n.role == NodeRole::EndNode)
                .map(|(id, _)| *id)
                .max();
            if let Some(nid) = removable {
                self.topology.nodes.remove(&nid);
                if self.selected_node_id == Some(nid) {
                    self.selected_node_id = None;
                }
                topology_modified = true;
            }
        }
        if topology_modified && self.is_simulation_mode {
            if self.topology.is_mesh && !self.sim_config.mesh_routing_enabled {
                self.sim_config.mesh_routing_enabled = true;
                let _ = self
                    .tx_worker
                    .send(WorkerCommand::UpdateSimConfig(self.sim_config.clone()));
            }
            let _ = self
                .tx_worker
                .send(WorkerCommand::UpdateTopology(self.topology.clone()));
        }
        if on_configure {
            self.navigation = NavigationSection::Settings;
        }
        if on_export {
            self.navigation = NavigationSection::Reports;
        }

        // Dispatch real hardware controls
        if on_hw_refresh_ports {
            let _ = self.tx_worker.send(WorkerCommand::RefreshSerialPorts);
        }
        if on_hw_connect_toggle {
            if self.hardware_connected {
                self.hw_antenna_verified = false;
                self.applied_rf_band.clear();
                self.applied_rf_antenna_verified = false;
                let _ = self.tx_worker.send(WorkerCommand::DisconnectHardware);
            } else {
                // Arm the stored verification state first so the connect path can
                // derive RFReady from the responses it receives.
                self.applied_rf_band = self.hw_regional_band.clone();
                self.applied_rf_antenna_verified = self.hw_antenna_verified;
                let _ = self.tx_worker.send(WorkerCommand::SetRfVerification {
                    regional_band: self.hw_regional_band.clone(),
                    antenna_verified: self.hw_antenna_verified,
                });
                let _ = self.tx_worker.send(WorkerCommand::ConnectHardware {
                    port: self.serial_port.clone(),
                    baud_rate: self.baud_rate,
                });
            }
        }
        if (self.hardware_connected || self.secondary_hardware_connected)
            && (self.hw_regional_band != self.applied_rf_band
                || self.hw_antenna_verified != self.applied_rf_antenna_verified)
        {
            self.applied_rf_band = self.hw_regional_band.clone();
            self.applied_rf_antenna_verified = self.hw_antenna_verified;
            let _ = self.tx_worker.send(WorkerCommand::SetRfVerification {
                regional_band: self.hw_regional_band.clone(),
                antenna_verified: self.hw_antenna_verified,
            });
        }
        if on_hw_query_info {
            let _ = self.tx_worker.send(WorkerCommand::QueryHardwareInfo);
        }
        if let Some((cmd, confirmed)) = on_hw_send_cmd {
            let _ = self.tx_worker.send(WorkerCommand::SendHardwareCommand {
                raw: cmd,
                confirmed,
            });
            self.hw_command_input.clear();
        }
        if on_hw_clear_logs {
            let _ = self.tx_worker.send(WorkerCommand::ClearHardwareLogs);
        }
    }
}

#[cfg(test)]
mod csv_tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn packet_csv_rows_include_explicit_provenance() {
        let cfg = RadioConfiguration::default();
        let sim = Packet::new(
            NodeId(2),
            NodeId(1),
            1,
            "sim",
            &cfg,
            100,
            DataSource::Simulation,
        );
        let hw = Packet::new(
            NodeId(2),
            NodeId(1),
            2,
            "hw",
            &cfg,
            200,
            DataSource::Hardware,
        );

        assert!(sim_packet_csv_header().contains("source"));
        let sim_row = sim_packet_csv_row(&sim);
        assert!(sim_row.contains(",Simulation,"), "row: {sim_row}");

        assert!(hardware_rx_csv_header().contains("source"));
        let hw_row = hardware_rx_csv_row(&hw);
        assert!(hw_row.contains(",Hardware,"), "row: {hw_row}");
    }

    #[test]
    fn hardware_log_csv_rows_include_provenance() {
        let entry = HardwareLogEntry {
            timestamp: Utc::now(),
            direction: "RX".to_string(),
            text: "+RXLRPKT".to_string(),
            safety: None,
        };
        assert!(hardware_log_csv_header().contains("source"));
        let row = hardware_log_csv_row(&entry);
        assert!(row.contains(",Hardware,"), "row: {row}");
    }
}

#[cfg(test)]
mod topology_integration_tests {
    use super::*;

    #[test]
    fn hardware_topology_rebuild_preserves_simulation_and_custom_positions() {
        let (tx_cmd, _rx_cmd) = crossbeam_channel::unbounded();
        let (_tx_resp, rx_resp) = crossbeam_channel::unbounded();
        let mut app = RadwioApp::new(tx_cmd, rx_resp, ":memory:".to_string());

        let orig_sim_nodes = app.topology.nodes.len();
        app.registered_devices.push(RegisteredHardwareDevice {
            id: uuid::Uuid::new_v4(),
            port_path: "/dev/ttyUSB0".to_string(),
            label: "Lab Gateway".to_string(),
            logical_role: NodeRole::Gateway,
            notes: "Bench unit".to_string(),
            firmware: Some("4.0.11".to_string()),
            dev_addr: None,
            dev_eui: None,
            supports_raw_lora: Some(true),
            supports_lorawan: Some(true),
            in_topology: true,
            assigned_node_id: Some(NodeId(1)),
            created_at: chrono::Utc::now(),
            last_seen_at: None,
        });
        app.rebuild_hardware_topology();

        // Simulation topology remains untouched and independent
        assert_eq!(app.topology.nodes.len(), orig_sim_nodes);
        // Hardware topology holds the registered node without fabricating an observed RF link
        let gw = app
            .hw_topology
            .get_node(NodeId(1))
            .expect("hw gateway placed");
        assert_eq!(gw.name, "Lab Gateway");
        assert!(
            !gw.hardware_binding.as_ref().unwrap().link_observed,
            "serial registration alone must not mark RF link as observed"
        );

        // User drags hardware node manually; subsequent serial updates preserve position
        app.hw_topology.get_node_mut(NodeId(1)).unwrap().position = (412.0, 188.0);
        app.hardware_connected = true;
        app.serial_port = "/dev/ttyUSB0".to_string();
        app.rebuild_hardware_topology();
        assert_eq!(
            app.hw_topology.get_node(NodeId(1)).unwrap().position,
            (412.0, 188.0)
        );
    }

    #[test]
    fn separate_host_remote_peer_auto_discovered_and_preserved() {
        let (tx_cmd, _rx_cmd) = crossbeam_channel::unbounded();
        let (tx_resp, rx_resp) = crossbeam_channel::unbounded();
        let mut app = RadwioApp::new(tx_cmd, rx_resp, ":memory:".to_string());

        // Only 1 local Wio-E5 connected to THIS PC; no secondary USB port attached
        app.is_simulation_mode = false;
        app.hardware_connected = true;
        app.secondary_hardware_connected = false;
        app.serial_port = "/dev/ttyUSB0".to_string();
        app.device_info.port = Some("/dev/ttyUSB0".to_string());
        app.device_info.connection_state = radwio_hardware::HardwareConnectionState::InfoRetrieved;
        app.rebuild_hardware_topology();
        assert_eq!(app.hw_topology.nodes.len(), 1);

        // Simulate receiving an over-the-air LoRa RF packet from a second node on another PC
        let mut pkt = Packet::new(
            NodeId(2),
            NodeId(1),
            1,
            "HELLO_FROM_PC2",
            &RadioConfiguration::default(),
            12_345,
            DataSource::Hardware,
        );
        pkt.status = PacketStatus::Delivered;
        pkt.rssi_dbm = Some(-74.0);
        pkt.snr_db = Some(9.5);
        tx_resp
            .send(WorkerResponse::HardwareRxPackets(vec![pkt]))
            .unwrap();
        app.poll_worker_responses();

        // Both devices must now appear separately in hardware topology with an Observed link
        assert_eq!(app.hw_topology.nodes.len(), 2);
        let local = app.hw_topology.get_node(NodeId(1)).expect("local node");
        let remote = app.hw_topology.get_node(NodeId(2)).expect("remote peer");
        assert_eq!(
            local.hardware_binding.as_ref().unwrap().port_path,
            "/dev/ttyUSB0"
        );
        let remote_hb = remote.hardware_binding.as_ref().unwrap();
        assert_eq!(remote_hb.port_path, REMOTE_RF_PORT_LABEL);
        assert_eq!(remote_hb.connection_state_label, "Observed via RF");
        assert!(remote_hb.link_observed);
        assert_eq!(local.status, NodeStatus::Active);
        assert_eq!(remote.status, NodeStatus::Active);
        assert_eq!(
            local
                .hardware_binding
                .as_ref()
                .unwrap()
                .last_activity_label
                .as_deref(),
            Some("RX -74 dBm / 9.5 dB")
        );
        assert_eq!(
            remote_hb.last_activity_label.as_deref(),
            Some("RX -74 dBm / 9.5 dB")
        );
        assert_eq!(remote.packets_sent, 1);
        assert_eq!(local.packets_received, 1);
        assert!(app.hw_topology.links.iter().any(|l| {
            l.source == NodeId(2)
                && l.destination == NodeId(1)
                && l.relationship == LinkRelationship::Observed
        }));

        // Dragging the remote peer and rebuilding must preserve its position & observed status
        app.hw_topology.get_node_mut(NodeId(2)).unwrap().position = (520.0, 290.0);
        app.rebuild_hardware_topology();
        let remote_after = app.hw_topology.get_node(NodeId(2)).expect("still present");
        assert_eq!(remote_after.position, (520.0, 290.0));
        assert!(
            remote_after
                .hardware_binding
                .as_ref()
                .unwrap()
                .link_observed
        );
    }

    #[test]
    fn manual_remote_peer_stays_configured_until_rx_observed() {
        let (tx_cmd, _rx_cmd) = crossbeam_channel::unbounded();
        let (tx_resp, rx_resp) = crossbeam_channel::unbounded();
        let mut app = RadwioApp::new(tx_cmd, rx_resp, ":memory:".to_string());

        app.hardware_connected = true;
        app.serial_port = "/dev/ttyUSB0".to_string();
        app.device_info.port = Some("/dev/ttyUSB0".to_string());
        app.rebuild_hardware_topology();

        app.ensure_remote_hw_peer(
            NodeId(2),
            Some("PC-2 Wio-E5".to_string()),
            NodeRole::EndNode,
            false,
        );
        let remote = app.hw_topology.get_node(NodeId(2)).expect("remote peer");
        assert_eq!(remote.name, "PC-2 Wio-E5");
        let hb = remote.hardware_binding.as_ref().unwrap();
        assert!(!hb.link_observed, "manual peer must not claim observed RF");
        assert_eq!(hb.connection_state_label, "Remote Peer (Configured)");

        let pkt = Packet::new(
            NodeId(2),
            NodeId(1),
            7,
            "PING",
            &RadioConfiguration::default(),
            20_000,
            DataSource::Hardware,
        );
        tx_resp
            .send(WorkerResponse::HardwareRxPackets(vec![pkt]))
            .unwrap();
        app.poll_worker_responses();

        let upgraded = app.hw_topology.get_node(NodeId(2)).expect("remote peer");
        let upgraded_hb = upgraded.hardware_binding.as_ref().unwrap();
        assert!(upgraded_hb.link_observed);
        assert_eq!(upgraded_hb.connection_state_label, "Observed via RF");
        assert_eq!(upgraded.name, "PC-2 Wio-E5");
    }
}
