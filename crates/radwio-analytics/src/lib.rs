//! Analytics and statistics calculations for radwio.

use radwio_domain::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
    pub fn compute(sim_packets: &[Packet], hw_packets: &[Packet]) -> Self {
        let avg_opt = |vals: Vec<f32>| -> Option<f32> {
            if vals.is_empty() {
                None
            } else {
                Some(vals.iter().sum::<f32>() / vals.len() as f32)
            }
        };

        let sim_avg_rssi = avg_opt(sim_packets.iter().filter_map(|p| p.rssi_dbm).collect());
        let hw_avg_rssi = avg_opt(hw_packets.iter().filter_map(|p| p.rssi_dbm).collect());
        let sim_avg_snr = avg_opt(sim_packets.iter().filter_map(|p| p.snr_db).collect());
        let hw_avg_snr = avg_opt(hw_packets.iter().filter_map(|p| p.snr_db).collect());

        let rssi_delta_db = match (sim_avg_rssi, hw_avg_rssi) {
            (Some(s), Some(h)) => Some(h - s),
            _ => None,
        };
        let snr_delta_db = match (sim_avg_snr, hw_avg_snr) {
            (Some(s), Some(h)) => Some(h - s),
            _ => None,
        };

        Self {
            sim_packets: sim_packets.len() as u64,
            hw_packets: hw_packets.len() as u64,
            sim_avg_rssi_dbm: sim_avg_rssi,
            hw_avg_rssi_dbm: hw_avg_rssi,
            sim_avg_snr_db: sim_avg_snr,
            hw_avg_snr_db: hw_avg_snr,
            rssi_delta_db,
            snr_delta_db,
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
        let mut p1 = Packet::new(NodeId(2), NodeId(1), 1, "test1", &config, 100);
        p1.status = PacketStatus::Delivered;
        p1.transmission_start_ms = Some(100);
        p1.completed_at_ms = Some(150);

        let mut p2 = Packet::new(NodeId(3), NodeId(1), 1, "test2", &config, 200);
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

        let mut ok_pkt = Packet::new(NodeId(2), NodeId(1), 1, "ok", &cfg, 1000);
        ok_pkt.status = PacketStatus::Delivered;
        ok_pkt.transmission_start_ms = Some(1000);
        ok_pkt.completed_at_ms = Some(1060);
        ok_pkt.retry_attempt = 1;

        let mut col_pkt = Packet::new(NodeId(3), NodeId(1), 1, "col", &cfg, 1100);
        col_pkt.status = PacketStatus::Collided;
        col_pkt.loss_reason = Some("Co-SF Collision".to_string());

        let mut dup_pkt = Packet::new(NodeId(2), NodeId(1), 1, "ok-dup", &cfg, 1500);
        dup_pkt.status = PacketStatus::Delivered;
        dup_pkt.is_duplicate = true;

        let mut route_pkt = Packet::new(NodeId(3), NodeId(1), 2, "noroute", &cfg, 2000);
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
}
