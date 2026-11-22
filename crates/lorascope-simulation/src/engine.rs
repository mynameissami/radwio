use chrono::Utc;
use lorascope_domain::prelude::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::HashMap;

use crate::channel::ChannelModel;
use crate::scheduler::{EventScheduler, ScheduledAction};
use crate::virtual_time::VirtualTime;

pub struct SimulationEngine {
    pub topology: NetworkTopology,
    pub scheduler: EventScheduler,
    pub virtual_time: VirtualTime,
    pub seed: u64,
    rng: ChaCha8Rng,
    pub active_transmissions: HashMap<PacketId, Packet>,
    pub packet_history: Vec<Packet>,
    pub event_history: Vec<SimulationEventRecord>,
    seq_counters: HashMap<NodeId, u32>,
    event_seq: u64,
}

impl SimulationEngine {
    pub fn new(topology: NetworkTopology, seed: u64) -> Self {
        let mut engine = Self {
            topology,
            scheduler: EventScheduler::new(),
            virtual_time: VirtualTime::ZERO,
            seed,
            rng: ChaCha8Rng::seed_from_u64(seed),
            active_transmissions: HashMap::new(),
            packet_history: Vec::new(),
            event_history: Vec::new(),
            seq_counters: HashMap::new(),
            event_seq: 0,
        };
        engine.init_schedules();
        engine
    }

    /// Reset simulation state back to time 0, preserving topology and re-seeding RNG.
    pub fn reset(&mut self) {
        self.virtual_time = VirtualTime::ZERO;
        self.rng = ChaCha8Rng::seed_from_u64(self.seed);
        self.scheduler.clear();
        self.active_transmissions.clear();
        self.packet_history.clear();
        self.event_history.clear();
        self.seq_counters.clear();
        self.event_seq = 0;

        for node in self.topology.nodes.values_mut() {
            node.packets_sent = 0;
            node.packets_received = 0;
        }

        self.init_schedules();
    }

    /// Reseed the RNG and reset.
    pub fn reseed(&mut self, new_seed: u64) {
        self.seed = new_seed;
        self.reset();
    }

    /// Schedule initial periodic transmissions for all active end nodes.
    pub fn init_schedules(&mut self) {
        for node in self.topology.nodes.values() {
            if node.role == NodeRole::EndNode && node.status == NodeStatus::Active {
                let jitter: f64 = if node.tx_jitter_secs > 0.0 {
                    self.rng.gen_range(0.0..node.tx_jitter_secs)
                } else {
                    0.0
                };
                let first_tx_ms = ((node.tx_interval_secs + jitter) * 1000.0).max(100.0) as u64;
                self.scheduler.schedule(
                    first_tx_ms,
                    ScheduledAction::NodePeriodicTransmission { node_id: node.id },
                );
            }
        }
    }

    /// Record a simulation event.
    fn record_event(&mut self, event: SimulationEvent) {
        self.event_seq += 1;
        self.event_history.push(SimulationEventRecord {
            seq_id: self.event_seq,
            event,
            source_category: DataSource::Simulation,
            recorded_at: Utc::now(),
        });
    }

    /// Advance simulation by executing the next scheduled event in the priority queue.
    pub fn step(&mut self) -> Vec<SimulationEvent> {
        let mut generated_events = Vec::new();

        if let Some(item) = self.scheduler.pop() {
            // Virtual time advances to scheduled event time
            if item.execute_at_ms > self.virtual_time.as_ms() {
                self.virtual_time = VirtualTime(item.execute_at_ms);
            }

            match item.action {
                ScheduledAction::NodePeriodicTransmission { node_id } => {
                    if let Some(events) = self.handle_node_transmission(node_id) {
                        for ev in events {
                            self.record_event(ev.clone());
                            generated_events.push(ev);
                        }
                    }
                }
                ScheduledAction::CompleteTransmission { packet_id } => {
                    if let Some(events) = self.handle_transmission_complete(packet_id) {
                        for ev in events {
                            self.record_event(ev.clone());
                            generated_events.push(ev);
                        }
                    }
                }
            }
        }

        generated_events
    }

    /// Step until virtual time reaches `target_ms` or queue is empty.
    pub fn step_until(&mut self, target_ms: u64) -> Vec<SimulationEvent> {
        let mut all_events = Vec::new();
        while let Some(next_time) = self.scheduler.peek_time() {
            if next_time > target_ms {
                self.virtual_time = VirtualTime(target_ms);
                break;
            }
            let evs = self.step();
            all_events.extend(evs);
        }
        if self.scheduler.is_empty() && self.virtual_time.as_ms() < target_ms {
            self.virtual_time = VirtualTime(target_ms);
        }
        all_events
    }

    /// Run a batch of simulation events (up to `max_events`).
    pub fn run_batch(&mut self, max_events: usize) -> Vec<SimulationEvent> {
        let mut all_events = Vec::new();
        for _ in 0..max_events {
            if self.scheduler.is_empty() {
                break;
            }
            let evs = self.step();
            all_events.extend(evs);
        }
        all_events
    }

    /// Trigger a transmission from a node immediately.
    pub fn trigger_immediate_transmission(
        &mut self,
        source_id: NodeId,
        payload: impl Into<String>,
    ) -> Option<PacketId> {
        let dest_id = self.topology.coordinator_id;
        let seq = self.seq_counters.entry(source_id).or_insert(0);
        *seq += 1;
        let sequence_number = *seq;

        let node = self.topology.get_node(source_id)?;
        if node.status != NodeStatus::Active {
            return None;
        }

        let now_ms = self.virtual_time.as_ms();
        let payload_text = payload.into();
        let mut packet = Packet::new(
            source_id,
            dest_id,
            sequence_number,
            payload_text,
            &node.radio_config,
            now_ms,
        );

        let packet_id = packet.id;
        let airtime_ms = packet.header.airtime_ms;
        packet.status = PacketStatus::Transmitting;
        packet.transmission_start_ms = Some(now_ms);

        self.active_transmissions.insert(packet_id, packet.clone());

        // Update sender stats
        if let Some(n) = self.topology.get_node_mut(source_id) {
            n.packets_sent += 1;
        }

        let ev_created = SimulationEvent::PacketCreated {
            packet_id,
            node_id: source_id,
            seq: sequence_number,
            timestamp_ms: now_ms,
        };
        self.record_event(ev_created);

        let ev_started = SimulationEvent::TransmissionStarted {
            packet_id,
            source_id,
            destination_id: dest_id,
            airtime_ms,
            timestamp_ms: now_ms,
        };
        self.record_event(ev_started);

        // Schedule completion when airtime finishes
        let complete_time = now_ms + airtime_ms.ceil() as u64;
        self.scheduler.schedule(
            complete_time,
            ScheduledAction::CompleteTransmission { packet_id },
        );

        Some(packet_id)
    }

    fn handle_node_transmission(&mut self, node_id: NodeId) -> Option<Vec<SimulationEvent>> {
        let node = self.topology.get_node(node_id)?;
        if node.status != NodeStatus::Active {
            return None;
        }

        let interval = node.tx_interval_secs;
        let jitter_range = node.tx_jitter_secs;

        // Schedule next transmission for this node
        let jitter: f64 = if jitter_range > 0.0 {
            self.rng.gen_range(-jitter_range..jitter_range)
        } else {
            0.0
        };
        let next_delta_ms = ((interval + jitter).max(0.5) * 1000.0) as u64;
        let next_tx_time = self.virtual_time.as_ms() + next_delta_ms;
        self.scheduler.schedule(
            next_tx_time,
            ScheduledAction::NodePeriodicTransmission { node_id },
        );

        // Now initiate current transmission
        let dest_id = self.topology.coordinator_id;
        let seq = self.seq_counters.entry(node_id).or_insert(0);
        *seq += 1;
        let sequence_number = *seq;

        let now_ms = self.virtual_time.as_ms();
        let payload_text = format!(
            "TELEMETRY:node={},seq={},temp={:.1}C",
            node.id.0,
            sequence_number,
            22.5 + (node.id.0 as f32) * 0.4
        );
        let mut packet = Packet::new(
            node_id,
            dest_id,
            sequence_number,
            payload_text,
            &node.radio_config,
            now_ms,
        );

        let packet_id = packet.id;
        let airtime_ms = packet.header.airtime_ms;
        packet.status = PacketStatus::Transmitting;
        packet.transmission_start_ms = Some(now_ms);

        self.active_transmissions.insert(packet_id, packet);

        if let Some(n) = self.topology.get_node_mut(node_id) {
            n.packets_sent += 1;
        }

        let complete_time = now_ms + airtime_ms.ceil().max(1.0) as u64;
        self.scheduler.schedule(
            complete_time,
            ScheduledAction::CompleteTransmission { packet_id },
        );

        let ev1 = SimulationEvent::PacketCreated {
            packet_id,
            node_id,
            seq: sequence_number,
            timestamp_ms: now_ms,
        };
        let ev2 = SimulationEvent::TransmissionStarted {
            packet_id,
            source_id: node_id,
            destination_id: dest_id,
            airtime_ms,
            timestamp_ms: now_ms,
        };

        Some(vec![ev1, ev2])
    }

    fn handle_transmission_complete(
        &mut self,
        packet_id: PacketId,
    ) -> Option<Vec<SimulationEvent>> {
        let mut packet = self.active_transmissions.remove(&packet_id)?;
        let now_ms = self.virtual_time.as_ms();
        packet.completed_at_ms = Some(now_ms);

        let source_id = packet.header.source_id;
        let dest_id = packet.header.destination_id;

        let source_node = self.topology.get_node(source_id)?;
        let dest_node = self.topology.get_node(dest_id)?;

        // Calculate link signal quality
        let (rssi, snr) = ChannelModel::calculate_signal_quality(
            &mut self.rng,
            source_node.position,
            dest_node.position,
            source_node.tx_power_dbm,
        );
        packet.rssi_dbm = Some(rssi);
        packet.snr_db = Some(snr);

        let mut events = Vec::new();
        let ev_completed = SimulationEvent::TransmissionCompleted {
            packet_id,
            source_id,
            destination_id: dest_id,
            timestamp_ms: now_ms,
        };
        events.push(ev_completed);

        // Check if destination is online
        if dest_node.status != NodeStatus::Active {
            packet.status = PacketStatus::Lost;
            events.push(SimulationEvent::PacketLost {
                packet_id,
                source_id,
                destination_id: dest_id,
                reason: "Destination offline".to_string(),
                timestamp_ms: now_ms,
            });
        } else if ChannelModel::should_drop_packet(&mut self.rng, source_node.packet_loss_rate) {
            packet.status = PacketStatus::Lost;
            events.push(SimulationEvent::PacketLost {
                packet_id,
                source_id,
                destination_id: dest_id,
                reason: format!(
                    "Channel fading (configured loss rate {:.0}%)",
                    source_node.packet_loss_rate * 100.0
                ),
                timestamp_ms: now_ms,
            });
        } else {
            packet.status = PacketStatus::Delivered;
            if let Some(gw) = self.topology.get_node_mut(dest_id) {
                gw.packets_received += 1;
            }
            events.push(SimulationEvent::PacketReceived {
                packet_id,
                source_id,
                destination_id: dest_id,
                rssi_dbm: rssi,
                snr_db: snr,
                timestamp_ms: now_ms,
            });
        }

        self.packet_history.push(packet);
        Some(events)
    }
}
