//! Analytics and statistics calculations for radwio.

use radwio_domain::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PacketStats {
    pub total_transmitted: u64,
    pub total_received: u64,
    pub total_lost: u64,
    pub total_collided: u64,
    pub delivery_ratio: f64,
    pub loss_ratio: f64,
    pub average_latency_ms: f64,
    pub min_latency_ms: f64,
    pub max_latency_ms: f64,
    pub total_airtime_ms: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LossBreakdown {
    pub collision: u64,
    pub sensitivity_or_snr: u64,
    pub routing_or_hop_limit: u64,
    pub ack_timeout: u64,
    pub duty_cycle_exceeded: u64,
    pub channel_loss: u64,
}

impl LossBreakdown {
    pub fn total(&self) -> u64 {
        self.collision
            + self.sensitivity_or_snr
            + self.routing_or_hop_limit
            + self.ack_timeout
            + self.duty_cycle_exceeded
            + self.channel_loss
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeAnalytics {
    pub node_id: NodeId,
    pub name: String,
    pub role: NodeRole,
    pub packets_sent: u64,
    pub packets_received: u64,
    pub packets_delivered_from_node: u64,
    pub packets_forwarded: u64,
    pub collisions: u64,
    pub retries: u64,
    pub duplicates: u64,
    pub airtime_ms: f64,
    pub duty_cycle_pct: f64,
    pub delivery_ratio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkAnalytics {
    pub source: DataSource,
    pub virtual_time_ms: u64,
    pub packet_stats: PacketStats,
    pub loss_breakdown: LossBreakdown,
    pub total_retries: u64,
    pub total_duplicates: u64,
    pub total_forwards: u64,
    pub ack_received_count: u64,
    pub per_node: Vec<NodeAnalytics>,
}

impl PacketStats {
    pub fn compute_from_packets(packets: &[Packet]) -> Self {
        if packets.is_empty() {
            return Self::default();
        }

        let mut tx_count = 0u64;
        let mut rx_count = 0u64;
        let mut lost_count = 0u64;
        let mut collided_count = 0u64;
        let mut total_latency = 0.0;
        let mut min_lat = f64::MAX;
        let mut max_lat = 0.0f64;
        let mut airtime_sum = 0.0;

        for p in packets {
            tx_count += 1;
            airtime_sum += p.header.airtime_ms;
            match p.status {
                PacketStatus::Delivered => {
                    rx_count += 1;
                    if let (Some(start), Some(end)) = (p.transmission_start_ms, p.completed_at_ms) {
                        let lat = (end.saturating_sub(start)) as f64;
                        total_latency += lat;
                        if lat < min_lat {
                            min_lat = lat;
                        }
                        if lat > max_lat {
                            max_lat = lat;
                        }
                    }
                }
                PacketStatus::Lost => lost_count += 1,
                PacketStatus::Collided => collided_count += 1,
                _ => {}
            }
        }

        let delivery_ratio = if tx_count > 0 {
            rx_count as f64 / tx_count as f64
        } else {
            0.0
        };
        let loss_ratio = if tx_count > 0 {
            (lost_count + collided_count) as f64 / tx_count as f64
        } else {
            0.0
        };
        let avg_latency = if rx_count > 0 {
            total_latency / rx_count as f64
        } else {
            0.0
        };

        Self {
            total_transmitted: tx_count,
            total_received: rx_count,
            total_lost: lost_count,
            total_collided: collided_count,
            delivery_ratio,
            loss_ratio,
            average_latency_ms: avg_latency,
            min_latency_ms: if min_lat == f64::MAX { 0.0 } else { min_lat },
            max_latency_ms: max_lat,
            total_airtime_ms: airtime_sum,
        }
    }
}

impl NetworkAnalytics {
    pub fn compute(
        topology: &NetworkTopology,
        packets: &[Packet],
        events: &[SimulationEventRecord],
        virtual_time_ms: u64,
        source: DataSource,
    ) -> Self {
        let packet_stats = PacketStats::compute_from_packets(packets);
        let mut loss_breakdown = LossBreakdown::default();
        let mut total_retries = 0u64;
        let mut total_duplicates = 0u64;
        let mut total_forwards = 0u64;
        let mut ack_received_count = 0u64;

        let mut node_map: BTreeMap<u32, NodeAnalytics> = BTreeMap::new();
        for node in topology.nodes.values() {
            node_map.insert(
                node.id.0,
                NodeAnalytics {
                    node_id: node.id,
                    name: node.name.clone(),
                    role: node.role,
                    packets_sent: 0,
                    packets_received: node.packets_received,
                    packets_delivered_from_node: 0,
                    packets_forwarded: 0,
                    collisions: 0,
                    retries: 0,
                    duplicates: 0,
                    airtime_ms: 0.0,
                    duty_cycle_pct: 0.0,
                    delivery_ratio: 0.0,
                },
            );
        }

        for pkt in packets {
            let src_entry =
                node_map
                    .entry(pkt.header.source_id.0)
                    .or_insert_with(|| NodeAnalytics {
                        node_id: pkt.header.source_id,
                        name: format!("{}", pkt.header.source_id),
                        role: NodeRole::EndNode,
                        packets_sent: 0,
                        packets_received: 0,
                        packets_delivered_from_node: 0,
                        packets_forwarded: 0,
                        collisions: 0,
                        retries: 0,
                        duplicates: 0,
                        airtime_ms: 0.0,
                        duty_cycle_pct: 0.0,
                        delivery_ratio: 0.0,
                    });
            src_entry.packets_sent += 1;
            src_entry.airtime_ms += pkt.header.airtime_ms;
            if pkt.retry_attempt > 0 {
                total_retries += 1;
                src_entry.retries += 1;
            }
            if pkt.is_duplicate {
                total_duplicates += 1;
                src_entry.duplicates += 1;
            }

            match pkt.status {
                PacketStatus::Delivered => {
                    src_entry.packets_delivered_from_node += 1;
                }
                PacketStatus::Collided => {
                    loss_breakdown.collision += 1;
                    src_entry.collisions += 1;
                }
                PacketStatus::Lost => {
                    let reason = pkt
                        .loss_reason
                        .as_deref()
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    if reason.contains("collision") {
                        loss_breakdown.collision += 1;
                        src_entry.collisions += 1;
                    } else if reason.contains("sensitivity")
                        || reason.contains("threshold")
                        || reason.contains("snr")
                    {
                        loss_breakdown.sensitivity_or_snr += 1;
                    } else if reason.contains("route")
                        || reason.contains("hop")
                        || reason.contains("partition")
                    {
                        loss_breakdown.routing_or_hop_limit += 1;
                    } else if reason.contains("timeout") || reason.contains("ack") {
                        loss_breakdown.ack_timeout += 1;
                    } else if reason.contains("duty cycle") {
                        loss_breakdown.duty_cycle_exceeded += 1;
                    } else {
                        loss_breakdown.channel_loss += 1;
                    }
                }
                _ => {}
            }
        }

        for rec in events {
            match &rec.event {
                SimulationEvent::PacketForwarded { via_relay, .. } => {
                    total_forwards += 1;
                    if let Some(entry) = node_map.get_mut(&via_relay.0) {
                        entry.packets_forwarded += 1;
                    }
                }
                SimulationEvent::AckReceived { .. } => {
                    ack_received_count += 1;
                }
                SimulationEvent::DuplicateDetected { .. } => {
                    // Already counted per-packet if marked on Packet; count fallback only when packets list lacks duplicates
                }
                _ => {}
            }
        }

        // Preserve worker airtime when node has forwarded or historical activity
        for node in topology.nodes.values() {
            if let Some(entry) = node_map.get_mut(&node.id.0) {
                if node.total_airtime_ms > entry.airtime_ms {
                    entry.airtime_ms = node.total_airtime_ms;
                }
                if node.packets_received > entry.packets_received {
                    entry.packets_received = node.packets_received;
                }
                entry.duty_cycle_pct = if virtual_time_ms > 0 {
                    (entry.airtime_ms / virtual_time_ms as f64 * 100.0).min(100.0)
                } else {
                    0.0
                };
                entry.delivery_ratio = if entry.packets_sent > 0 {
                    entry.packets_delivered_from_node as f64 / entry.packets_sent as f64
                } else {
                    0.0
                };
            }
        }

        Self {
            source,
            virtual_time_ms,
            packet_stats,
            loss_breakdown,
            total_retries,
            total_duplicates,
            total_forwards,
            ack_received_count,
            per_node: node_map.into_values().collect(),
        }
    }
}

/// Compares simulated packet metrics against live hardware RX captures (HIL validation).
///
/// Both inputs must carry explicit provenance. Packets without the expected
/// `DataSource` are ignored, so a same-source slice cannot masquerade as an
/// independent measured/simulated comparison.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HilComparison {
    pub sim_packets: u64,
    pub hw_packets: u64,
    pub sim_avg_rssi_dbm: Option<f32>,
    pub hw_avg_rssi_dbm: Option<f32>,
    pub sim_avg_snr_db: Option<f32>,
    pub hw_avg_snr_db: Option<f32>,
    pub rssi_delta_db: Option<f32>,
    pub snr_delta_db: Option<f32>,
}

impl HilComparison {
    /// Computes the comparison and returns `None` when provenance checks fail.
    ///
    /// A valid comparison requires at least one simulated packet and at least
    /// one hardware packet. Both averages must be present.
    pub fn compute(sim_packets: &[Packet], hw_packets: &[Packet]) -> Option<Self> {
        let avg_opt = |vals: &[f32]| -> Option<f32> {
            if vals.is_empty() {
                None
            } else {
                Some(vals.iter().sum::<f32>() / vals.len() as f32)
            }
        };

        // Enforce provenance: only accepted sources contribute.
        let sim: Vec<&Packet> = sim_packets
            .iter()
            .filter(|p| p.source == DataSource::Simulation)
            .collect();
        let hw: Vec<&Packet> = hw_packets
            .iter()
            .filter(|p| p.source == DataSource::Hardware)
            .collect();

        if sim.is_empty() || hw.is_empty() {
            return None;
        }

        let sim_rssi: Vec<f32> = sim.iter().filter_map(|p| p.rssi_dbm).collect();
        let hw_rssi: Vec<f32> = hw.iter().filter_map(|p| p.rssi_dbm).collect();
        let sim_snr: Vec<f32> = sim.iter().filter_map(|p| p.snr_db).collect();
        let hw_snr: Vec<f32> = hw.iter().filter_map(|p| p.snr_db).collect();

        let (Some(sim_avg_rssi), Some(hw_avg_rssi), Some(sim_avg_snr), Some(hw_avg_snr)) = (
            avg_opt(&sim_rssi),
            avg_opt(&hw_rssi),
            avg_opt(&sim_snr),
            avg_opt(&hw_snr),
        ) else {
            return None;
        };

        Some(Self {
            sim_packets: sim.len() as u64,
            hw_packets: hw.len() as u64,
            sim_avg_rssi_dbm: Some(sim_avg_rssi),
            hw_avg_rssi_dbm: Some(hw_avg_rssi),
            sim_avg_snr_db: Some(sim_avg_snr),
            hw_avg_snr_db: Some(hw_avg_snr),
            rssi_delta_db: Some(hw_avg_rssi - sim_avg_rssi),
            snr_delta_db: Some(hw_avg_snr - sim_avg_snr),
        })
    }
}

/// Communication statistics for a defined experiment window.
///
/// Handling of edge cases:
/// - **Duplicates**: Packets marked `is_duplicate` or sharing an already-seen `(source_id, sequence_number)`
///   are counted in `duplicate_count` and do not inflate `total_received`.
/// - **Out-of-order packets**: Non-duplicate received packets whose `sequence_number` is lower than the
///   highest sequence seen so far from that source increment `out_of_order_count`.
/// - **Retransmissions**: Packets with `retry_attempt > 0` increment `retransmission_count`.
/// - **PDR**: `PDR = (total_received / expected_packets) * 100.0` (clamped to `0.0..=100.0`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CommunicationStats {
    pub expected_packets: u64,
    pub total_transmitted: u64,
    pub total_received: u64,
    pub successful_transmissions: u64,
    pub duplicate_count: u64,
    pub out_of_order_count: u64,
    pub retransmission_count: u64,
    pub missing_sequences: Vec<u32>,
    pub pdr_pct: f64,
    pub loss_pct: f64,
    pub rssi_min: Option<f32>,
    pub rssi_max: Option<f32>,
    pub rssi_avg: Option<f32>,
    pub snr_min: Option<f32>,
    pub snr_max: Option<f32>,
    pub snr_avg: Option<f32>,
    pub rssi_histogram: Vec<(String, u64)>,
    pub snr_histogram: Vec<(String, u64)>,
}

impl CommunicationStats {
    pub fn compute(packets: &[Packet], expected_override: Option<u64>) -> Self {
        let total_transmitted = packets.len() as u64;
        let mut seen_seqs: BTreeSet<(u32, u32)> = BTreeSet::new();
        let mut highest_seq_by_src: BTreeMap<u32, u32> = BTreeMap::new();
        let mut all_rx_seqs: BTreeSet<u32> = BTreeSet::new();
        let mut max_seq: u32 = 0;

        let mut total_received = 0u64;
        let mut duplicate_count = 0u64;
        let mut out_of_order_count = 0u64;
        let mut retransmission_count = 0u64;

        let mut rssi_vals = Vec::new();
        let mut snr_vals = Vec::new();
        let mut rssi_bins = [0u64; 4]; // <-115, -115..-100, -100..-85, >=-85
        let mut snr_bins = [0u64; 4]; // <-10, -10..0, 0..6, >=6

        for pkt in packets {
            let seq = pkt.header.sequence_number;
            if seq > max_seq {
                max_seq = seq;
            }
            if pkt.retry_attempt > 0 {
                retransmission_count += 1;
            }

            let is_rx = pkt.status == PacketStatus::Delivered || pkt.source == DataSource::Hardware;
            if is_rx {
                let key = (pkt.header.source_id.0, seq);
                if pkt.is_duplicate || !seen_seqs.insert(key) {
                    duplicate_count += 1;
                } else {
                    total_received += 1;
                    all_rx_seqs.insert(seq);
                    let prev_high = highest_seq_by_src
                        .entry(pkt.header.source_id.0)
                        .or_insert(0);
                    if seq < *prev_high {
                        out_of_order_count += 1;
                    } else {
                        *prev_high = seq;
                    }
                }
            }

            if let Some(rssi) = pkt.rssi_dbm {
                rssi_vals.push(rssi);
                if rssi < -115.0 {
                    rssi_bins[0] += 1;
                } else if rssi < -100.0 {
                    rssi_bins[1] += 1;
                } else if rssi < -85.0 {
                    rssi_bins[2] += 1;
                } else {
                    rssi_bins[3] += 1;
                }
            }
            if let Some(snr) = pkt.snr_db {
                snr_vals.push(snr);
                if snr < -10.0 {
                    snr_bins[0] += 1;
                } else if snr < 0.0 {
                    snr_bins[1] += 1;
                } else if snr < 6.0 {
                    snr_bins[2] += 1;
                } else {
                    snr_bins[3] += 1;
                }
            }
        }

        let expected_packets = expected_override
            .unwrap_or_else(|| total_transmitted.max(max_seq as u64))
            .max(total_received);

        let check_max = expected_packets.min(1000) as u32;
        let mut missing_sequences = Vec::new();
        if check_max > 0 && !all_rx_seqs.is_empty() {
            for s in 1..=check_max {
                if !all_rx_seqs.contains(&s) {
                    missing_sequences.push(s);
                }
            }
        }

        let pdr_pct = if expected_packets > 0 {
            ((total_received as f64 / expected_packets as f64) * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };
        let loss_pct = if expected_packets > 0 {
            (100.0 - pdr_pct).max(0.0)
        } else {
            0.0
        };

        let stats_opt = |vals: &[f32]| -> (Option<f32>, Option<f32>, Option<f32>) {
            if vals.is_empty() {
                (None, None, None)
            } else {
                let min = vals.iter().copied().fold(f32::INFINITY, f32::min);
                let max = vals.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                let avg = vals.iter().sum::<f32>() / vals.len() as f32;
                (Some(min), Some(max), Some(avg))
            }
        };

        let (rssi_min, rssi_max, rssi_avg) = stats_opt(&rssi_vals);
        let (snr_min, snr_max, snr_avg) = stats_opt(&snr_vals);

        Self {
            expected_packets,
            total_transmitted,
            total_received,
            successful_transmissions: total_received,
            duplicate_count,
            out_of_order_count,
            retransmission_count,
            missing_sequences,
            pdr_pct,
            loss_pct,
            rssi_min,
            rssi_max,
            rssi_avg,
            snr_min,
            snr_max,
            snr_avg,
            rssi_histogram: vec![
                ("<-115 dBm".to_string(), rssi_bins[0]),
                ("-115..-100".to_string(), rssi_bins[1]),
                ("-100..-85".to_string(), rssi_bins[2]),
                (">=-85 dBm".to_string(), rssi_bins[3]),
            ],
            snr_histogram: vec![
                ("<-10 dB".to_string(), snr_bins[0]),
                ("-10..0 dB".to_string(), snr_bins[1]),
                ("0..6 dB".to_string(), snr_bins[2]),
                (">=6 dB".to_string(), snr_bins[3]),
            ],
        }
    }
}

/// Single application-level ping sample (includes serial and device processing overhead).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingSample {
    pub seq: u32,
    pub sent_at_ms: u64,
    pub rtt_ms: Option<f64>,
    pub timed_out: bool,
    pub failed: bool,
    pub error: Option<String>,
}

/// Aggregated application-level RTT statistics (includes serial & device processing overhead).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RttStats {
    pub sent: u64,
    pub received: u64,
    pub timed_out: u64,
    pub failed: u64,
    pub min_ms: Option<f64>,
    pub max_ms: Option<f64>,
    pub avg_ms: Option<f64>,
    pub std_dev_ms: Option<f64>,
    pub p50_ms: Option<f64>,
    pub p95_ms: Option<f64>,
}

impl RttStats {
    pub fn compute(samples: &[PingSample]) -> Self {
        let sent = samples.len() as u64;
        let mut timed_out = 0u64;
        let mut failed = 0u64;
        let mut rtts = Vec::new();

        for s in samples {
            if s.timed_out {
                timed_out += 1;
            } else if s.failed {
                failed += 1;
            } else if let Some(rtt) = s.rtt_ms {
                rtts.push(rtt);
            }
        }

        let received = rtts.len() as u64;
        if rtts.is_empty() {
            return Self {
                sent,
                received: 0,
                timed_out,
                failed,
                ..Default::default()
            };
        }

        rtts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let min_ms = Some(rtts[0]);
        let max_ms = Some(rtts[rtts.len() - 1]);
        let avg = rtts.iter().sum::<f64>() / rtts.len() as f64;
        let variance = rtts.iter().map(|v| (v - avg).powi(2)).sum::<f64>() / rtts.len() as f64;
        let std_dev_ms = Some(variance.sqrt());

        let percentile = |p: f64| -> f64 {
            let idx = ((p / 100.0) * (rtts.len().saturating_sub(1) as f64)).round() as usize;
            rtts[idx.min(rtts.len() - 1)]
        };

        Self {
            sent,
            received,
            timed_out,
            failed,
            min_ms,
            max_ms,
            avg_ms: Some(avg),
            std_dev_ms,
            p50_ms: Some(percentile(50.0)),
            p95_ms: Some(percentile(95.0)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_packets_stats() {
        let stats = PacketStats::compute_from_packets(&[]);
        assert_eq!(stats.total_transmitted, 0);
        assert_eq!(stats.delivery_ratio, 0.0);
    }

    #[test]
    fn test_packet_stats_calculation() {
        let config = RadioConfiguration::default();
        let mut p1 = Packet::new(
            NodeId(2),
            NodeId(1),
            1,
            "test1",
            &config,
            100,
            DataSource::Simulation,
        );
        p1.status = PacketStatus::Delivered;
        p1.transmission_start_ms = Some(100);
        p1.completed_at_ms = Some(150);

        let mut p2 = Packet::new(
            NodeId(3),
            NodeId(1),
            1,
            "test2",
            &config,
            200,
            DataSource::Simulation,
        );
        p2.status = PacketStatus::Lost;

        let stats = PacketStats::compute_from_packets(&[p1, p2]);
        assert_eq!(stats.total_transmitted, 2);
        assert_eq!(stats.total_received, 1);
        assert_eq!(stats.total_lost, 1);
        assert_eq!(stats.delivery_ratio, 0.5);
        assert_eq!(stats.average_latency_ms, 50.0);
    }

    #[test]
    fn test_network_analytics_breakdown_and_duty_cycle() {
        let mut topo = NetworkTopology::create_default_mesh();
        if let Some(relay) = topo.get_node_mut(NodeId(4)) {
            relay.total_airtime_ms = 250.0;
        }
        let cfg = RadioConfiguration::default();

        let mut ok_pkt = Packet::new(
            NodeId(2),
            NodeId(1),
            1,
            "ok",
            &cfg,
            1000,
            DataSource::Simulation,
        );
        ok_pkt.status = PacketStatus::Delivered;
        ok_pkt.transmission_start_ms = Some(1000);
        ok_pkt.completed_at_ms = Some(1060);
        ok_pkt.retry_attempt = 1;

        let mut col_pkt = Packet::new(
            NodeId(3),
            NodeId(1),
            1,
            "col",
            &cfg,
            1100,
            DataSource::Simulation,
        );
        col_pkt.status = PacketStatus::Collided;
        col_pkt.loss_reason = Some("Co-SF Collision".to_string());

        let mut dup_pkt = Packet::new(
            NodeId(2),
            NodeId(1),
            1,
            "ok-dup",
            &cfg,
            1500,
            DataSource::Simulation,
        );
        dup_pkt.status = PacketStatus::Delivered;
        dup_pkt.is_duplicate = true;

        let mut route_pkt = Packet::new(
            NodeId(3),
            NodeId(1),
            2,
            "noroute",
            &cfg,
            2000,
            DataSource::Simulation,
        );
        route_pkt.status = PacketStatus::Lost;
        route_pkt.loss_reason = Some("No route to gateway (partition)".to_string());

        let events = vec![
            SimulationEventRecord::new(
                1,
                DataSource::Simulation,
                SimulationEvent::PacketForwarded {
                    packet_id: ok_pkt.id,
                    via_relay: NodeId(4),
                    next_hop: NodeId(1),
                    hop_count: 1,
                    timestamp_ms: 1020,
                },
            ),
            SimulationEventRecord::new(
                2,
                DataSource::Simulation,
                SimulationEvent::AckReceived {
                    packet_id: ok_pkt.id,
                    source_id: NodeId(2),
                    timestamp_ms: 1120,
                },
            ),
        ];

        let analytics = NetworkAnalytics::compute(
            &topo,
            &[ok_pkt, col_pkt, dup_pkt, route_pkt],
            &events,
            10_000,
            DataSource::Simulation,
        );

        assert_eq!(analytics.source, DataSource::Simulation);
        assert_eq!(analytics.loss_breakdown.collision, 1);
        assert_eq!(analytics.loss_breakdown.routing_or_hop_limit, 1);
        assert_eq!(analytics.total_retries, 1);
        assert_eq!(analytics.total_duplicates, 1);
        assert_eq!(analytics.total_forwards, 1);
        assert_eq!(analytics.ack_received_count, 1);

        let relay = analytics
            .per_node
            .iter()
            .find(|n| n.node_id == NodeId(4))
            .expect("Relay analytics missing");
        assert_eq!(relay.packets_forwarded, 1);
        assert!((relay.duty_cycle_pct - 2.5).abs() < 0.01);
    }

    #[test]
    fn test_hil_comparison_uses_independent_sources() {
        let cfg = RadioConfiguration::default();

        let mut sim = Packet::new(
            NodeId(2),
            NodeId(1),
            1,
            "sim",
            &cfg,
            100,
            DataSource::Simulation,
        );
        sim.rssi_dbm = Some(-80.0);
        sim.snr_db = Some(10.0);

        let mut hw = Packet::new(
            NodeId(2),
            NodeId(1),
            1,
            "hw",
            &cfg,
            100,
            DataSource::Hardware,
        );
        hw.rssi_dbm = Some(-90.0);
        hw.snr_db = Some(5.0);

        let cmp = HilComparison::compute(&[sim], &[hw]).expect("comparison should be valid");
        assert_eq!(cmp.sim_packets, 1);
        assert_eq!(cmp.hw_packets, 1);
        assert_eq!(cmp.sim_avg_rssi_dbm, Some(-80.0));
        assert_eq!(cmp.hw_avg_rssi_dbm, Some(-90.0));
        assert_eq!(cmp.rssi_delta_db, Some(-10.0));
        assert_eq!(cmp.snr_delta_db, Some(-5.0));
    }

    #[test]
    fn test_hil_comparison_rejects_same_source() {
        let cfg = RadioConfiguration::default();
        let mut sim = Packet::new(
            NodeId(2),
            NodeId(1),
            1,
            "sim",
            &cfg,
            100,
            DataSource::Simulation,
        );
        sim.rssi_dbm = Some(-80.0);
        sim.snr_db = Some(10.0);

        // Passing the same simulated slice for both sides must not produce a comparison.
        assert!(HilComparison::compute(&[sim.clone()], &[sim]).is_none());
    }

    #[test]
    fn test_hil_comparison_rejects_missing_provenance() {
        let cfg = RadioConfiguration::default();
        let mut sim = Packet::new(
            NodeId(2),
            NodeId(1),
            1,
            "sim",
            &cfg,
            100,
            DataSource::Simulation,
        );
        sim.rssi_dbm = Some(-80.0);
        sim.snr_db = Some(10.0);

        // Missing hardware data -> no comparison.
        assert!(HilComparison::compute(&[sim.clone()], &[]).is_none());
        // Missing simulated data -> no comparison.
        assert!(HilComparison::compute(&[], &[sim]).is_none());
    }

    #[test]
    fn test_hil_comparison_requires_signal_metadata() {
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
            1,
            "hw",
            &cfg,
            100,
            DataSource::Hardware,
        );

        // Packets exist but carry no RSSI/SNR -> cannot report a meaningful comparison.
        assert!(HilComparison::compute(&[sim], &[hw]).is_none());
    }

    #[test]
    fn test_communication_stats_pdr_missing_duplicates_and_out_of_order() {
        let cfg = RadioConfiguration::default();
        let mk = |seq: u32, dup: bool, rssi: f32, snr: f32| {
            let mut p = Packet::new(
                NodeId(2),
                NodeId(1),
                seq,
                "PING",
                &cfg,
                100,
                DataSource::Simulation,
            );
            p.status = PacketStatus::Delivered;
            p.is_duplicate = dup;
            p.rssi_dbm = Some(rssi);
            p.snr_db = Some(snr);
            p
        };

        // Receive seq 1, 3, 2 (out of order), 3 (dup). Expected = 4 (seq 4 missing).
        let pkts = vec![
            mk(1, false, -90.0, 5.0),
            mk(3, false, -95.0, 2.0),
            mk(2, false, -105.0, -2.0),
            mk(3, true, -95.0, 2.0),
        ];
        let stats = CommunicationStats::compute(&pkts, Some(4));
        assert_eq!(stats.total_received, 3);
        assert_eq!(stats.duplicate_count, 1);
        assert_eq!(stats.out_of_order_count, 1);
        assert_eq!(stats.missing_sequences, vec![4]);
        assert!((stats.pdr_pct - 75.0).abs() < 0.01);
        assert!((stats.loss_pct - 25.0).abs() < 0.01);
        assert_eq!(stats.rssi_min, Some(-105.0));
        assert_eq!(stats.rssi_max, Some(-90.0));
    }

    #[test]
    fn test_rtt_stats_percentiles_and_timeouts() {
        let samples = vec![
            PingSample {
                seq: 1,
                sent_at_ms: 0,
                rtt_ms: Some(10.0),
                timed_out: false,
                failed: false,
                error: None,
            },
            PingSample {
                seq: 2,
                sent_at_ms: 1000,
                rtt_ms: Some(20.0),
                timed_out: false,
                failed: false,
                error: None,
            },
            PingSample {
                seq: 3,
                sent_at_ms: 2000,
                rtt_ms: Some(30.0),
                timed_out: false,
                failed: false,
                error: None,
            },
            PingSample {
                seq: 4,
                sent_at_ms: 3000,
                rtt_ms: None,
                timed_out: true,
                failed: false,
                error: Some("Timeout".to_string()),
            },
        ];
        let stats = RttStats::compute(&samples);
        assert_eq!(stats.sent, 4);
        assert_eq!(stats.received, 3);
        assert_eq!(stats.timed_out, 1);
        assert_eq!(stats.min_ms, Some(10.0));
        assert_eq!(stats.max_ms, Some(30.0));
        assert_eq!(stats.avg_ms, Some(20.0));
        assert_eq!(stats.p50_ms, Some(20.0));
        assert!(stats.std_dev_ms.unwrap() > 8.0);
    }
}
