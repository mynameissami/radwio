//! Analytics and statistics calculations for LoRaScope.

use lorascope_domain::prelude::*;
use serde::{Deserialize, Serialize};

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
}
