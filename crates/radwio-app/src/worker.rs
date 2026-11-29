use chrono::Utc;
use crossbeam_channel::{Receiver, RecvTimeoutError, Sender};
use radwio_domain::prelude::*;
use radwio_hardware::{
    discover_serial_ports, parse_unsolicited_rx_frames, parse_wio_e5_response, DeviceAdapter,
    HardwareCommand, HardwareConnectionState, HardwareLogEntry, HardwareRxFrame, SerialPortInfo,
    SerialWioE5Adapter, WioE5DeviceInfo,
};
use radwio_simulation::prelude::*;
use radwio_storage::prelude::*;
use std::collections::HashMap;
use std::thread;
use std::time::Duration;
use uuid::Uuid;

#[derive(Debug)]
#[allow(dead_code)]
pub enum WorkerCommand {
    Step,
    AdvanceTime(u64),
    BatchRun(usize),
    Reset,
    Reseed(u64),
    InjectPacket(NodeId, String),
    UpdateTopology(NetworkTopology),
    UpdateSimConfig(SimulationConfig),
    SaveExperiment {
        name: String,
        description: String,
        seed: u64,
        source: DataSource,
    },
    LoadExperiment(Uuid),
    UpdateExperimentNotes {
        id: Uuid,
        notes: String,
    },
    RefreshExperiments,
    SavePowerDataset(SavedPowerDataset),
    RefreshPowerDatasets,
    DeletePowerDataset(Uuid),
    RefreshSerialPorts,
    ConnectHardware {
        port: String,
        baud_rate: u32,
    },
    DisconnectHardware,
    SendHardwareCommand {
        raw: String,
        confirmed: bool,
    },
    QueryHardwareInfo,
    ClearHardwareLogs,
}

#[derive(Debug)]
pub enum WorkerResponse {
    SimulationUpdate {
        virtual_time_ms: u64,
        new_events: Vec<SimulationEventRecord>,
        new_packets: Vec<Packet>,
        active_transmissions: HashMap<PacketId, Packet>,
        node_counters: HashMap<NodeId, (u64, u64, f64)>,
    },
    BatchDone {
        virtual_time_ms: u64,
        events_processed: usize,
    },
    ExperimentSaved(Experiment),
    ExperimentLoaded {
        experiment: Experiment,
        topology: Option<NetworkTopology>,
        packets: Vec<Packet>,
    },
    ExperimentsList(Vec<Experiment>),
    PowerDatasetsList(Vec<SavedPowerDataset>),
    PowerDatasetSaved(String),
    SerialPortsDiscovered(Vec<SerialPortInfo>),
    HardwareStateUpdate {
        connected: bool,
        device_info: WioE5DeviceInfo,
        logs: Vec<HardwareLogEntry>,
        error: Option<String>,
    },
    HardwareRxPackets(Vec<Packet>),
    Error(String),
}

pub struct SimulationWorker;

impl SimulationWorker {
    pub fn spawn(
        rx_cmd: Receiver<WorkerCommand>,
        tx_resp: Sender<WorkerResponse>,
        db_path: &str,
    ) -> thread::JoinHandle<()> {
        let db = DatabaseManager::open(db_path).unwrap_or_else(|e| {
            tracing::warn!(
                "Could not open file DB ({}). Using in-memory database: {:?}",
                db_path,
                e
            );
            DatabaseManager::open_in_memory().expect("In-memory DB init must succeed")
        });

        let (tx_hw, rx_hw) = crossbeam_channel::unbounded::<WorkerCommand>();
        let tx_hw_resp = tx_resp.clone();

        // Separate background thread for non-blocking RX polling & serial I/O so simulation never stalls.
        thread::spawn(move || {
            let mut adapter = SerialWioE5Adapter::default();
            let mut device_info = WioE5DeviceInfo::default();
            let mut logs: Vec<HardwareLogEntry> = Vec::new();
            let mut hw_rx_seq: u32 = 1;

            // Initial port scan on startup
            let _ = tx_hw_resp.send(WorkerResponse::SerialPortsDiscovered(
                discover_serial_ports(),
            ));

            loop {
                match rx_hw.recv_timeout(Duration::from_millis(80)) {
                    Ok(cmd) => match cmd {
                        WorkerCommand::RefreshSerialPorts => {
                            let ports = discover_serial_ports();
                            let _ = tx_hw_resp.send(WorkerResponse::SerialPortsDiscovered(ports));
                        }
                        WorkerCommand::ConnectHardware { port, baud_rate } => {
                            device_info = WioE5DeviceInfo {
                                port: Some(port.clone()),
                                baud_rate,
                                ..Default::default()
                            };
                            match adapter.connect(&port, baud_rate) {
                                Ok(()) => {
                                    logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "SYS".to_string(),
                                        text: format!("Connected to {} ({} 8N1)", port, baud_rate),
                                        safety: None,
                                    });
                                    let mut last_err = None;
                                    // Run safe read-only queries against real board
                                    for q in ["AT", "AT+VER", "AT+ID", "AT+MODE", "AT+DR"] {
                                        if let Err(e) = Self::exec_and_log(
                                            &mut adapter,
                                            q,
                                            false,
                                            &mut device_info,
                                            &mut logs,
                                        ) {
                                            last_err = Some(e);
                                        }
                                    }
                                    // Mark device as responding after successful connection
                                    device_info.connection_state =
                                        HardwareConnectionState::DeviceResponding;
                                    let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                        connected: true,
                                        device_info: device_info.clone(),
                                        logs: logs.clone(),
                                        error: last_err,
                                    });
                                }
                                Err(e) => {
                                    let msg = e.to_string();
                                    device_info = WioE5DeviceInfo::default();
                                    logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "ERR".to_string(),
                                        text: msg.clone(),
                                        safety: None,
                                    });
                                    let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                        connected: false,
                                        device_info: device_info.clone(),
                                        logs: logs.clone(),
                                        error: Some(msg),
                                    });
                                }
                            }
                        }
                        WorkerCommand::DisconnectHardware => {
                            let _ = adapter.disconnect();
                            device_info = WioE5DeviceInfo::default();
                            logs.push(HardwareLogEntry {
                                timestamp: Utc::now(),
                                direction: "SYS".to_string(),
                                text: "Disconnected serial port".to_string(),
                                safety: None,
                            });
                            let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                connected: false,
                                device_info: device_info.clone(),
                                logs: logs.clone(),
                                error: None,
                            });
                        }
                        WorkerCommand::SendHardwareCommand { raw, confirmed } => {
                            let res = Self::exec_and_log(
                                &mut adapter,
                                &raw,
                                confirmed,
                                &mut device_info,
                                &mut logs,
                            );
                            if let Ok(ref raw_resp) = res {
                                let frames = parse_unsolicited_rx_frames(raw_resp);
                                if !frames.is_empty() {
                                    let pkts = Self::frames_to_packets(frames, &mut hw_rx_seq);
                                    let _ =
                                        tx_hw_resp.send(WorkerResponse::HardwareRxPackets(pkts));
                                }
                            }
                            let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                connected: adapter.is_connected(),
                                device_info: device_info.clone(),
                                logs: logs.clone(),
                                error: res.err(),
                            });
                        }
                        WorkerCommand::QueryHardwareInfo => {
                            let mut last_err = None;
                            if adapter.is_connected() {
                                for q in ["AT+VER", "AT+ID", "AT+MODE", "AT+DR"] {
                                    if let Err(e) = Self::exec_and_log(
                                        &mut adapter,
                                        q,
                                        false,
                                        &mut device_info,
                                        &mut logs,
                                    ) {
                                        last_err = Some(e);
                                    }
                                }
                            } else {
                                last_err =
                                    Some("Cannot query info: hardware disconnected".to_string());
                            }
                            let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                connected: adapter.is_connected(),
                                device_info: device_info.clone(),
                                logs: logs.clone(),
                                error: last_err,
                            });
                        }
                        WorkerCommand::ClearHardwareLogs => {
                            logs.clear();
                            let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                connected: adapter.is_connected(),
                                device_info: device_info.clone(),
                                logs: logs.clone(),
                                error: None,
                            });
                        }
                        _ => {}
                    },
                    Err(RecvTimeoutError::Timeout) => {
                        if adapter.is_connected() {
                            match adapter.poll_unsolicited() {
                                Ok(Some(resp)) => {
                                    parse_wio_e5_response(&resp.raw, &mut device_info);
                                    logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "RX".to_string(),
                                        text: resp.raw.clone(),
                                        safety: None,
                                    });
                                    let frames = parse_unsolicited_rx_frames(&resp.raw);
                                    if !frames.is_empty() {
                                        let pkts = Self::frames_to_packets(frames, &mut hw_rx_seq);
                                        let _ = tx_hw_resp
                                            .send(WorkerResponse::HardwareRxPackets(pkts));
                                    }
                                    let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                        connected: adapter.is_connected(),
                                        device_info: device_info.clone(),
                                        logs: logs.clone(),
                                        error: None,
                                    });
                                }
                                Ok(None) => {}
                                Err(e) => {
                                    let msg = e.to_string();
                                    let _ = adapter.disconnect();
                                    logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "ERR".to_string(),
                                        text: msg.clone(),
                                        safety: None,
                                    });
                                    let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                        connected: false,
                                        device_info: device_info.clone(),
                                        logs: logs.clone(),
                                        error: Some(msg),
                                    });
                                }
                            }
                        }
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        });

        thread::spawn(move || {
            let mut engine = SimulationEngine::new(NetworkTopology::create_default_star(), 1337);
            let repo = ExperimentRepository::new(&db);

            if let Ok(list) = repo.list_experiments() {
                let _ = tx_resp.send(WorkerResponse::ExperimentsList(list));
            }
            if let Ok(pds) = repo.list_power_datasets() {
                let _ = tx_resp.send(WorkerResponse::PowerDatasetsList(pds));
            }

            let build_sim_update = |eng: &SimulationEngine| -> WorkerResponse {
                let node_counters = eng
                    .topology
                    .nodes
                    .iter()
                    .map(|(id, n)| {
                        (
                            *id,
                            (n.packets_sent, n.packets_received, n.total_airtime_ms),
                        )
                    })
                    .collect();
                WorkerResponse::SimulationUpdate {
                    virtual_time_ms: eng.virtual_time.as_ms(),
                    new_events: eng.event_history.clone(),
                    new_packets: eng.packet_history.clone(),
                    active_transmissions: eng.active_transmissions.clone(),
                    node_counters,
                }
            };

            while let Ok(cmd) = rx_cmd.recv() {
                match cmd {
                    WorkerCommand::Step => {
                        let _evs = engine.step();
                        let _ = tx_resp.send(build_sim_update(&engine));
                    }
                    WorkerCommand::AdvanceTime(delta_ms) => {
                        let target_ms = engine.virtual_time.as_ms() + delta_ms;
                        let _evs = engine.step_until(target_ms);
                        let _ = tx_resp.send(build_sim_update(&engine));
                    }
                    WorkerCommand::BatchRun(count) => {
                        let evs = engine.run_batch(count);
                        let _ = tx_resp.send(build_sim_update(&engine));
                        let _ = tx_resp.send(WorkerResponse::BatchDone {
                            virtual_time_ms: engine.virtual_time.as_ms(),
                            events_processed: evs.len(),
                        });
                    }
                    WorkerCommand::Reset => {
                        engine.reset();
                        let _ = tx_resp.send(build_sim_update(&engine));
                    }
                    WorkerCommand::Reseed(new_seed) => {
                        engine.reseed(new_seed);
                        let _ = tx_resp.send(build_sim_update(&engine));
                    }
                    WorkerCommand::InjectPacket(node_id, payload) => {
                        let _ = engine.trigger_immediate_transmission(node_id, payload);
                        let _ = tx_resp.send(build_sim_update(&engine));
                    }
                    WorkerCommand::UpdateTopology(new_topology) => {
                        let prev_ids: std::collections::HashSet<NodeId> =
                            engine.topology.nodes.keys().copied().collect();
                        let mut merged = new_topology;
                        // Preserve live worker packet counters across UI updates
                        for (id, node) in merged.nodes.iter_mut() {
                            if let Some(old) = engine.topology.nodes.get(id) {
                                node.packets_sent = old.packets_sent;
                                node.packets_received = old.packets_received;
                                node.total_airtime_ms = old.total_airtime_ms;
                            }
                        }
                        let new_end_nodes: Vec<(NodeId, f64)> = merged
                            .nodes
                            .values()
                            .filter(|n| {
                                !prev_ids.contains(&n.id)
                                    && n.role == NodeRole::EndNode
                                    && n.status == NodeStatus::Active
                            })
                            .map(|n| (n.id, n.tx_interval_secs))
                            .collect();
                        engine.topology = merged;
                        let now_ms = engine.virtual_time.as_ms();
                        for (nid, interval) in new_end_nodes {
                            let delay = (interval * 1000.0).max(200.0) as u64;
                            engine.scheduler.schedule(
                                now_ms + delay,
                                ScheduledAction::NodePeriodicTransmission { node_id: nid },
                            );
                        }
                    }
                    WorkerCommand::UpdateSimConfig(new_config) => {
                        engine.config = new_config;
                    }
                    WorkerCommand::SaveExperiment {
                        name,
                        description,
                        seed,
                        source,
                    } => {
                        let mut exp = Experiment::new(name, description, seed);
                        exp.source_type = source;
                        exp.total_packets = engine.packet_history.len() as u64;
                        exp.delivered_packets = engine
                            .packet_history
                            .iter()
                            .filter(|p| p.status == PacketStatus::Delivered)
                            .count() as u64;
                        exp.lost_packets = engine
                            .packet_history
                            .iter()
                            .filter(|p| p.status == PacketStatus::Lost)
                            .count() as u64;

                        if let Err(e) = repo.save_experiment(&exp) {
                            let _ = tx_resp.send(WorkerResponse::Error(format!(
                                "Failed to save experiment: {:?}",
                                e
                            )));
                            continue;
                        }
                        let _ = repo.save_topology(&exp.id, &engine.topology);
                        let _ = repo.save_packets(&exp.id, &engine.packet_history);

                        let _ = tx_resp.send(WorkerResponse::ExperimentSaved(exp));
                        if let Ok(list) = repo.list_experiments() {
                            let _ = tx_resp.send(WorkerResponse::ExperimentsList(list));
                        }
                    }
                    WorkerCommand::LoadExperiment(id) => match repo.get_experiment(&id) {
                        Ok(Some(exp)) => {
                            let loaded_topo = repo.load_latest_topology(&id).ok().flatten();
                            if let Some(ref t) = loaded_topo {
                                engine.topology = t.clone();
                                engine.config.mesh_routing_enabled = t.is_mesh;
                            }
                            engine.reseed(exp.seed);
                            let saved_packets = repo.load_packets(&id).unwrap_or_default();
                            if !saved_packets.is_empty() {
                                engine.packet_history = saved_packets;
                            }
                            let _ = tx_resp.send(WorkerResponse::ExperimentLoaded {
                                experiment: exp,
                                topology: loaded_topo,
                                packets: engine.packet_history.clone(),
                            });
                        }
                        Ok(None) => {
                            let _ = tx_resp.send(WorkerResponse::Error(format!(
                                "Experiment {} not found",
                                id
                            )));
                        }
                        Err(e) => {
                            let _ = tx_resp.send(WorkerResponse::Error(format!(
                                "Error loading experiment: {:?}",
                                e
                            )));
                        }
                    },
                    WorkerCommand::RefreshExperiments => {
                        if let Ok(list) = repo.list_experiments() {
                            let _ = tx_resp.send(WorkerResponse::ExperimentsList(list));
                        }
                    }
                    WorkerCommand::UpdateExperimentNotes { id, notes } => {
                        if let Err(e) = repo.update_experiment_notes(&id, &notes) {
                            let _ = tx_resp.send(WorkerResponse::Error(format!(
                                "Failed to update notes: {:?}",
                                e
                            )));
                        } else if let Ok(list) = repo.list_experiments() {
                            let _ = tx_resp.send(WorkerResponse::ExperimentsList(list));
                        }
                    }
                    WorkerCommand::SavePowerDataset(pds) => {
                        let ds_name = pds.name.clone();
                        match repo.save_power_dataset(&pds) {
                            Ok(()) => {
                                let _ = tx_resp.send(WorkerResponse::PowerDatasetSaved(ds_name));
                                if let Ok(list) = repo.list_power_datasets() {
                                    let _ = tx_resp.send(WorkerResponse::PowerDatasetsList(list));
                                }
                            }
                            Err(e) => {
                                let _ = tx_resp.send(WorkerResponse::Error(format!(
                                    "Failed to save power dataset: {:?}",
                                    e
                                )));
                            }
                        }
                    }
                    WorkerCommand::RefreshPowerDatasets => {
                        if let Ok(list) = repo.list_power_datasets() {
                            let _ = tx_resp.send(WorkerResponse::PowerDatasetsList(list));
                        }
                    }
                    WorkerCommand::DeletePowerDataset(id) => {
                        if let Err(e) = repo.delete_power_dataset(&id) {
                            let _ = tx_resp.send(WorkerResponse::Error(format!(
                                "Failed to delete power dataset: {:?}",
                                e
                            )));
                        } else if let Ok(list) = repo.list_power_datasets() {
                            let _ = tx_resp.send(WorkerResponse::PowerDatasetsList(list));
                        }
                    }
                    hw_cmd @ (WorkerCommand::RefreshSerialPorts
                    | WorkerCommand::ConnectHardware { .. }
                    | WorkerCommand::DisconnectHardware
                    | WorkerCommand::SendHardwareCommand { .. }
                    | WorkerCommand::QueryHardwareInfo
                    | WorkerCommand::ClearHardwareLogs) => {
                        let _ = tx_hw.send(hw_cmd);
                    }
                }
            }
        })
    }

    fn frames_to_packets(frames: Vec<HardwareRxFrame>, rx_seq: &mut u32) -> Vec<Packet> {
        let now_ms = Utc::now().timestamp_millis().max(0) as u64;
        frames
            .into_iter()
            .map(|frame| {
                let mut src = NodeId(0);
                let mut dst = NodeId(1);
                let mut seq = *rx_seq;
                *rx_seq = rx_seq.wrapping_add(1);
                let mut hop_count = 1u8;
                let mut ack = false;
                let preview;

                if let Ok(wf) = WireFrame::decode(&frame.payload_bytes) {
                    src = NodeId(wf.src_id as u32);
                    dst = NodeId(wf.dst_id as u32);
                    seq = wf.seq as u32;
                    hop_count = wf.hop_count;
                    ack = wf.flags.is_ack;
                    preview = match String::from_utf8(wf.payload.clone()) {
                        Ok(s) if s.chars().all(|c| !c.is_control()) => s,
                        _ => frame.payload_hex.clone(),
                    };
                } else {
                    preview = match String::from_utf8(frame.payload_bytes.clone()) {
                        Ok(s) if s.chars().all(|c| !c.is_control()) && !s.is_empty() => s,
                        _ => frame.payload_hex.clone(),
                    };
                }

                let radio = RadioConfiguration::default();
                let mut pkt = Packet::new(src, dst, seq, preview, &radio, now_ms);
                pkt.payload = frame.payload_bytes;
                pkt.status = PacketStatus::Delivered;
                pkt.transmission_start_ms = Some(now_ms);
                pkt.completed_at_ms = Some(now_ms);
                pkt.rssi_dbm = frame.rssi_dbm;
                pkt.snr_db = frame.snr_db;
                pkt.hop_count = hop_count;
                pkt.ack_received = ack;
                pkt
            })
            .collect()
    }

    fn exec_and_log(
        adapter: &mut SerialWioE5Adapter,
        raw: &str,
        confirmed: bool,
        device_info: &mut WioE5DeviceInfo,
        logs: &mut Vec<HardwareLogEntry>,
    ) -> Result<String, String> {
        let cmd = HardwareCommand::new(raw, confirmed);
        logs.push(HardwareLogEntry {
            timestamp: Utc::now(),
            direction: "TX".to_string(),
            text: cmd.raw.clone(),
            safety: Some(cmd.safety),
        });
        match adapter.send_command(&cmd) {
            Ok(resp) => {
                parse_wio_e5_response(&resp.raw, device_info);
                // Update connection state based on successful command execution
                match device_info.connection_state {
                    HardwareConnectionState::Disconnected => {
                        if adapter.is_connected() {
                            device_info.connection_state = HardwareConnectionState::PortOpened;
                        }
                    }
                    HardwareConnectionState::PortOpened => {
                        if !device_info.firmware.is_none() || !device_info.dev_addr.is_none() {
                            device_info.connection_state =
                                HardwareConnectionState::DeviceResponding;
                        }
                    }
                    HardwareConnectionState::DeviceResponding => {
                        if !device_info.mode.is_none() && !device_info.region.is_none() {
                            device_info.connection_state = HardwareConnectionState::InfoRetrieved;
                        }
                    }
                    _ => {}
                }
                let raw_out = resp.raw.clone();
                logs.push(HardwareLogEntry {
                    timestamp: Utc::now(),
                    direction: "RX".to_string(),
                    text: resp.raw,
                    safety: None,
                });
                Ok(raw_out)
            }
            Err(e) => {
                let msg = e.to_string();
                logs.push(HardwareLogEntry {
                    timestamp: Utc::now(),
                    direction: "ERR".to_string(),
                    text: msg.clone(),
                    safety: None,
                });
                Err(msg)
            }
        }
    }
}
