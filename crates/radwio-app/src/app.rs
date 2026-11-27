use chrono::Local;
use crossbeam_channel::{Receiver, Sender};
use eframe::egui::{self, RichText};
use radwio_analytics::{NetworkAnalytics, PacketStats};
use radwio_domain::prelude::*;
use radwio_hardware::{HardwareLogEntry, SerialPortInfo, WioE5DeviceInfo};
use radwio_import::{PPK2Dataset, PowerSample};
use radwio_simulation::SimulationConfig;
use radwio_storage::SavedPowerDataset;
use radwio_ui::prelude::*;
use std::collections::HashMap;
use std::time::Instant;

use crate::worker::{WorkerCommand, WorkerResponse};

pub struct RadwioApp {
    // Navigation & Layout
    pub navigation: NavigationSection,
    #[allow(dead_code)]
    pub bottom_tab: BottomTab,
    pub playback: PlaybackState,
    pub speed_factor: f64,
    pub is_simulation_mode: bool,
    pub show_left_panel: bool,
    pub show_right_panel: bool,
    pub metrics_time_range: usize,

    // Timing
    pub last_frame_time: Instant,
    pub virtual_time_ms: u64,
    pub accumulated_advance_ms: f64,

    // Core Simulation Domain Data
    pub topology: NetworkTopology,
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
    pub hardware_error: Option<String>,
    pub hw_command_input: String,
    pub hw_pending_confirmation: Option<String>,
    pub hw_regional_band: String,
    pub hw_antenna_verified: bool,
    pub hardware_packets: Vec<Packet>,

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
}

impl RadwioApp {
    pub fn new(
        tx_worker: Sender<WorkerCommand>,
        rx_worker: Receiver<WorkerResponse>,
        db_path: String,
    ) -> Self {
        let topology = NetworkTopology::create_default_star();
        Self {
            navigation: NavigationSection::Dashboard,
            bottom_tab: BottomTab::PacketLog,
            playback: PlaybackState::Paused,
            speed_factor: 1.0,
            is_simulation_mode: true,
            show_left_panel: true,
            show_right_panel: true,
            metrics_time_range: 0,
            last_frame_time: Instant::now(),
            virtual_time_ms: 0,
            accumulated_advance_ms: 0.0,
            topology,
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
            hardware_error: None,
            hw_command_input: String::new(),
            hw_pending_confirmation: None,
            hw_regional_band: "Unspecified — Check Local Allocation".to_string(),
            hw_antenna_verified: false,
            hardware_packets: Vec::new(),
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
                    self.stats = PacketStats::compute_from_packets(&self.packets);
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
                    self.stats = PacketStats::compute_from_packets(&self.packets);
                }
                WorkerResponse::ExperimentSaved(_exp) => {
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
                    self.discovered_ports = ports;
                }
                WorkerResponse::HardwareStateUpdate {
                    connected,
                    device_info,
                    logs,
                    error,
                } => {
                    self.hardware_connected = connected;
                    self.device_info = device_info;
                    self.hardware_logs = logs;
                    self.hardware_error = error;
                }
                WorkerResponse::HardwareRxPackets(pkts) => {
                    self.hardware_packets.extend(pkts);
                }
                WorkerResponse::Error(err) => {
                    tracing::error!("Worker error: {}", err);
                }
            }
        }
    }

    fn export_session_csv(&mut self) {
        if let Err(e) = std::fs::create_dir_all("exports") {
            self.export_status = Some(format!("Failed to create exports directory: {}", e));
            return;
        }
        let stamp = Local::now().format("%Y%m%d_%H%M%S");
        if self.is_simulation_mode {
            let path = format!("exports/sim_packets_{}.csv", stamp);
            let mut csv = String::from("id,seq,created_ms,completed_ms,src,dst,sf,airtime_ms,status,rssi_dbm,snr_db,payload\n");
            for pk in &self.packets {
                csv.push_str(&format!(
                    "{},{},{},{},{},{},SF{},{:.2},{:?},{},{},\"{}\"\n",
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
                    pk.rssi_dbm.map(|v| format!("{:.1}", v)).unwrap_or_default(),
                    pk.snr_db.map(|v| format!("{:.1}", v)).unwrap_or_default(),
                    pk.payload_preview.replace('"', "\"\""),
                ));
            }
            match std::fs::write(&path, csv) {
                Ok(()) => self.export_status = Some(format!("Exported CSV -> {}", path)),
                Err(e) => self.export_status = Some(format!("Export failed: {}", e)),
            }
        } else {
            let mut exported_paths = Vec::new();
            if !self.hardware_logs.is_empty() {
                let path = format!("exports/hardware_logs_{}.csv", stamp);
                let mut csv = String::from("timestamp,direction,safety,text\n");
                for entry in &self.hardware_logs {
                    csv.push_str(&format!(
                        "{},{},{},\"{}\"\n",
                        entry.timestamp.to_rfc3339(),
                        entry.direction,
                        entry.safety.map(|s| s.label()).unwrap_or("System"),
                        entry.text.trim().replace('"', "\"\""),
                    ));
                }
                if let Err(e) = std::fs::write(&path, csv) {
                    self.export_status = Some(format!("Export failed: {}", e));
                    return;
                }
                exported_paths.push(path);
            }
            if !self.hardware_packets.is_empty() {
                let path = format!("exports/hardware_rx_packets_{}.csv", stamp);
                let mut csv = String::from(
                    "id,seq,created_ms,src,dst,hop_count,status,rssi_dbm,snr_db,payload\n",
                );
                for pk in &self.hardware_packets {
                    csv.push_str(&format!(
                        "{},{},{},{},{},{},{:?},{},{},\"{}\"\n",
                        pk.id,
                        pk.header.sequence_number,
                        pk.created_at_ms,
                        pk.header.source_id.0,
                        pk.header.destination_id.0,
                        pk.hop_count,
                        pk.status,
                        pk.rssi_dbm.map(|v| format!("{:.1}", v)).unwrap_or_default(),
                        pk.snr_db.map(|v| format!("{:.1}", v)).unwrap_or_default(),
                        pk.payload_preview.replace('"', "\"\""),
                    ));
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

    fn sidebar_spark(&self) -> Vec<f32> {
        if self.is_simulation_mode {
            if self.packets.is_empty() {
                return vec![0.05; 10];
            }
            let bins = 10usize;
            let chunk = (self.packets.len() / bins).max(1);
            let vals: Vec<f32> = self
                .packets
                .chunks(chunk)
                .take(bins)
                .map(|c| c.len() as f32)
                .collect();
            let max_v = vals.iter().copied().fold(1.0_f32, f32::max);
            vals.into_iter().map(|v| (v / max_v).max(0.08)).collect()
        } else if self.hardware_logs.is_empty() {
            vec![0.05; 10]
        } else {
            let bins = 10usize;
            let chunk = (self.hardware_logs.len() / bins).max(1);
            let vals: Vec<f32> = self
                .hardware_logs
                .chunks(chunk)
                .take(bins)
                .map(|c| c.len() as f32)
                .collect();
            let max_v = vals.iter().copied().fold(1.0_f32, f32::max);
            vals.into_iter().map(|v| (v / max_v).max(0.08)).collect()
        }
    }
}

impl eframe::App for RadwioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx();
        let p = Theme::p();
        Theme::apply_to_ctx(ctx);

        self.poll_worker_responses();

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

        // 1. TOP PANEL: Breathable Global App Bar (sole Mode Switcher)
        let prev_mode = self.is_simulation_mode;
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
                    &mut self.show_left_panel,
                    &mut self.show_right_panel,
                );
            });
        // Pause simulation if switching to Hardware Mode so sim never silently mutates background stats
        if prev_mode && !self.is_simulation_mode {
            self.playback = PlaybackState::Paused;
        }

        // 2. BOTTOM STATUS BAR: breathable engineering status strip (strictly separated by mode)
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
                        ui.label(
                            RichText::new(format!("Packets: {}", self.stats.total_transmitted))
                                .size(11.0)
                                .color(p.text_secondary),
                        );
                        ui.add_space(8.0);
                        ui.label(RichText::new("│").size(11.0).color(p.border));
                        ui.add_space(8.0);

                        let pdr_str = if self.stats.total_transmitted > 0 {
                            format!("{:.1}%", self.stats.delivery_ratio * 100.0)
                        } else {
                            "—".to_string()
                        };
                        ui.label(
                            RichText::new(format!("PDR: {}", pdr_str))
                                .size(11.0)
                                .color(p.text_secondary),
                        );
                        ui.add_space(8.0);
                        ui.label(RichText::new("│").size(11.0).color(p.border));
                        ui.add_space(8.0);

                        let lat_str = if self.stats.total_received > 0 {
                            format!("{:.1} ms", self.stats.average_latency_ms)
                        } else {
                            "—".to_string()
                        };
                        ui.label(
                            RichText::new(format!("Latency: {}", lat_str))
                                .size(11.0)
                                .color(p.text_secondary),
                        );
                        ui.add_space(8.0);
                        ui.label(RichText::new("│").size(11.0).color(p.border));
                        ui.add_space(8.0);

                        let total_secs = self.virtual_time_ms / 1000;
                        let tenths = (self.virtual_time_ms % 1000) / 100;
                        let mins = (total_secs % 3600) / 60;
                        let secs = total_secs % 60;
                        ui.label(
                            RichText::new(format!("{}:{:02}.{}", mins, secs, tenths))
                                .size(11.0)
                                .family(egui::FontFamily::Monospace)
                                .color(p.text_secondary),
                        );
                    } else {
                        let hw_label = if self.hardware_connected {
                            self.serial_port.clone()
                        } else {
                            "No device".to_string()
                        };
                        ui.label(RichText::new(hw_label).size(11.0).color(p.text_secondary));
                        ui.add_space(8.0);
                        ui.label(RichText::new("│").size(11.0).color(p.border));
                        ui.add_space(8.0);

                        let tx_cmds = self
                            .hardware_logs
                            .iter()
                            .filter(|l| l.direction == "TX")
                            .count();
                        let rx_resps = self
                            .hardware_logs
                            .iter()
                            .filter(|l| l.direction == "RX")
                            .count();
                        ui.label(
                            RichText::new(format!(
                                "Ports: {}  │  AT TX: {}  │  RX: {}",
                                self.discovered_ports.len(),
                                tx_cmds,
                                rx_resps
                            ))
                            .size(11.0)
                            .color(p.text_secondary),
                        );
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("radwio v0.1.0")
                                .size(10.5)
                                .color(p.text_disabled),
                        );
                    });
                });
            });

        // 3. LEFT PANEL: Navigation Sidebar
        if self.show_left_panel {
            let sidebar_spark = self.sidebar_spark();
            egui::Panel::left("left_nav_panel")
                .exact_size(190.0)
                .resizable(false)
                .show(ui, |ui| {
                    NavigationSidebar::show(
                        ui,
                        &mut self.navigation,
                        &self.current_exp_name,
                        self.is_simulation_mode,
                        self.playback == PlaybackState::Running,
                        self.hardware_connected,
                        &self.serial_port,
                        &sidebar_spark,
                    );
                });
        }

        // 4. RIGHT PANEL: Inspector on non-dashboard views when a node/packet is selected
        if self.show_right_panel
            && self.navigation != NavigationSection::Dashboard
            && (self.selected_node_id.is_some() || self.selected_packet_id.is_some())
        {
            egui::Panel::right("right_inspector_panel")
                .exact_size(280.0)
                .resizable(true)
                .show(ui, |ui| {
                    let sel_node = self
                        .selected_node_id
                        .and_then(|id| self.topology.get_node_mut(id));
                    let active_packets = if self.is_simulation_mode {
                        &self.packets
                    } else {
                        &self.hardware_packets
                    };
                    let sel_packet = self
                        .selected_packet_id
                        .and_then(|id| active_packets.iter().find(|p| p.id == id));
                    if RightInspector::show(ui, sel_node, sel_packet) {
                        topology_modified = true;
                    }
                });
        }

        // 5. CENTRAL PANEL: Active Workspace
        egui::CentralPanel::default().show(ui, |ui| match self.navigation {
            NavigationSection::Dashboard => {
                DashboardView::show(
                    ui,
                    &mut self.topology,
                    &self.stats,
                    &self.packets,
                    &self.events,
                    &self.active_transmissions,
                    self.virtual_time_ms,
                    self.playback == PlaybackState::Running,
                    self.hardware_connected,
                    self.is_simulation_mode,
                    &mut self.serial_port,
                    &self.discovered_ports,
                    &self.device_info,
                    &self.hardware_logs,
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
                if TopologyView::show(
                    ui,
                    &mut self.topology,
                    &mut self.selected_node_id,
                    &self.active_transmissions,
                    self.virtual_time_ms,
                ) {
                    topology_modified = true;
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
                        &[][..],
                        DataSource::Hardware,
                    )
                };
                AnalyzerView::show(
                    ui,
                    active_packets,
                    active_events,
                    &self.topology,
                    self.virtual_time_ms,
                    data_source,
                    &mut self.filters,
                    &mut self.selected_packet_id,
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
                );
                if on_commit_save {
                    let _ = self.tx_worker.send(WorkerCommand::SaveExperiment {
                        name: self.current_exp_name.clone(),
                        description: self.current_exp_desc.clone(),
                        seed: self.seed,
                        source: if self.is_simulation_mode {
                            DataSource::Simulation
                        } else {
                            DataSource::Hardware
                        },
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
                HardwareView::show(
                    ui,
                    self.hardware_connected,
                    &mut self.serial_port,
                    &mut self.baud_rate,
                    &self.discovered_ports,
                    &self.device_info,
                    &self.hardware_logs,
                    &mut self.hw_command_input,
                    &mut self.hw_pending_confirmation,
                    &mut self.hw_regional_band,
                    &mut self.hw_antenna_verified,
                    self.hardware_error.as_deref(),
                    &mut on_hw_connect_toggle,
                    &mut on_hw_refresh_ports,
                    &mut on_hw_send_cmd,
                    &mut on_hw_clear_logs,
                );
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
                    if let Some(item) = self.saved_power_datasets.iter().find(|d| d.id == load_id) {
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
                    &self.stats,
                    active_packets,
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
                SettingsView::show(ui, &mut self.db_path);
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
        if topology_modified {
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
                let _ = self.tx_worker.send(WorkerCommand::DisconnectHardware);
            } else {
                let _ = self.tx_worker.send(WorkerCommand::ConnectHardware {
                    port: self.serial_port.clone(),
                    baud_rate: self.baud_rate,
                });
            }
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
