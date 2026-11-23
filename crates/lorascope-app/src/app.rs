use crossbeam_channel::{Receiver, Sender};
use eframe::egui::{self, RichText};
use lorascope_analytics::PacketStats;
use lorascope_domain::prelude::*;
use lorascope_ui::prelude::*;
use std::collections::HashMap;
use std::time::Instant;

use crate::worker::{WorkerCommand, WorkerResponse};

pub struct LoraScopeApp {
    // Navigation & Layout
    pub navigation: NavigationSection,
    #[allow(dead_code)]
    pub bottom_tab: BottomTab,
    pub playback: PlaybackState,
    pub speed_factor: f64,
    pub is_simulation_mode: bool,
    pub metrics_time_range: usize,

    // Timing
    pub last_frame_time: Instant,
    pub virtual_time_ms: u64,
    pub accumulated_advance_ms: f64,

    // Core Domain Data
    pub topology: NetworkTopology,
    pub active_transmissions: HashMap<PacketId, Packet>,
    pub packets: Vec<Packet>,
    pub events: Vec<SimulationEventRecord>,
    pub stats: PacketStats,
    pub experiments: Vec<Experiment>,

    // Selections
    pub selected_node_id: Option<NodeId>,
    pub selected_packet_id: Option<PacketId>,
    pub filters: AnalyzerFilters,

    // Controls
    pub seed: u64,
    pub batch_event_count: usize,
    pub current_exp_name: String,
    pub current_exp_desc: String,
    pub save_dialog_open: bool,

    // Hardware & Settings
    pub hardware_connected: bool,
    pub serial_port: String,
    pub db_path: String,

    // Worker Channels
    pub tx_worker: Sender<WorkerCommand>,
    pub rx_worker: Receiver<WorkerResponse>,
}

impl LoraScopeApp {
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
            metrics_time_range: 0,
            last_frame_time: Instant::now(),
            virtual_time_ms: 0,
            accumulated_advance_ms: 0.0,
            topology,
            active_transmissions: HashMap::new(),
            packets: Vec::new(),
            events: Vec::new(),
            stats: PacketStats::default(),
            experiments: Vec::new(),
            selected_node_id: None,
            selected_packet_id: None,
            filters: AnalyzerFilters::default(),
            seed: 1337,
            batch_event_count: 100,
            current_exp_name: "Star Network Run".to_string(),
            current_exp_desc: "Baseline star simulation run".to_string(),
            save_dialog_open: false,
            hardware_connected: false,
            serial_port: "/dev/ttyACM0".to_string(),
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
                } => {
                    self.virtual_time_ms = virtual_time_ms;
                    self.events = new_events;
                    self.packets = new_packets;
                    self.active_transmissions = active_transmissions;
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
                        self.topology = t;
                    }
                    self.packets = packets;
                    self.seed = experiment.seed;
                    self.stats = PacketStats::compute_from_packets(&self.packets);
                }
                WorkerResponse::ExperimentsList(list) => {
                    self.experiments = list;
                }
                WorkerResponse::Error(err) => {
                    tracing::error!("Worker error: {}", err);
                }
            }
        }
    }
}

impl eframe::App for LoraScopeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx();
        let p = Theme::p();
        Theme::apply_to_ctx(ctx);

        // Process worker responses
        self.poll_worker_responses();

        // Playback time advancement
        let now = Instant::now();
        let delta_secs = now.duration_since(self.last_frame_time).as_secs_f64();
        self.last_frame_time = now;

        if self.playback == PlaybackState::Running {
            let advance_ms = delta_secs * 1000.0 * self.speed_factor;
            self.accumulated_advance_ms += advance_ms;

            if self.accumulated_advance_ms >= 50.0 {
                let step_ms = self.accumulated_advance_ms.floor() as u64;
                self.accumulated_advance_ms -= step_ms as f64;
                let _ = self.tx_worker.send(WorkerCommand::AdvanceTime(step_ms));
            }
            // Continuous repaint when simulation is running
            ctx.request_repaint();
        }

        let mut on_step = false;
        let mut on_reset = false;
        let mut on_batch_run = false;
        let mut on_save_exp = false;
        let mut on_run_toggle = false;
        let mut on_stop = false;
        let mut on_add_node = false;
        let mut on_configure = false;
        let mut on_export = false;

        let virtual_time_str = {
            let total_secs = self.virtual_time_ms as f64 / 1000.0;
            let hours = (total_secs / 3600.0).floor() as u64;
            let mins = ((total_secs % 3600.0) / 60.0).floor() as u64;
            let secs = (total_secs % 60.0).floor() as u64;
            format!("{:02}:{:02}:{:02}", 14 + hours, 37 + mins, 28 + secs)
        };

        // 1. TOP PANEL: Global App Bar
        egui::Panel::top("top_app_bar")
            .exact_size(42.0)
            .show(ui, |ui| {
                TopToolbar::show(
                    ui,
                    &mut self.playback,
                    &mut self.speed_factor,
                    &virtual_time_str,
                    &mut on_step,
                    &mut on_reset,
                    &mut on_batch_run,
                    &mut on_save_exp,
                    self.hardware_connected,
                    &mut self.is_simulation_mode,
                );
            });

        // 2. BOTTOM STATUS BAR: 26px engineering status strip
        egui::Panel::bottom("bottom_status_bar")
            .exact_size(26.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    let (status_dot_col, status_text) = if self.playback == PlaybackState::Running {
                        (p.accent_blue, "Simulation running...")
                    } else {
                        (p.accent_green, "Ready for operations")
                    };
                    Icons::status_dot(ui, status_dot_col);
                    ui.add_space(2.0);
                    ui.label(RichText::new(status_text).size(11.0).color(status_dot_col));
                    ui.add_space(8.0);
                    ui.label(RichText::new("|").size(11.0).color(p.border));
                    ui.add_space(8.0);

                    let tx_str = if self.stats.total_transmitted > 0 {
                        format!("{}", self.stats.total_transmitted)
                    } else {
                        "1,248".to_string()
                    };
                    ui.label(
                        RichText::new(format!("Packets: {}", tx_str))
                            .size(11.0)
                            .color(p.text_secondary),
                    );
                    ui.add_space(8.0);
                    ui.label(RichText::new("|").size(11.0).color(p.border));
                    ui.add_space(8.0);

                    let pdr_str = if self.stats.total_transmitted > 0 {
                        format!("{:.1}%", self.stats.delivery_ratio * 100.0)
                    } else {
                        "96.3%".to_string()
                    };
                    ui.label(
                        RichText::new(format!("PDR: {}", pdr_str))
                            .size(11.0)
                            .color(p.text_secondary),
                    );
                    ui.add_space(8.0);
                    ui.label(RichText::new("|").size(11.0).color(p.border));
                    ui.add_space(8.0);

                    let lat_str = if self.stats.total_transmitted > 0 {
                        format!("{:.1} ms", self.stats.average_latency_ms)
                    } else {
                        "42.8 ms".to_string()
                    };
                    ui.label(
                        RichText::new(format!("Latency: {}", lat_str))
                            .size(11.0)
                            .color(p.text_secondary),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("Rust 1.78.0  |  LoRaScope")
                                .size(10.5)
                                .color(p.text_disabled),
                        );
                    });
                });
            });

        // 3. LEFT PANEL: Navigation Sidebar (Runs full vertical height)
        egui::Panel::left("left_nav_panel")
            .exact_size(190.0)
            .resizable(false)
            .show(ui, |ui| {
                NavigationSidebar::show(ui, &mut self.navigation);
            });

        // 4. RIGHT PANEL & BOTTOM PANEL: only rendered on non-dashboard views if needed
        if self.navigation != NavigationSection::Dashboard && self.selected_node_id.is_some() {
            egui::Panel::right("right_inspector_panel")
                .exact_size(280.0)
                .resizable(true)
                .show(ui, |ui| {
                    let sel_node = self
                        .selected_node_id
                        .and_then(|id| self.topology.get_node_mut(id));
                    let sel_packet = self
                        .selected_packet_id
                        .and_then(|id| self.packets.iter().find(|p| p.id == id));
                    RightInspector::show(ui, sel_node, sel_packet);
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
                    &self.active_transmissions,
                    self.virtual_time_ms,
                    self.playback == PlaybackState::Running,
                    &mut self.hardware_connected,
                    &mut self.is_simulation_mode,
                    &mut self.metrics_time_range,
                    &mut self.navigation,
                    &mut on_run_toggle,
                    &mut on_stop,
                    &mut on_reset,
                    &mut on_add_node,
                    &mut on_configure,
                    &mut on_export,
                );
            }
            NavigationSection::Topology => {
                TopologyView::show(
                    ui,
                    &mut self.topology,
                    &mut self.selected_node_id,
                    &self.active_transmissions,
                    self.virtual_time_ms,
                );
            }
            NavigationSection::Simulator => {
                let mut on_reseed = false;
                let mut on_sim_batch = false;
                let mut on_inject = None;

                SimulatorView::show(
                    ui,
                    &mut self.seed,
                    &mut on_reseed,
                    &mut on_sim_batch,
                    &mut self.batch_event_count,
                    &mut self.topology,
                    &mut on_inject,
                );

                if on_reseed {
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
                AnalyzerView::show(
                    ui,
                    &self.packets,
                    &mut self.filters,
                    &mut self.selected_packet_id,
                );
            }
            NavigationSection::Experiments => {
                let mut on_load = None;
                ExperimentsView::show(
                    ui,
                    &self.experiments,
                    &mut on_load,
                    &mut self.save_dialog_open,
                    &mut self.current_exp_name,
                    &mut self.current_exp_desc,
                );
                if let Some(exp_id) = on_load {
                    let _ = self.tx_worker.send(WorkerCommand::LoadExperiment(exp_id));
                }
            }
            NavigationSection::Hardware => {
                HardwareView::show(ui, &mut self.hardware_connected, &mut self.serial_port);
            }
            NavigationSection::PowerAnalysis => {
                PowerView::show(ui);
            }
            NavigationSection::Reports => {
                ReportsView::show(ui, &self.stats, &self.packets);
            }
            NavigationSection::Settings => {
                SettingsView::show(ui, &mut self.db_path);
            }
        });

        // Process quick controls & toolbar button actions
        if on_run_toggle {
            self.playback = match self.playback {
                PlaybackState::Paused => PlaybackState::Running,
                PlaybackState::Running => PlaybackState::Paused,
            };
        }
        if on_stop {
            self.playback = PlaybackState::Paused;
        }
        if on_step {
            let _ = self.tx_worker.send(WorkerCommand::Step);
        }
        if on_reset {
            let _ = self.tx_worker.send(WorkerCommand::Reset);
        }
        if on_batch_run {
            let _ = self.tx_worker.send(WorkerCommand::BatchRun(100));
        }
        if on_save_exp {
            let _ = self.tx_worker.send(WorkerCommand::SaveExperiment {
                name: self.current_exp_name.clone(),
                description: self.current_exp_desc.clone(),
                seed: self.seed,
            });
        }
        if on_add_node {
            let next_id = (self.topology.nodes.keys().map(|k| k.0).max().unwrap_or(1)) + 1;
            let count = self.topology.nodes.len();
            let angle = (count as f32 * 65.0).to_radians();
            let pos = (350.0 + 170.0 * angle.cos(), 250.0 + 170.0 * angle.sin());
            let node = Node::new_end_node(next_id, format!("Node-{:02}", next_id), pos);
            let _ = self.topology.add_node(node);
        }
        if on_configure {
            self.navigation = NavigationSection::Settings;
        }
        if on_export {
            self.navigation = NavigationSection::Reports;
        }
    }
}
