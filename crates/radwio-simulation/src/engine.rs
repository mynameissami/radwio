use chrono::Utc;
use radwio_domain::prelude::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::{BTreeMap, HashMap, HashSet};

use crate::channel::{ChannelModel, SimulationConfig};
use crate::scheduler::{EventScheduler, ScheduledAction};
use crate::virtual_time::VirtualTime;

pub struct SimulationEngine {
    pub topology: NetworkTopology,
    pub config: SimulationConfig,
    pub scheduler: EventScheduler,
    pub virtual_time: VirtualTime,
    pub seed: u64,
    rng: ChaCha8Rng,
    pub active_transmissions: HashMap<PacketId, Packet>,
    pub packet_history: Vec<Packet>,
    pub event_history: Vec<SimulationEventRecord>,
    seq_counters: HashMap<NodeId, u32>,
    event_seq: u64,
    /// Tracks strongest interferer RSSI seen during overlapping co-SF transmissions
    collision_interferers: BTreeMap<PacketId, Vec<(PacketId, f32)>>,
    /// Tracks delivered (origin_node, seq) pairs for duplicate packet detection
    seen_sequences: HashSet<(NodeId, u32)>,
    /// Tracks original originator & payload for pending ACK timeouts
    pending_acks: HashMap<PacketId, (NodeId, u32, String, u8)>,
    /// Tracks logical originators for multi-hop forwarded packets
    packet_originators: HashMap<PacketId, NodeId>,
    /// Tracks earliest next allowed TX timestamp (ms) per node when duty-cycle enforcement is enabled
    node_next_allowed_tx_ms: HashMap<NodeId, u64>,
}

impl SimulationEngine {
    pub fn new(topology: NetworkTopology, seed: u64) -> Self {
        let is_mesh = topology.is_mesh;
        let mut engine = Self {
            topology,
            config: SimulationConfig {
                mesh_routing_enabled: is_mesh,
                ..Default::default()
            },
            scheduler: EventScheduler::new(),
            virtual_time: VirtualTime::ZERO,
            seed,
            rng: ChaCha8Rng::seed_from_u64(seed),
            active_transmissions: HashMap::new(),
            packet_history: Vec::new(),
            event_history: Vec::new(),
            seq_counters: HashMap::new(),
            event_seq: 0,
            collision_interferers: BTreeMap::new(),
            seen_sequences: HashSet::new(),
            pending_acks: HashMap::new(),
            packet_originators: HashMap::new(),
            node_next_allowed_tx_ms: HashMap::new(),
        };
        engine.init_schedules();
        engine
    }

    /// Reset simulation state back to time 0, preserving topology, config, and re-seeding RNG.
    pub fn reset(&mut self) {
        self.virtual_time = VirtualTime::ZERO;
        self.rng = ChaCha8Rng::seed_from_u64(self.seed);
        self.scheduler.clear();
        self.active_transmissions.clear();
        self.packet_history.clear();
        self.event_history.clear();
        self.seq_counters.clear();
        self.event_seq = 0;
        self.collision_interferers.clear();
        self.seen_sequences.clear();
        self.pending_acks.clear();
        self.packet_originators.clear();
        self.node_next_allowed_tx_ms.clear();

        for node in self.topology.nodes.values_mut() {
            node.packets_sent = 0;
            node.packets_received = 0;
            node.total_airtime_ms = 0.0;
        }

        self.init_schedules();
    }

    pub fn reseed(&mut self, new_seed: u64) {
        self.seed = new_seed;
        self.reset();
    }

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

    fn record_event(&mut self, event: SimulationEvent) {
        self.event_seq += 1;
        self.event_history.push(SimulationEventRecord {
            seq_id: self.event_seq,
            event,
            source_category: DataSource::Simulation,
            recorded_at: Utc::now(),
        });
    }

    pub fn step(&mut self) -> Vec<SimulationEvent> {
        let mut generated_events = Vec::new();

        if let Some(item) = self.scheduler.pop() {
            if item.execute_at_ms > self.virtual_time.as_ms() {
                self.virtual_time = VirtualTime(item.execute_at_ms);
            }

            let events = match item.action {
                ScheduledAction::NodePeriodicTransmission { node_id } => {
                    self.handle_node_transmission(node_id).unwrap_or_default()
                }
                ScheduledAction::CompleteTransmission { packet_id } => self
                    .handle_transmission_complete(packet_id)
                    .unwrap_or_default(),
                ScheduledAction::AckTimeout { packet_id, attempt } => {
                    self.handle_ack_timeout(packet_id, attempt)
                }
                ScheduledAction::Retransmit {
                    source_id,
                    seq,
                    payload,
                    attempt,
                } => self
                    .launch_transmission(source_id, source_id, seq, payload, attempt, 1)
                    .unwrap_or_default(),
                ScheduledAction::ForwardHop {
                    packet_id,
                    relay_id,
                    next_hop,
                } => self.handle_forward_hop(packet_id, relay_id, next_hop),
            };

            for ev in events {
                self.record_event(ev.clone());
                generated_events.push(ev);
            }
        }

        generated_events
    }

    pub fn step_until(&mut self, target_ms: u64) -> Vec<SimulationEvent> {
        let mut all_events = Vec::new();
        while let Some(next_time) = self.scheduler.peek_time() {
            if next_time > target_ms {
                self.virtual_time = VirtualTime(target_ms);
                break;
            }
            all_events.extend(self.step());
        }
        if self.scheduler.is_empty() && self.virtual_time.as_ms() < target_ms {
            self.virtual_time = VirtualTime(target_ms);
        }
        all_events
    }

    pub fn run_batch(&mut self, max_events: usize) -> Vec<SimulationEvent> {
        let mut all_events = Vec::new();
        for _ in 0..max_events {
            if self.scheduler.is_empty() {
                break;
            }
            all_events.extend(self.step());
        }
        all_events
    }

    pub fn trigger_immediate_transmission(
        &mut self,
        source_id: NodeId,
        payload: impl Into<String>,
    ) -> Option<PacketId> {
        let seq = self.seq_counters.entry(source_id).or_insert(0);
        *seq += 1;
        let sequence_number = *seq;

        let events =
            self.launch_transmission(source_id, source_id, sequence_number, payload.into(), 0, 1)?;
        let packet_id = events.iter().find_map(|ev| {
            if let SimulationEvent::PacketCreated { packet_id, .. } = ev {
                Some(*packet_id)
            } else {
                None
            }
        });
        for ev in events {
            self.record_event(ev);
        }
        packet_id
    }

    fn handle_node_transmission(&mut self, node_id: NodeId) -> Option<Vec<SimulationEvent>> {
        let node = self.topology.get_node(node_id)?;
        if node.status != NodeStatus::Active {
            return None;
        }

        let interval = node.tx_interval_secs;
        let jitter_range = node.tx_jitter_secs;
        let repeated_tx = node.repeated_tx_enabled;
        let target_payload_bytes = node.payload_size_bytes.clamp(8, 222);

        let jitter: f64 = if jitter_range > 0.0 {
            self.rng.gen_range(-jitter_range..jitter_range)
        } else {
            0.0
        };
        let next_delta_ms = ((interval + jitter).max(0.5) * 1000.0) as u64;
        let next_tx_time = self.virtual_time.as_ms() + next_delta_ms;
        if repeated_tx
            && self
                .config
                .sim_duration_limit_ms
                .is_none_or(|limit| next_tx_time <= limit)
        {
            self.scheduler.schedule(
                next_tx_time,
                ScheduledAction::NodePeriodicTransmission { node_id },
            );
        }

        let seq = self.seq_counters.entry(node_id).or_insert(0);
        *seq += 1;
        let sequence_number = *seq;
        let mut payload_text = format!(
            "TELEMETRY:node={},seq={},temp={:.1}C",
            node_id.0,
            sequence_number,
            22.5 + (node_id.0 as f32) * 0.4
        );
        if payload_text.len() < target_payload_bytes && target_payload_bytes > 32 {
            let extra = target_payload_bytes - payload_text.len();
            payload_text.push('|');
            payload_text.extend(std::iter::repeat_n('0', extra.saturating_sub(1)));
        }

        self.launch_transmission(node_id, node_id, sequence_number, payload_text, 0, 1)
    }

    fn launch_transmission(
        &mut self,
        origin_id: NodeId,
        hop_src_id: NodeId,
        sequence_number: u32,
        payload_text: String,
        retry_attempt: u8,
        hop_count: u8,
    ) -> Option<Vec<SimulationEvent>> {
        let hop_src_node = self.topology.get_node(hop_src_id)?;
        if hop_src_node.status != NodeStatus::Active {
            return None;
        }
        let radio_cfg = hop_src_node.radio_config.clone();
        let src_pos = hop_src_node.position;
        let src_pwr = hop_src_node.tx_power_dbm;

        let now_ms = self.virtual_time.as_ms();

        if self.config.enforce_duty_cycle {
            if let Some(limit) = self.config.regional_band.duty_cycle_limit() {
                if let Some(&earliest_ms) = self.node_next_allowed_tx_ms.get(&hop_src_id) {
                    if now_ms < earliest_ms {
                        let mut pkt = Packet::new(
                            origin_id,
                            self.topology.coordinator_id,
                            sequence_number,
                            payload_text,
                            &radio_cfg,
                            now_ms,
                            DataSource::Simulation,
                        );
                        pkt.status = PacketStatus::Lost;
                        pkt.retry_attempt = retry_attempt;
                        pkt.hop_count = hop_count;
                        let reason = format!(
                            "Duty cycle limit exceeded ({}, next TX at {} ms)",
                            self.config.regional_band.label(),
                            earliest_ms
                        );
                        pkt.loss_reason = Some(reason.clone());
                        let pid = pkt.id;
                        self.packet_history.push(pkt);
                        return Some(vec![
                            SimulationEvent::PacketCreated {
                                packet_id: pid,
                                node_id: origin_id,
                                seq: sequence_number,
                                timestamp_ms: now_ms,
                            },
                            SimulationEvent::PacketLost {
                                packet_id: pid,
                                source_id: hop_src_id,
                                destination_id: self.topology.coordinator_id,
                                reason,
                                timestamp_ms: now_ms,
                            },
                        ]);
                    }
                }
                let est_toa_ms = radio_cfg.calculate_time_on_air_ms(payload_text.len());
                let off_time_ms = (est_toa_ms * (1.0 / limit - 1.0)).ceil() as u64;
                let tx_end_ms = now_ms + est_toa_ms.ceil().max(1.0) as u64;
                self.node_next_allowed_tx_ms
                    .insert(hop_src_id, tx_end_ms + off_time_ms);
            }
        }

        let dest_id = match self.topology.next_hop_toward_gateway(hop_src_id) {
            Some(next) => next,
            None => {
                // Mesh partition or unreachable coordinator: record lost packet cleanly
                let mut pkt = Packet::new(
                    origin_id,
                    self.topology.coordinator_id,
                    sequence_number,
                    payload_text,
                    &radio_cfg,
                    now_ms,
                    DataSource::Simulation,
                );
                pkt.status = PacketStatus::Lost;
                pkt.retry_attempt = retry_attempt;
                pkt.hop_count = hop_count;
                let reason = "No active route to gateway".to_string();
                pkt.loss_reason = Some(reason.clone());
                let pid = pkt.id;
                self.packet_history.push(pkt);
                return Some(vec![
                    SimulationEvent::PacketCreated {
                        packet_id: pid,
                        node_id: origin_id,
                        seq: sequence_number,
                        timestamp_ms: now_ms,
                    },
                    SimulationEvent::PacketLost {
                        packet_id: pid,
                        source_id: hop_src_id,
                        destination_id: self.topology.coordinator_id,
                        reason,
                        timestamp_ms: now_ms,
                    },
                ]);
            }
        };

        let mut packet = Packet::new(
            hop_src_id,
            dest_id,
            sequence_number,
            payload_text.clone(),
            &radio_cfg,
            now_ms,
            DataSource::Simulation,
        );
        packet.retry_attempt = retry_attempt;
        packet.hop_count = hop_count;

        let packet_id = packet.id;
        let airtime_ms = packet.header.airtime_ms;
        let complete_time = now_ms + airtime_ms.ceil().max(1.0) as u64;

        let dst_pos = self
            .topology
            .get_node(dest_id)
            .map(|n| n.position)
            .unwrap_or(src_pos);
        let (rssi, snr) = ChannelModel::calculate_signal_quality(
            &mut self.rng,
            src_pos,
            dst_pos,
            src_pwr,
            self.config.path_loss_exponent,
            self.config.fading_std_db,
        );
        packet.rssi_dbm = Some(rssi);
        packet.snr_db = Some(snr);
        packet.status = PacketStatus::Transmitting;
        packet.transmission_start_ms = Some(now_ms);

        let mut events = vec![
            SimulationEvent::PacketCreated {
                packet_id,
                node_id: origin_id,
                seq: sequence_number,
                timestamp_ms: now_ms,
            },
            SimulationEvent::TransmissionStarted {
                packet_id,
                source_id: hop_src_id,
                destination_id: dest_id,
                airtime_ms,
                timestamp_ms: now_ms,
            },
        ];

        // Check channel collisions with already in-flight transmissions (deterministic order via BTree)
        if self.config.collision_modeling {
            let mut active_ids: Vec<PacketId> = self.active_transmissions.keys().copied().collect();
            active_ids.sort();
            for other_id in active_ids {
                if let Some(other_pkt) = self.active_transmissions.get(&other_id) {
                    let other_start = other_pkt.transmission_start_ms.unwrap_or(0);
                    let other_end =
                        other_start + other_pkt.header.airtime_ms.ceil().max(1.0) as u64;
                    if ChannelModel::check_collision(
                        &packet,
                        now_ms,
                        complete_time,
                        other_pkt,
                        other_start,
                        other_end,
                    ) {
                        let other_rssi = other_pkt.rssi_dbm.unwrap_or(-120.0);
                        self.collision_interferers
                            .entry(packet_id)
                            .or_default()
                            .push((other_id, other_rssi));
                        self.collision_interferers
                            .entry(other_id)
                            .or_default()
                            .push((packet_id, rssi));
                        events.push(SimulationEvent::CollisionDetected {
                            packet_id,
                            colliding_with: other_id,
                            timestamp_ms: now_ms,
                        });
                    }
                }
            }
        }

        self.active_transmissions.insert(packet_id, packet);
        self.packet_originators.insert(packet_id, origin_id);

        if let Some(n) = self.topology.get_node_mut(hop_src_id) {
            n.packets_sent += 1;
            n.total_airtime_ms += airtime_ms;
        }

        self.scheduler.schedule(
            complete_time,
            ScheduledAction::CompleteTransmission { packet_id },
        );

        if self.config.acks_enabled && retry_attempt <= self.config.max_retries {
            self.pending_acks.insert(
                packet_id,
                (origin_id, sequence_number, payload_text, retry_attempt),
            );
            self.scheduler.schedule(
                complete_time + self.config.ack_timeout_ms,
                ScheduledAction::AckTimeout {
                    packet_id,
                    attempt: retry_attempt,
                },
            );
            events.push(SimulationEvent::AckScheduled {
                packet_id,
                destination_id: dest_id,
                timestamp_ms: now_ms,
            });
        }

        Some(events)
    }

    fn handle_transmission_complete(
        &mut self,
        packet_id: PacketId,
    ) -> Option<Vec<SimulationEvent>> {
        let mut packet = self.active_transmissions.remove(&packet_id)?;
        let origin_id = self
            .packet_originators
            .remove(&packet_id)
            .unwrap_or(packet.header.source_id);
        let interferers = self
            .collision_interferers
            .remove(&packet_id)
            .unwrap_or_default();

        let now_ms = self.virtual_time.as_ms();
        packet.completed_at_ms = Some(now_ms);

        let source_id = packet.header.source_id;
        let dest_id = packet.header.destination_id;
        let rssi = packet.rssi_dbm.unwrap_or(-100.0);
        let snr = packet.snr_db.unwrap_or(0.0);

        let source_node = self.topology.get_node(source_id)?.clone();
        let dest_node = self.topology.get_node(dest_id)?.clone();

        let mut events = vec![SimulationEvent::TransmissionCompleted {
            packet_id,
            source_id,
            destination_id: dest_id,
            timestamp_ms: now_ms,
        }];

        // Evaluate collision / capture effect
        let mut collided = false;
        if self.config.collision_modeling && !interferers.is_empty() {
            if !self.config.capture_effect {
                collided = true;
            } else {
                let strongest_interferer = interferers
                    .iter()
                    .map(|&(_, ir)| ir)
                    .fold(f32::NEG_INFINITY, f32::max);
                if rssi < strongest_interferer + self.config.capture_threshold_db {
                    collided = true;
                }
            }
        }

        let sensitivity = ChannelModel::sensitivity_threshold_dbm(&dest_node.radio_config);

        if dest_node.status != NodeStatus::Active {
            packet.status = PacketStatus::Lost;
            let reason = "Destination offline".to_string();
            packet.loss_reason = Some(reason.clone());
            events.push(SimulationEvent::PacketLost {
                packet_id,
                source_id,
                destination_id: dest_id,
                reason,
                timestamp_ms: now_ms,
            });
        } else if collided {
            packet.status = PacketStatus::Collided;
            let reason = "Co-SF channel collision".to_string();
            packet.loss_reason = Some(reason.clone());
            events.push(SimulationEvent::PacketLost {
                packet_id,
                source_id,
                destination_id: dest_id,
                reason,
                timestamp_ms: now_ms,
            });
        } else if rssi < sensitivity {
            packet.status = PacketStatus::Lost;
            let reason = format!("Below sensitivity ({:.1} < {:.1} dBm)", rssi, sensitivity);
            packet.loss_reason = Some(reason.clone());
            events.push(SimulationEvent::PacketLost {
                packet_id,
                source_id,
                destination_id: dest_id,
                reason,
                timestamp_ms: now_ms,
            });
        } else if ChannelModel::should_drop_packet(&mut self.rng, source_node.packet_loss_rate) {
            packet.status = PacketStatus::Lost;
            let reason = format!(
                "Channel fading ({:.0}% loss rate)",
                source_node.packet_loss_rate * 100.0
            );
            packet.loss_reason = Some(reason.clone());
            events.push(SimulationEvent::PacketLost {
                packet_id,
                source_id,
                destination_id: dest_id,
                reason,
                timestamp_ms: now_ms,
            });
        } else {
            // Reached hop destination cleanly
            if dest_id != self.topology.coordinator_id && self.config.mesh_routing_enabled {
                // Multi-hop relay forwarding
                if packet.hop_count >= self.config.max_hops {
                    packet.status = PacketStatus::Lost;
                    let reason = format!("Hop limit ({}) exceeded", self.config.max_hops);
                    packet.loss_reason = Some(reason.clone());
                    events.push(SimulationEvent::PacketLost {
                        packet_id,
                        source_id,
                        destination_id: dest_id,
                        reason,
                        timestamp_ms: now_ms,
                    });
                } else if let Some(next_hop) = self.topology.next_hop_toward_gateway(dest_id) {
                    if let Some(relay) = self.topology.get_node_mut(dest_id) {
                        relay.packets_received += 1;
                    }
                    self.scheduler.schedule(
                        now_ms + 25,
                        ScheduledAction::ForwardHop {
                            packet_id,
                            relay_id: dest_id,
                            next_hop,
                        },
                    );
                    events.push(SimulationEvent::PacketForwarded {
                        packet_id,
                        via_relay: dest_id,
                        next_hop,
                        hop_count: packet.hop_count + 1,
                        timestamp_ms: now_ms,
                    });
                    // Keep relay intermediate record in packet history
                    packet.status = PacketStatus::Delivered;
                    self.packet_originators.insert(packet_id, origin_id);
                } else {
                    packet.status = PacketStatus::Lost;
                    let reason = "Relay has no route to gateway".to_string();
                    packet.loss_reason = Some(reason.clone());
                    events.push(SimulationEvent::PacketLost {
                        packet_id,
                        source_id,
                        destination_id: dest_id,
                        reason,
                        timestamp_ms: now_ms,
                    });
                }
            } else {
                // Final coordinator reception
                packet.status = PacketStatus::Delivered;
                if let Some(gw) = self.topology.get_node_mut(dest_id) {
                    gw.packets_received += 1;
                }
                if !self
                    .seen_sequences
                    .insert((origin_id, packet.header.sequence_number))
                {
                    packet.is_duplicate = true;
                    events.push(SimulationEvent::DuplicateDetected {
                        source_id: origin_id,
                        seq: packet.header.sequence_number,
                        timestamp_ms: now_ms,
                    });
                }
                if self.pending_acks.remove(&packet_id).is_some() {
                    packet.ack_received = true;
                    events.push(SimulationEvent::AckReceived {
                        packet_id,
                        source_id: dest_id,
                        timestamp_ms: now_ms,
                    });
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
        }

        self.packet_history.push(packet);
        Some(events)
    }

    fn handle_ack_timeout(&mut self, packet_id: PacketId, attempt: u8) -> Vec<SimulationEvent> {
        let Some((origin_id, seq, payload, _)) = self.pending_acks.remove(&packet_id) else {
            // ACK already received on delivery
            return Vec::new();
        };

        let now_ms = self.virtual_time.as_ms();
        let mut events = vec![SimulationEvent::TimeoutTriggered {
            packet_id,
            attempt,
            timestamp_ms: now_ms,
        }];

        if attempt < self.config.max_retries {
            let next_attempt = attempt + 1;
            let backoff_ms = self.rng.gen_range(200..800);
            let exec_at = now_ms + backoff_ms;
            self.scheduler.schedule(
                exec_at,
                ScheduledAction::Retransmit {
                    source_id: origin_id,
                    seq,
                    payload,
                    attempt: next_attempt,
                },
            );
            events.push(SimulationEvent::RetransmissionScheduled {
                packet_id,
                attempt: next_attempt,
                execute_at_ms: exec_at,
                timestamp_ms: now_ms,
            });
        }

        events
    }

    fn handle_forward_hop(
        &mut self,
        prev_packet_id: PacketId,
        relay_id: NodeId,
        _next_hop: NodeId,
    ) -> Vec<SimulationEvent> {
        let origin_id = self
            .packet_originators
            .remove(&prev_packet_id)
            .unwrap_or(relay_id);
        let prev = self
            .packet_history
            .iter()
            .rev()
            .find(|p| p.id == prev_packet_id)
            .cloned();
        let Some(p) = prev else {
            return Vec::new();
        };
        self.launch_transmission(
            origin_id,
            relay_id,
            p.header.sequence_number,
            p.payload_preview,
            p.retry_attempt,
            p.hop_count + 1,
        )
        .unwrap_or_default()
    }
}
