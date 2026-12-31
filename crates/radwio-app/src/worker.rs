use chrono::Utc;
use crossbeam_channel::{Receiver, RecvTimeoutError, Sender};
use radwio_domain::prelude::*;
use radwio_hardware::{
    discover_serial_ports, enforce_rf_gate, parse_wio_e5_response, DeviceAdapter, HardwareCommand,
    HardwareConnectionState, HardwareLogEntry, HardwareRxFrame, HardwareSessionLog,
    RxStreamAccumulator, SerialPortInfo, SerialWioE5Adapter, WioE5DeviceInfo,
};
use radwio_simulation::prelude::*;
use radwio_storage::prelude::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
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
        packets: Option<Vec<Packet>>,
        topology: Option<NetworkTopology>,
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
    ConnectSecondaryHardware {
        port: String,
        baud_rate: u32,
    },
    DisconnectSecondaryHardware,
    SendSecondaryHardwareCommand {
        raw: String,
        confirmed: bool,
    },
    QueryHardwareInfo,
    ClearHardwareLogs,
    SetRfVerification {
        regional_band: String,
        antenna_verified: bool,
    },
    SaveTopologyLayout(SavedTopologyLayout),
    DeleteTopologyLayout(Uuid),
    RefreshTopologyLayouts,
    SaveRegisteredHardwareDevice(RegisteredHardwareDevice),
    DeleteRegisteredHardwareDevice(Uuid),
    CheckForUpdates,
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
        session: HardwareSessionLog,
        error: Option<String>,
    },
    SecondaryHardwareStateUpdate {
        connected: bool,
        device_info: WioE5DeviceInfo,
        logs: Vec<HardwareLogEntry>,
        session: HardwareSessionLog,
        error: Option<String>,
    },
    HardwareRxPackets(Vec<Packet>),
    TopologyLayoutsList(Vec<SavedTopologyLayout>),
    ExperimentTopologies(HashMap<Uuid, NetworkTopology>),
    RegisteredDevicesList(Vec<RegisteredHardwareDevice>),
    UpdateCheckResult(Result<Option<crate::updates::UpdateInfo>, String>),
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
        let session_dir = session_output_dir(db_path);

        // Separate background thread for non-blocking RX polling & serial I/O so simulation never stalls.
        thread::spawn(move || {
            let mut adapter = SerialWioE5Adapter::default();
            let mut device_info = WioE5DeviceInfo::default();
            let mut logs: Vec<HardwareLogEntry> = Vec::new();
            let mut secondary_adapter = SerialWioE5Adapter::default();
            let mut secondary_device_info = WioE5DeviceInfo::default();
            let mut secondary_logs: Vec<HardwareLogEntry> = Vec::new();
            let mut rx_acc_1 = RxStreamAccumulator::default();
            let mut rx_acc_2 = RxStreamAccumulator::default();
            let mut hw_rx_seq: u32 = 1;
            let mut rf_band_label = String::new();
            let mut rf_antenna_verified = false;
            let mut session = HardwareSessionLog::default();
            let mut session_floor: usize = 0;
            let mut session_cursor: usize = 0;
            let mut secondary_session = HardwareSessionLog::default();
            let mut secondary_session_floor: usize = 0;
            let mut secondary_session_cursor: usize = 0;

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
                            if !session.entries.is_empty() {
                                sync_session(
                                    &mut session,
                                    session_floor,
                                    &mut session_cursor,
                                    &logs,
                                    &device_info,
                                );
                                match archive_session(&mut session, &session_dir) {
                                    Ok(path) => logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "SYS".to_string(),
                                        text: format!(
                                            "Previous hardware session archived to {}",
                                            path.display()
                                        ),
                                        safety: None,
                                    }),
                                    Err(e) => logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "ERR".to_string(),
                                        text: format!("Could not archive previous session: {e}"),
                                        safety: None,
                                    }),
                                }
                            }
                            session = HardwareSessionLog::new(Uuid::new_v4().to_string());
                            session.port_path = Some(port.clone());
                            session.baud_rate = Some(baud_rate);
                            session_floor = logs.len();
                            session_cursor = session_floor;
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
                                    let last_err = Self::probe_connected_device(
                                        &mut adapter,
                                        &mut device_info,
                                        &mut logs,
                                    );
                                    // Derive the honest state from the responses, then
                                    // arm the RF gate only if every precondition holds.
                                    if device_info.connection_state
                                        == HardwareConnectionState::Disconnected
                                    {
                                        device_info.connection_state =
                                            HardwareConnectionState::DeviceResponding;
                                    }
                                    if device_info.mode.is_some() && device_info.region.is_some() {
                                        device_info.connection_state =
                                            HardwareConnectionState::InfoRetrieved;
                                    }
                                    let readiness = device_info
                                        .refresh_rf_state(&rf_band_label, rf_antenna_verified);
                                    if readiness.ready {
                                        logs.push(HardwareLogEntry {
                                            timestamp: Utc::now(),
                                            direction: "SYS".to_string(),
                                            text: "RF gate armed: antenna verified and band matches the device".to_string(),
                                            safety: None,
                                        });
                                    } else if !rf_band_label.is_empty() || rf_antenna_verified {
                                        logs.push(HardwareLogEntry {
                                            timestamp: Utc::now(),
                                            direction: "SYS".to_string(),
                                            text: format!(
                                                "RF gate blocked: {}",
                                                readiness.blockers.join("; ")
                                            ),
                                            safety: None,
                                        });
                                    }
                                    sync_session(
                                        &mut session,
                                        session_floor,
                                        &mut session_cursor,
                                        &logs,
                                        &device_info,
                                    );
                                    let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                        connected: true,
                                        device_info: device_info.clone(),
                                        logs: logs.clone(),
                                        session: session.clone(),
                                        error: last_err,
                                    });
                                }
                                Err(e) => {
                                    let msg = e.to_string();
                                    logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "ERR".to_string(),
                                        text: msg.clone(),
                                        safety: None,
                                    });
                                    sync_session(
                                        &mut session,
                                        session_floor,
                                        &mut session_cursor,
                                        &logs,
                                        &device_info,
                                    );
                                    match archive_session(&mut session, &session_dir) {
                                        Ok(path) => logs.push(HardwareLogEntry {
                                            timestamp: Utc::now(),
                                            direction: "SYS".to_string(),
                                            text: format!(
                                                "Failed-connection session archived to {}",
                                                path.display()
                                            ),
                                            safety: None,
                                        }),
                                        Err(archive_err) => logs.push(HardwareLogEntry {
                                            timestamp: Utc::now(),
                                            direction: "ERR".to_string(),
                                            text: format!(
                                                "Could not archive failed-connection session: {archive_err}"
                                            ),
                                            safety: None,
                                        }),
                                    }
                                    sync_session(
                                        &mut session,
                                        session_floor,
                                        &mut session_cursor,
                                        &logs,
                                        &device_info,
                                    );
                                    device_info = WioE5DeviceInfo::default();
                                    let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                        connected: false,
                                        device_info: device_info.clone(),
                                        logs: logs.clone(),
                                        session: session.clone(),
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
                            sync_session(
                                &mut session,
                                session_floor,
                                &mut session_cursor,
                                &logs,
                                &device_info,
                            );
                            match archive_session(&mut session, &session_dir) {
                                Ok(path) => logs.push(HardwareLogEntry {
                                    timestamp: Utc::now(),
                                    direction: "SYS".to_string(),
                                    text: format!(
                                        "Hardware session archived to {}",
                                        path.display()
                                    ),
                                    safety: None,
                                }),
                                Err(e) => logs.push(HardwareLogEntry {
                                    timestamp: Utc::now(),
                                    direction: "ERR".to_string(),
                                    text: format!("Could not archive hardware session: {e}"),
                                    safety: None,
                                }),
                            }
                            sync_session(
                                &mut session,
                                session_floor,
                                &mut session_cursor,
                                &logs,
                                &device_info,
                            );
                            let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                connected: false,
                                device_info: device_info.clone(),
                                logs: logs.clone(),
                                session: session.clone(),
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
                                let frames = rx_acc_1.push_chunk(raw_resp);
                                if !frames.is_empty() {
                                    let pkts = Self::frames_to_packets(frames, &mut hw_rx_seq, 1);
                                    let _ =
                                        tx_hw_resp.send(WorkerResponse::HardwareRxPackets(pkts));
                                }
                            }
                            if device_info.connection_state.is_healthy() {
                                let _ = device_info
                                    .refresh_rf_state(&rf_band_label, rf_antenna_verified);
                            }
                            sync_session(
                                &mut session,
                                session_floor,
                                &mut session_cursor,
                                &logs,
                                &device_info,
                            );
                            let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                connected: adapter.is_connected(),
                                device_info: device_info.clone(),
                                logs: logs.clone(),
                                session: session.clone(),
                                error: res.err(),
                            });
                        }
                        WorkerCommand::QueryHardwareInfo => {
                            let mut last_err = None;
                            if adapter.is_connected() {
                                for q in ["AT+VER", "AT+ID", "AT+MODE"] {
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
                                let in_test_mode = device_info
                                    .mode
                                    .as_deref()
                                    .is_some_and(|m| m.eq_ignore_ascii_case("TEST"));
                                let cfg_query = if in_test_mode { "AT+TEST=?" } else { "AT+DR" };
                                if let Err(e) = Self::exec_and_log(
                                    &mut adapter,
                                    cfg_query,
                                    false,
                                    &mut device_info,
                                    &mut logs,
                                ) {
                                    last_err = Some(e);
                                }
                            } else {
                                last_err =
                                    Some("Cannot query info: hardware disconnected".to_string());
                            }
                            if device_info.connection_state.is_healthy() {
                                let _ = device_info
                                    .refresh_rf_state(&rf_band_label, rf_antenna_verified);
                            }
                            sync_session(
                                &mut session,
                                session_floor,
                                &mut session_cursor,
                                &logs,
                                &device_info,
                            );
                            let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                connected: adapter.is_connected(),
                                device_info: device_info.clone(),
                                logs: logs.clone(),
                                session: session.clone(),
                                error: last_err,
                            });
                        }
                        WorkerCommand::SetRfVerification {
                            regional_band,
                            antenna_verified,
                        } => {
                            rf_band_label = regional_band;
                            rf_antenna_verified = antenna_verified;

                            if device_info.connection_state.is_healthy() {
                                let readiness = device_info
                                    .refresh_rf_state(&rf_band_label, rf_antenna_verified);
                                logs.push(HardwareLogEntry {
                                    timestamp: Utc::now(),
                                    direction: "SYS".to_string(),
                                    text: if readiness.ready {
                                        "RF gate armed: antenna verified and band matches the device"
                                            .to_string()
                                    } else {
                                        format!(
                                            "RF gate blocked: {}",
                                            readiness.blockers.join("; ")
                                        )
                                    },
                                    safety: None,
                                });
                                sync_session(
                                    &mut session,
                                    session_floor,
                                    &mut session_cursor,
                                    &logs,
                                    &device_info,
                                );
                                let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                    connected: adapter.is_connected(),
                                    device_info: device_info.clone(),
                                    logs: logs.clone(),
                                    session: session.clone(),
                                    error: None,
                                });
                            }

                            if secondary_device_info.connection_state.is_healthy() {
                                let readiness = secondary_device_info
                                    .refresh_rf_state(&rf_band_label, rf_antenna_verified);
                                secondary_logs.push(HardwareLogEntry {
                                    timestamp: Utc::now(),
                                    direction: "SYS".to_string(),
                                    text: if readiness.ready {
                                        "RF gate armed: antenna verified and band matches the device"
                                            .to_string()
                                    } else {
                                        format!(
                                            "RF gate blocked: {}",
                                            readiness.blockers.join("; ")
                                        )
                                    },
                                    safety: None,
                                });
                                sync_session(
                                    &mut secondary_session,
                                    secondary_session_floor,
                                    &mut secondary_session_cursor,
                                    &secondary_logs,
                                    &secondary_device_info,
                                );
                                let _ =
                                    tx_hw_resp.send(WorkerResponse::SecondaryHardwareStateUpdate {
                                        connected: secondary_adapter.is_connected(),
                                        device_info: secondary_device_info.clone(),
                                        logs: secondary_logs.clone(),
                                        session: secondary_session.clone(),
                                        error: None,
                                    });
                            }
                        }
                        WorkerCommand::ClearHardwareLogs => {
                            sync_session(
                                &mut session,
                                session_floor,
                                &mut session_cursor,
                                &logs,
                                &device_info,
                            );
                            sync_session(
                                &mut secondary_session,
                                secondary_session_floor,
                                &mut secondary_session_cursor,
                                &secondary_logs,
                                &secondary_device_info,
                            );
                            // Clearing the live monitor must not erase the durable session.
                            logs.clear();
                            secondary_logs.clear();
                            session_floor = 0;
                            session_cursor = 0;
                            secondary_session_floor = 0;
                            secondary_session_cursor = 0;
                            let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                connected: adapter.is_connected(),
                                device_info: device_info.clone(),
                                logs: logs.clone(),
                                session: session.clone(),
                                error: None,
                            });
                            let _ = tx_hw_resp.send(WorkerResponse::SecondaryHardwareStateUpdate {
                                connected: secondary_adapter.is_connected(),
                                device_info: secondary_device_info.clone(),
                                logs: secondary_logs.clone(),
                                session: secondary_session.clone(),
                                error: None,
                            });
                        }
                        WorkerCommand::ConnectSecondaryHardware { port, baud_rate } => {
                            if !secondary_session.entries.is_empty() {
                                sync_session(
                                    &mut secondary_session,
                                    secondary_session_floor,
                                    &mut secondary_session_cursor,
                                    &secondary_logs,
                                    &secondary_device_info,
                                );
                                match archive_session(&mut secondary_session, &session_dir) {
                                    Ok(path) => secondary_logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "SYS".to_string(),
                                        text: format!(
                                            "Previous Node-2 session archived to {}",
                                            path.display()
                                        ),
                                        safety: None,
                                    }),
                                    Err(e) => secondary_logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "ERR".to_string(),
                                        text: format!("Could not archive previous session: {e}"),
                                        safety: None,
                                    }),
                                }
                            }
                            secondary_session = HardwareSessionLog::new(Uuid::new_v4().to_string());
                            secondary_session.port_path = Some(port.clone());
                            secondary_session.baud_rate = Some(baud_rate);
                            secondary_session_floor = secondary_logs.len();
                            secondary_session_cursor = secondary_session_floor;
                            secondary_device_info = WioE5DeviceInfo {
                                port: Some(port.clone()),
                                baud_rate,
                                ..Default::default()
                            };
                            match secondary_adapter.connect(&port, baud_rate) {
                                Ok(()) => {
                                    secondary_logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "SYS".to_string(),
                                        text: format!(
                                            "Node-2 connected to {} ({} 8N1)",
                                            port, baud_rate
                                        ),
                                        safety: None,
                                    });
                                    let last_err = Self::probe_connected_device(
                                        &mut secondary_adapter,
                                        &mut secondary_device_info,
                                        &mut secondary_logs,
                                    );
                                    if secondary_device_info.connection_state
                                        == HardwareConnectionState::Disconnected
                                    {
                                        secondary_device_info.connection_state =
                                            HardwareConnectionState::DeviceResponding;
                                    }
                                    if secondary_device_info.mode.is_some()
                                        && secondary_device_info.region.is_some()
                                    {
                                        secondary_device_info.connection_state =
                                            HardwareConnectionState::InfoRetrieved;
                                    }
                                    let readiness = secondary_device_info
                                        .refresh_rf_state(&rf_band_label, rf_antenna_verified);
                                    if readiness.ready {
                                        secondary_logs.push(HardwareLogEntry {
                                            timestamp: Utc::now(),
                                            direction: "SYS".to_string(),
                                            text: "RF gate armed: antenna verified and band matches the device".to_string(),
                                            safety: None,
                                        });
                                    } else if !rf_band_label.is_empty() || rf_antenna_verified {
                                        secondary_logs.push(HardwareLogEntry {
                                            timestamp: Utc::now(),
                                            direction: "SYS".to_string(),
                                            text: format!(
                                                "RF gate blocked: {}",
                                                readiness.blockers.join("; ")
                                            ),
                                            safety: None,
                                        });
                                    }
                                    let _ = tx_hw_resp.send(
                                        WorkerResponse::SecondaryHardwareStateUpdate {
                                            connected: true,
                                            device_info: secondary_device_info.clone(),
                                            logs: secondary_logs.clone(),
                                            session: secondary_session.clone(),
                                            error: last_err,
                                        },
                                    );
                                }
                                Err(e) => {
                                    let msg = e.to_string();
                                    secondary_device_info = WioE5DeviceInfo::default();
                                    secondary_logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "ERR".to_string(),
                                        text: msg.clone(),
                                        safety: None,
                                    });
                                    sync_session(
                                        &mut secondary_session,
                                        secondary_session_floor,
                                        &mut secondary_session_cursor,
                                        &secondary_logs,
                                        &secondary_device_info,
                                    );
                                    match archive_session(&mut secondary_session, &session_dir) {
                                        Ok(path) => secondary_logs.push(HardwareLogEntry {
                                            timestamp: Utc::now(),
                                            direction: "SYS".to_string(),
                                            text: format!(
                                                "Failed-connection Node-2 session archived to {}",
                                                path.display()
                                            ),
                                            safety: None,
                                        }),
                                        Err(archive_err) => secondary_logs.push(HardwareLogEntry {
                                            timestamp: Utc::now(),
                                            direction: "ERR".to_string(),
                                            text: format!(
                                                "Could not archive failed-connection session: {archive_err}"
                                            ),
                                            safety: None,
                                        }),
                                    }
                                    let _ = tx_hw_resp.send(
                                        WorkerResponse::SecondaryHardwareStateUpdate {
                                            connected: false,
                                            device_info: secondary_device_info.clone(),
                                            logs: secondary_logs.clone(),
                                            session: secondary_session.clone(),
                                            error: Some(msg),
                                        },
                                    );
                                }
                            }
                        }
                        WorkerCommand::DisconnectSecondaryHardware => {
                            let _ = secondary_adapter.disconnect();
                            secondary_device_info = WioE5DeviceInfo::default();
                            secondary_logs.push(HardwareLogEntry {
                                timestamp: Utc::now(),
                                direction: "SYS".to_string(),
                                text: "Node-2 disconnected serial port".to_string(),
                                safety: None,
                            });
                            sync_session(
                                &mut secondary_session,
                                secondary_session_floor,
                                &mut secondary_session_cursor,
                                &secondary_logs,
                                &secondary_device_info,
                            );
                            match archive_session(&mut secondary_session, &session_dir) {
                                Ok(path) => secondary_logs.push(HardwareLogEntry {
                                    timestamp: Utc::now(),
                                    direction: "SYS".to_string(),
                                    text: format!("Node-2 session archived to {}", path.display()),
                                    safety: None,
                                }),
                                Err(e) => secondary_logs.push(HardwareLogEntry {
                                    timestamp: Utc::now(),
                                    direction: "ERR".to_string(),
                                    text: format!("Could not archive Node-2 session: {e}"),
                                    safety: None,
                                }),
                            }
                            let _ = tx_hw_resp.send(WorkerResponse::SecondaryHardwareStateUpdate {
                                connected: false,
                                device_info: secondary_device_info.clone(),
                                logs: secondary_logs.clone(),
                                session: secondary_session.clone(),
                                error: None,
                            });
                        }
                        WorkerCommand::SendSecondaryHardwareCommand { raw, confirmed } => {
                            let res = Self::exec_and_log(
                                &mut secondary_adapter,
                                &raw,
                                confirmed,
                                &mut secondary_device_info,
                                &mut secondary_logs,
                            );
                            if let Ok(ref raw_resp) = res {
                                let frames = rx_acc_2.push_chunk(raw_resp);
                                if !frames.is_empty() {
                                    let pkts = Self::frames_to_packets(frames, &mut hw_rx_seq, 2);
                                    let _ =
                                        tx_hw_resp.send(WorkerResponse::HardwareRxPackets(pkts));
                                }
                            }
                            if secondary_device_info.connection_state.is_healthy() {
                                let _ = secondary_device_info
                                    .refresh_rf_state(&rf_band_label, rf_antenna_verified);
                            }
                            sync_session(
                                &mut secondary_session,
                                secondary_session_floor,
                                &mut secondary_session_cursor,
                                &secondary_logs,
                                &secondary_device_info,
                            );
                            let _ = tx_hw_resp.send(WorkerResponse::SecondaryHardwareStateUpdate {
                                connected: secondary_adapter.is_connected(),
                                device_info: secondary_device_info.clone(),
                                logs: secondary_logs.clone(),
                                session: secondary_session.clone(),
                                error: res.err(),
                            });
                        }
                        _ => {}
                    },
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => break,
                }

                // Always poll both connected Wio-E5 ports for unsolicited RX frames (even during active TX)
                {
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
                                let frames = rx_acc_1.push_chunk(&resp.raw);
                                if !frames.is_empty() {
                                    let pkts = Self::frames_to_packets(frames, &mut hw_rx_seq, 1);
                                    let _ =
                                        tx_hw_resp.send(WorkerResponse::HardwareRxPackets(pkts));
                                }
                                let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                    connected: adapter.is_connected(),
                                    device_info: device_info.clone(),
                                    logs: logs.clone(),
                                    session: session.clone(),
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
                                sync_session(
                                    &mut session,
                                    session_floor,
                                    &mut session_cursor,
                                    &logs,
                                    &device_info,
                                );
                                match archive_session(&mut session, &session_dir) {
                                    Ok(path) => logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "SYS".to_string(),
                                        text: format!(
                                            "Hardware session archived after transport error to {}",
                                            path.display()
                                        ),
                                        safety: None,
                                    }),
                                    Err(archive_err) => logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "ERR".to_string(),
                                        text: format!(
                                            "Could not archive hardware session: {archive_err}"
                                        ),
                                        safety: None,
                                    }),
                                }
                                sync_session(
                                    &mut session,
                                    session_floor,
                                    &mut session_cursor,
                                    &logs,
                                    &device_info,
                                );
                                let _ = tx_hw_resp.send(WorkerResponse::HardwareStateUpdate {
                                    connected: false,
                                    device_info: device_info.clone(),
                                    logs: logs.clone(),
                                    session: session.clone(),
                                    error: Some(msg),
                                });
                            }
                        }
                    }
                    if secondary_adapter.is_connected() {
                        match secondary_adapter.poll_unsolicited() {
                            Ok(Some(resp)) => {
                                parse_wio_e5_response(&resp.raw, &mut secondary_device_info);
                                secondary_logs.push(HardwareLogEntry {
                                    timestamp: Utc::now(),
                                    direction: "RX".to_string(),
                                    text: resp.raw.clone(),
                                    safety: None,
                                });
                                let frames = rx_acc_2.push_chunk(&resp.raw);
                                if !frames.is_empty() {
                                    let pkts = Self::frames_to_packets(frames, &mut hw_rx_seq, 2);
                                    let _ =
                                        tx_hw_resp.send(WorkerResponse::HardwareRxPackets(pkts));
                                }
                                sync_session(
                                    &mut secondary_session,
                                    secondary_session_floor,
                                    &mut secondary_session_cursor,
                                    &secondary_logs,
                                    &secondary_device_info,
                                );
                                let _ =
                                    tx_hw_resp.send(WorkerResponse::SecondaryHardwareStateUpdate {
                                        connected: secondary_adapter.is_connected(),
                                        device_info: secondary_device_info.clone(),
                                        logs: secondary_logs.clone(),
                                        session: secondary_session.clone(),
                                        error: None,
                                    });
                            }
                            Ok(None) => {}
                            Err(e) => {
                                let msg = e.to_string();
                                let _ = secondary_adapter.disconnect();
                                secondary_logs.push(HardwareLogEntry {
                                    timestamp: Utc::now(),
                                    direction: "ERR".to_string(),
                                    text: msg.clone(),
                                    safety: None,
                                });
                                sync_session(
                                    &mut secondary_session,
                                    secondary_session_floor,
                                    &mut secondary_session_cursor,
                                    &secondary_logs,
                                    &secondary_device_info,
                                );
                                match archive_session(&mut secondary_session, &session_dir) {
                                    Ok(path) => secondary_logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "SYS".to_string(),
                                        text: format!(
                                            "Node-2 session archived after transport error to {}",
                                            path.display()
                                        ),
                                        safety: None,
                                    }),
                                    Err(archive_err) => secondary_logs.push(HardwareLogEntry {
                                        timestamp: Utc::now(),
                                        direction: "ERR".to_string(),
                                        text: format!(
                                            "Could not archive Node-2 session: {archive_err}"
                                        ),
                                        safety: None,
                                    }),
                                }
                                sync_session(
                                    &mut secondary_session,
                                    secondary_session_floor,
                                    &mut secondary_session_cursor,
                                    &secondary_logs,
                                    &secondary_device_info,
                                );
                                let _ =
                                    tx_hw_resp.send(WorkerResponse::SecondaryHardwareStateUpdate {
                                        connected: false,
                                        device_info: secondary_device_info.clone(),
                                        logs: secondary_logs.clone(),
                                        session: secondary_session.clone(),
                                        error: Some(msg),
                                    });
                            }
                        }
                    }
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
            if let Ok(layouts) = repo.list_topology_layouts() {
                let _ = tx_resp.send(WorkerResponse::TopologyLayoutsList(layouts));
            }
            if let Ok(exp_topos) = repo.list_experiment_topologies() {
                let _ = tx_resp.send(WorkerResponse::ExperimentTopologies(exp_topos));
            }
            if let Ok(devs) = repo.list_registered_hardware_devices() {
                let _ = tx_resp.send(WorkerResponse::RegisteredDevicesList(devs));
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
                        packets,
                        topology,
                    } => {
                        let packets_to_save = packets.as_deref().unwrap_or(&engine.packet_history);
                        let topo_to_save = topology.as_ref().unwrap_or(&engine.topology);
                        let mut exp = Experiment::new(name, description, seed);
                        exp.source_type = source;
                        exp.total_packets = packets_to_save.len() as u64;
                        exp.delivered_packets = packets_to_save
                            .iter()
                            .filter(|p| p.status == PacketStatus::Delivered)
                            .count() as u64;
                        exp.lost_packets = packets_to_save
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
                        if let Err(e) = repo.save_topology(&exp.id, topo_to_save) {
                            let _ = tx_resp.send(WorkerResponse::Error(format!(
                                "Failed to save topology: {:?}",
                                e
                            )));
                            continue;
                        }
                        if let Err(e) = repo.save_packets(&exp.id, packets_to_save) {
                            let _ = tx_resp.send(WorkerResponse::Error(format!(
                                "Failed to save packets: {:?}",
                                e
                            )));
                            continue;
                        }

                        let _ = tx_resp.send(WorkerResponse::ExperimentSaved(exp));
                        if let Ok(list) = repo.list_experiments() {
                            let _ = tx_resp.send(WorkerResponse::ExperimentsList(list));
                        }
                        if let Ok(exp_topos) = repo.list_experiment_topologies() {
                            let _ = tx_resp.send(WorkerResponse::ExperimentTopologies(exp_topos));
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
                    WorkerCommand::SaveTopologyLayout(layout) => {
                        if let Err(e) = repo.save_topology_layout(&layout) {
                            let _ = tx_resp.send(WorkerResponse::Error(format!(
                                "Failed to save topology layout: {:?}",
                                e
                            )));
                        } else if let Ok(list) = repo.list_topology_layouts() {
                            let _ = tx_resp.send(WorkerResponse::TopologyLayoutsList(list));
                        }
                    }
                    WorkerCommand::DeleteTopologyLayout(id) => {
                        if let Err(e) = repo.delete_topology_layout(&id) {
                            let _ = tx_resp.send(WorkerResponse::Error(format!(
                                "Failed to delete topology layout: {:?}",
                                e
                            )));
                        } else if let Ok(list) = repo.list_topology_layouts() {
                            let _ = tx_resp.send(WorkerResponse::TopologyLayoutsList(list));
                        }
                    }
                    WorkerCommand::RefreshTopologyLayouts => {
                        if let Ok(list) = repo.list_topology_layouts() {
                            let _ = tx_resp.send(WorkerResponse::TopologyLayoutsList(list));
                        }
                    }
                    WorkerCommand::SaveRegisteredHardwareDevice(device) => {
                        if let Err(e) = repo.save_registered_hardware_device(&device) {
                            let _ = tx_resp.send(WorkerResponse::Error(format!(
                                "Failed to save hardware device record: {:?}",
                                e
                            )));
                        } else if let Ok(list) = repo.list_registered_hardware_devices() {
                            let _ = tx_resp.send(WorkerResponse::RegisteredDevicesList(list));
                        }
                    }
                    WorkerCommand::DeleteRegisteredHardwareDevice(id) => {
                        if let Err(e) = repo.delete_registered_hardware_device(&id) {
                            let _ = tx_resp.send(WorkerResponse::Error(format!(
                                "Failed to delete hardware device record: {:?}",
                                e
                            )));
                        } else if let Ok(list) = repo.list_registered_hardware_devices() {
                            let _ = tx_resp.send(WorkerResponse::RegisteredDevicesList(list));
                        }
                    }
                    WorkerCommand::CheckForUpdates => {
                        let tx_upd = tx_resp.clone();
                        thread::spawn(move || {
                            let res = crate::updates::check_for_update(
                                env!("CARGO_PKG_VERSION"),
                                crate::updates::REPOSITORY,
                            );
                            let _ = tx_upd.send(WorkerResponse::UpdateCheckResult(res));
                        });
                    }
                    hw_cmd @ (WorkerCommand::RefreshSerialPorts
                    | WorkerCommand::ConnectHardware { .. }
                    | WorkerCommand::DisconnectHardware
                    | WorkerCommand::SendHardwareCommand { .. }
                    | WorkerCommand::ConnectSecondaryHardware { .. }
                    | WorkerCommand::DisconnectSecondaryHardware
                    | WorkerCommand::SendSecondaryHardwareCommand { .. }
                    | WorkerCommand::QueryHardwareInfo
                    | WorkerCommand::ClearHardwareLogs
                    | WorkerCommand::SetRfVerification { .. }) => {
                        let _ = tx_hw.send(hw_cmd);
                    }
                }
            }
        })
    }

    fn frames_to_packets(
        frames: Vec<HardwareRxFrame>,
        rx_seq: &mut u32,
        rx_node_id: u32,
    ) -> Vec<Packet> {
        let now_ms = Utc::now().timestamp_millis().max(0) as u64;
        let default_src = if rx_node_id == 2 { 1 } else { 2 };
        frames
            .into_iter()
            .map(|frame| {
                let mut src = NodeId(default_src);
                let mut dst = NodeId(rx_node_id);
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
                let mut pkt =
                    Packet::new(src, dst, seq, preview, &radio, now_ms, DataSource::Hardware);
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

    fn probe_connected_device(
        adapter: &mut SerialWioE5Adapter,
        info: &mut WioE5DeviceInfo,
        logs: &mut Vec<HardwareLogEntry>,
    ) -> Option<String> {
        let mut last_err = None;
        for q in ["AT", "AT+VER", "AT+ID", "AT+MODE"] {
            if let Err(e) = Self::exec_and_log(adapter, q, false, info, logs) {
                last_err = Some(e);
            }
        }
        // In LoRaWAN mode query AT+DR; in TEST mode AT+DR returns ERROR(-12) and
        // AT+TEST=? below reports "+TEST: RFCFG F:<Hz>, SF..., BW..., POW:..." instead.
        let in_test_mode = info
            .mode
            .as_deref()
            .is_some_and(|m| m.eq_ignore_ascii_case("TEST"));
        if !in_test_mode {
            if let Err(e) = Self::exec_and_log(adapter, "AT+DR", false, info, logs) {
                last_err = Some(e);
            }
            if info.region.is_none() {
                let _ = Self::exec_and_log(adapter, "AT+DR", false, info, logs);
            }
        }
        // Probe raw-LoRa test capability without failing connection if firmware restricts AT+TEST
        let test_probe = Self::exec_and_log(adapter, "AT+TEST=?", false, info, logs).ok();
        info.capabilities =
            radwio_hardware::detect_device_capabilities(info.profile, info, test_probe.as_deref());
        if !info.capabilities.supports_raw_lora_test
            && matches!(
                info.profile,
                radwio_hardware::DeviceProfile::WioE5AtFirmware
                    | radwio_hardware::DeviceProfile::WioE5Mini
            )
        {
            info.profile = radwio_hardware::DeviceProfile::WioE5RestrictedAt;
        }
        logs.push(HardwareLogEntry {
            timestamp: Utc::now(),
            direction: "SYS".to_string(),
            text: format!(
                "Detected profile: {} (raw_lora={}, lorawan_at={})",
                info.profile.label(),
                info.capabilities.supports_raw_lora_test,
                info.capabilities.supports_lorawan_at
            ),
            safety: None,
        });
        last_err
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
        if let Err(e) = enforce_rf_gate(&cmd, device_info.connection_state) {
            let msg = e.to_string();
            logs.push(HardwareLogEntry {
                timestamp: Utc::now(),
                direction: "ERR".to_string(),
                text: msg.clone(),
                safety: None,
            });
            return Err(msg);
        }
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
                        let upper = resp.raw.to_ascii_uppercase();
                        let got_valid_reply = device_info.firmware.is_some()
                            || device_info.dev_addr.is_some()
                            || upper.contains("OK")
                            || upper.contains("+AT:")
                            || upper.contains("+MODE:")
                            || upper.contains("+TEST:");
                        if got_valid_reply {
                            device_info.connection_state =
                                HardwareConnectionState::DeviceResponding;
                        }
                    }
                    HardwareConnectionState::DeviceResponding
                        if !device_info.mode.is_none() && !device_info.region.is_none() =>
                    {
                        device_info.connection_state = HardwareConnectionState::InfoRetrieved;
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

/// Directory for durable hardware validation session logs.
fn session_output_dir(db_path: &str) -> PathBuf {
    let base = if db_path.is_empty() || db_path == ":memory:" {
        std::env::current_dir().unwrap_or_default()
    } else {
        Path::new(db_path)
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
    };
    base.join("hardware_sessions")
}

/// Mirror newly appended live log entries into the durable session log.
fn sync_session(
    session: &mut HardwareSessionLog,
    floor: usize,
    cursor: &mut usize,
    logs: &[HardwareLogEntry],
    device_info: &WioE5DeviceInfo,
) {
    let start = (*cursor).clamp(floor.min(logs.len()), logs.len());
    for entry in logs.iter().skip(start) {
        session.add_entry(entry.clone());
    }
    *cursor = logs.len();
    session.device_info = Some(device_info.clone());
}

/// Finalize and write the session as JSON. Raw entries are preserved verbatim.
fn archive_session(session: &mut HardwareSessionLog, dir: &Path) -> Result<PathBuf, String> {
    if session.entries.is_empty() {
        return Err("session has no entries".to_string());
    }
    if session.ended_at.is_none() {
        session.finalize();
    }
    std::fs::create_dir_all(dir).map_err(|e| format!("create session directory: {e}"))?;
    let path = dir.join(format!("hardware-session-{}.json", session.session_id));
    let json =
        serde_json::to_string_pretty(session).map_err(|e| format!("serialize session: {e}"))?;
    std::fs::write(&path, json).map_err(|e| format!("write session: {e}"))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(direction: &str, text: &str) -> HardwareLogEntry {
        HardwareLogEntry {
            timestamp: Utc::now(),
            direction: direction.to_string(),
            text: text.to_string(),
            safety: None,
        }
    }

    #[test]
    fn session_sync_mirrors_only_new_entries_and_counts_errors() {
        let mut session = HardwareSessionLog::new("session-1".to_string());
        let info = WioE5DeviceInfo::default();
        let mut cursor = 0usize;
        let logs = vec![
            entry("TX", "AT"),
            entry("RX", "+TEST: RXLRPKT 00"),
            entry("ERR", "read failure"),
            entry("SYS", "command timeout"),
        ];

        sync_session(&mut session, 0, &mut cursor, &logs, &info);
        assert_eq!(session.entries.len(), 4);
        assert_eq!(session.error_count, 1);
        assert_eq!(session.timeout_count, 1);
        assert_eq!(session.rx_frame_count, 1);

        // Re-syncing with no new entries must not duplicate them.
        sync_session(&mut session, 0, &mut cursor, &logs, &info);
        assert_eq!(session.entries.len(), 4);

        let mut grown = logs.clone();
        grown.push(entry("RX", "+TEST: RXLRPKT 01"));
        sync_session(&mut session, 0, &mut cursor, &grown, &info);
        assert_eq!(session.entries.len(), 5);
        assert_eq!(session.rx_frame_count, 2);
    }

    #[test]
    fn session_sync_respects_clear_floor() {
        let mut session = HardwareSessionLog::new("session-2".to_string());
        let info = WioE5DeviceInfo::default();
        let mut cursor = 0usize;
        let logs = vec![entry("TX", "AT")];
        sync_session(&mut session, 0, &mut cursor, &logs, &info);
        assert_eq!(session.entries.len(), 1);

        // The live monitor is cleared; the session keeps the old entry and only
        // mirrors what happens after the new floor.
        let cleared = Vec::new();
        sync_session(&mut session, 0, &mut cursor, &cleared, &info);
        assert_eq!(session.entries.len(), 1);

        let fresh = vec![entry("SYS", "connected")];
        sync_session(&mut session, 0, &mut cursor, &fresh, &info);
        assert_eq!(session.entries.len(), 2);
    }

    #[test]
    fn archive_session_writes_json_and_finalizes() {
        let mut session = HardwareSessionLog::new(Uuid::new_v4().to_string());
        session.add_entry(entry("SYS", "connected"));
        let dir = std::env::temp_dir().join(format!("radwio-session-test-{}", Uuid::new_v4()));
        let path = archive_session(&mut session, &dir).expect("archive should succeed");
        assert!(path.exists());
        assert!(session.ended_at.is_some());

        let raw = std::fs::read_to_string(&path).expect("session file readable");
        let parsed: HardwareSessionLog =
            serde_json::from_str(&raw).expect("session JSON should round-trip");
        assert_eq!(parsed.session_id, session.session_id);
        assert_eq!(parsed.entries.len(), 1);
        assert!(parsed.ended_at.is_some());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn archive_session_rejects_empty_session() {
        let mut session = HardwareSessionLog::new("empty".to_string());
        let dir = std::env::temp_dir().join(format!("radwio-session-test-{}", Uuid::new_v4()));
        assert!(archive_session(&mut session, &dir).is_err());
        assert!(!dir.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
