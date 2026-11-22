use crossbeam_channel::{Receiver, Sender};
use lorascope_domain::prelude::*;
use lorascope_simulation::prelude::*;
use lorascope_storage::prelude::*;
use std::collections::HashMap;
use std::thread;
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
    SaveExperiment {
        name: String,
        description: String,
        seed: u64,
    },
    LoadExperiment(Uuid),
    RefreshExperiments,
}

#[derive(Debug)]
pub enum WorkerResponse {
    SimulationUpdate {
        virtual_time_ms: u64,
        new_events: Vec<SimulationEventRecord>,
        new_packets: Vec<Packet>,
        active_transmissions: HashMap<PacketId, Packet>,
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

        thread::spawn(move || {
            let mut engine = SimulationEngine::new(NetworkTopology::create_default_star(), 1337);
            let repo = ExperimentRepository::new(&db);

            // Initial load of experiments
            if let Ok(list) = repo.list_experiments() {
                let _ = tx_resp.send(WorkerResponse::ExperimentsList(list));
            }

            while let Ok(cmd) = rx_cmd.recv() {
                match cmd {
                    WorkerCommand::Step => {
                        let _evs = engine.step();
                        let resp = WorkerResponse::SimulationUpdate {
                            virtual_time_ms: engine.virtual_time.as_ms(),
                            new_events: engine.event_history.clone(),
                            new_packets: engine.packet_history.clone(),
                            active_transmissions: engine.active_transmissions.clone(),
                        };
                        let _ = tx_resp.send(resp);
                    }
                    WorkerCommand::AdvanceTime(delta_ms) => {
                        let target_ms = engine.virtual_time.as_ms() + delta_ms;
                        let _evs = engine.step_until(target_ms);
                        let resp = WorkerResponse::SimulationUpdate {
                            virtual_time_ms: engine.virtual_time.as_ms(),
                            new_events: engine.event_history.clone(),
                            new_packets: engine.packet_history.clone(),
                            active_transmissions: engine.active_transmissions.clone(),
                        };
                        let _ = tx_resp.send(resp);
                    }
                    WorkerCommand::BatchRun(count) => {
                        let evs = engine.run_batch(count);
                        let resp = WorkerResponse::SimulationUpdate {
                            virtual_time_ms: engine.virtual_time.as_ms(),
                            new_events: engine.event_history.clone(),
                            new_packets: engine.packet_history.clone(),
                            active_transmissions: engine.active_transmissions.clone(),
                        };
                        let _ = tx_resp.send(resp);
                        let _ = tx_resp.send(WorkerResponse::BatchDone {
                            virtual_time_ms: engine.virtual_time.as_ms(),
                            events_processed: evs.len(),
                        });
                    }
                    WorkerCommand::Reset => {
                        engine.reset();
                        let resp = WorkerResponse::SimulationUpdate {
                            virtual_time_ms: 0,
                            new_events: Vec::new(),
                            new_packets: Vec::new(),
                            active_transmissions: HashMap::new(),
                        };
                        let _ = tx_resp.send(resp);
                    }
                    WorkerCommand::Reseed(new_seed) => {
                        engine.reseed(new_seed);
                        let resp = WorkerResponse::SimulationUpdate {
                            virtual_time_ms: 0,
                            new_events: Vec::new(),
                            new_packets: Vec::new(),
                            active_transmissions: HashMap::new(),
                        };
                        let _ = tx_resp.send(resp);
                    }
                    WorkerCommand::InjectPacket(node_id, payload) => {
                        let _ = engine.trigger_immediate_transmission(node_id, payload);
                        let resp = WorkerResponse::SimulationUpdate {
                            virtual_time_ms: engine.virtual_time.as_ms(),
                            new_events: engine.event_history.clone(),
                            new_packets: engine.packet_history.clone(),
                            active_transmissions: engine.active_transmissions.clone(),
                        };
                        let _ = tx_resp.send(resp);
                    }
                    WorkerCommand::UpdateTopology(new_topology) => {
                        engine.topology = new_topology;
                    }
                    WorkerCommand::SaveExperiment {
                        name,
                        description,
                        seed,
                    } => {
                        let mut exp = Experiment::new(name, description, seed);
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
                            }
                            engine.reseed(exp.seed);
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
                }
            }
        })
    }
}
