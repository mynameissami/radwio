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

/// Explicit missing/availability classification for telemetry & link metrics (Phase 3.5).
/// Ensures missing values display as `Not measured` / `Unknown` rather than fabricated zeros.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MetricAvailability<T> {
    Available(T),
    Simulated(T),
    NotMeasured,
    Unsupported,
    Stale,
    Unknown,
}

impl<T> MetricAvailability<T> {
    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Available(v) | Self::Simulated(v) => Some(v),
            _ => None,
        }
    }

    pub fn state_label(&self) -> &'static str {
        match self {
            Self::Available(_) => "Available",
            Self::Simulated(_) => "Simulated",
            Self::NotMeasured => "Not measured",
            Self::Unsupported => "Unsupported",
            Self::Stale => "Stale",
            Self::Unknown => "Unknown",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LinkQualityStatus {
    Good,
    Degraded,
    Poor,
    Inactive,
    #[default]
    Unknown,
}

impl LinkQualityStatus {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Good => "Good",
            Self::Degraded => "Degraded",
            Self::Poor => "Poor",
            Self::Inactive => "Inactive",
            Self::Unknown => "Unknown",
        }
    }
}

/// Configurable thresholds adjusted for active radio sensitivity and staleness window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinkQualityThresholds {
    pub good_pdr_pct: f64,
    pub degraded_pdr_pct: f64,
    pub good_snr_margin_db: f32,
    pub degraded_snr_margin_db: f32,
    pub good_rssi_above_sens_db: f32,
    pub degraded_rssi_above_sens_db: f32,
    pub stale_timeout_ms: u64,
}

impl Default for LinkQualityThresholds {
    fn default() -> Self {
        Self {
            good_pdr_pct: 90.0,
            degraded_pdr_pct: 60.0,
            good_snr_margin_db: 2.0,
            degraded_snr_margin_db: -6.0,
            good_rssi_above_sens_db: 18.0,
            degraded_rssi_above_sens_db: 6.0,
            stale_timeout_ms: 120_000,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinkMeasurementSample {
    pub timestamp_ms: u64,
    pub rssi_dbm: Option<f32>,
    pub snr_db: Option<f32>,
    pub delivered: bool,
    pub latency_ms: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct DirectionalLinkMetrics {
    pub link_id: Option<LinkId>,
    pub source: Option<DataSource>,
    pub tx_count: u64,
    pub rx_count: u64,
    pub lost_count: u64,
    pub collided_count: u64,
    pub pdr_pct: Option<f64>,
    pub packet_loss_pct: Option<f64>,
    pub avg_rssi_dbm: Option<f32>,
    pub avg_snr_db: Option<f32>,
    pub last_rssi_dbm: Option<f32>,
    pub last_snr_db: Option<f32>,
    pub avg_latency_ms: Option<f64>,
    pub last_packet_id: Option<PacketId>,
    pub last_seen_ms: Option<u64>,
    pub quality_status: LinkQualityStatus,
    pub is_stale: bool,
    pub history: Vec<LinkMeasurementSample>,
}

impl DirectionalLinkMetrics {
    pub fn evaluate_quality(
        &self,
        metric: LinkQualityMetric,
        link_active: bool,
        sens_threshold_dbm: f32,
        now_ms: u64,
        thresholds: &LinkQualityThresholds,
    ) -> (LinkQualityStatus, bool) {
        if !link_active {
            return (LinkQualityStatus::Inactive, false);
        }
        if self.tx_count == 0 && self.rx_count == 0 {
            return (LinkQualityStatus::Unknown, false);
        }
        let is_stale = self
            .last_seen_ms
            .is_some_and(|ts| now_ms.saturating_sub(ts) > thresholds.stale_timeout_ms);

        let status = match metric {
            LinkQualityMetric::Pdr => match self.pdr_pct {
                Some(pdr) if pdr >= thresholds.good_pdr_pct => LinkQualityStatus::Good,
                Some(pdr) if pdr >= thresholds.degraded_pdr_pct => LinkQualityStatus::Degraded,
                Some(_) => LinkQualityStatus::Poor,
                None => LinkQualityStatus::Unknown,
            },
            LinkQualityMetric::PacketLoss => match self.packet_loss_pct {
                Some(loss) if loss <= (100.0 - thresholds.good_pdr_pct) => LinkQualityStatus::Good,
                Some(loss) if loss <= (100.0 - thresholds.degraded_pdr_pct) => {
                    LinkQualityStatus::Degraded
                }
                Some(_) => LinkQualityStatus::Poor,
                None => LinkQualityStatus::Unknown,
            },
            LinkQualityMetric::Rssi => match self.avg_rssi_dbm {
                Some(rssi) if rssi >= sens_threshold_dbm + thresholds.good_rssi_above_sens_db => {
                    LinkQualityStatus::Good
                }
                Some(rssi)
                    if rssi >= sens_threshold_dbm + thresholds.degraded_rssi_above_sens_db =>
                {
                    LinkQualityStatus::Degraded
                }
                Some(_) => LinkQualityStatus::Poor,
                None => LinkQualityStatus::Unknown,
            },
            LinkQualityMetric::Snr => match self.avg_snr_db {
                Some(snr) if snr >= thresholds.good_snr_margin_db => LinkQualityStatus::Good,
                Some(snr) if snr >= thresholds.degraded_snr_margin_db => {
                    LinkQualityStatus::Degraded
                }
                Some(_) => LinkQualityStatus::Poor,
                None => LinkQualityStatus::Unknown,
            },
        };
        (status, is_stale)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NodeSignalSummary {
    pub last_seen_ms: Option<u64>,
    pub avg_rssi_dbm: Option<f32>,
    pub avg_snr_db: Option<f32>,
    pub pdr_pct: Option<f64>,
    pub loss_pct: Option<f64>,
    pub forwarded_count: u64,
    pub forwarding_success_rate_pct: Option<f64>,
}

#[derive(Debug, Clone, Default)]
pub struct LinkAnalyticsSnapshot {
    pub directional: BTreeMap<LinkId, DirectionalLinkMetrics>,
    pub per_node_signal: BTreeMap<NodeId, NodeSignalSummary>,
    pub missing_sequence_count: u64,
}

impl LinkAnalyticsSnapshot {
    pub fn compute(
        topology: &NetworkTopology,
        packets: &[Packet],
        events: &[SimulationEventRecord],
        metric: LinkQualityMetric,
        expected_source: DataSource,
        now_ms: u64,
        thresholds: &LinkQualityThresholds,
    ) -> Self {
        type LinkAccTuple = (Vec<f32>, Vec<f32>, Vec<f64>, DirectionalLinkMetrics);
        let mut dir_acc: BTreeMap<LinkId, LinkAccTuple> = BTreeMap::new();

        for link in &topology.links {
            let lid = link.id();
            dir_acc.entry(lid).or_insert_with(|| {
                (
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    DirectionalLinkMetrics {
                        link_id: Some(lid),
                        source: None,
                        ..Default::default()
                    },
                )
            });
        }

        // Accumulate per-node outgoing/incoming sequence tracking
        let mut node_seqs: BTreeMap<NodeId, BTreeSet<u32>> = BTreeMap::new();
        let mut node_rssi: BTreeMap<NodeId, Vec<f32>> = BTreeMap::new();
        let mut node_snr: BTreeMap<NodeId, Vec<f32>> = BTreeMap::new();
        let mut node_tx: BTreeMap<NodeId, u64> = BTreeMap::new();
        let mut node_rx_delivered: BTreeMap<NodeId, u64> = BTreeMap::new();
        let mut node_last_seen: BTreeMap<NodeId, u64> = BTreeMap::new();

        for pkt in packets {
            if pkt.source != expected_source {
                continue;
            }
            let src = pkt.header.source_id;
            let dst = pkt.header.destination_id;
            let lid = LinkId::new(src, dst);

            let entry = dir_acc.entry(lid).or_insert_with(|| {
                (
                    Vec::new(),
                    Vec::new(),
                    Vec::new(),
                    DirectionalLinkMetrics {
                        link_id: Some(lid),
                        source: Some(pkt.source),
                        ..Default::default()
                    },
                )
            });
            entry.3.source = Some(pkt.source);
            entry.3.tx_count += 1;
            entry.3.last_packet_id = Some(pkt.id);

            let ts = pkt.completed_at_ms.unwrap_or(pkt.created_at_ms);
            entry.3.last_seen_ms = Some(entry.3.last_seen_ms.map_or(ts, |prev| prev.max(ts)));

            *node_tx.entry(src).or_insert(0) += 1;
            node_seqs
                .entry(src)
                .or_default()
                .insert(pkt.header.sequence_number);
            node_last_seen
                .entry(src)
                .and_modify(|prev| *prev = (*prev).max(ts))
                .or_insert(ts);
            node_last_seen
                .entry(dst)
                .and_modify(|prev| *prev = (*prev).max(ts))
                .or_insert(ts);

            let mut delivered = false;
            let mut latency_ms = None;
            match pkt.status {
                PacketStatus::Delivered => {
                    entry.3.rx_count += 1;
                    *node_rx_delivered.entry(src).or_insert(0) += 1;
                    delivered = true;
                    if let (Some(start), Some(end)) =
                        (pkt.transmission_start_ms, pkt.completed_at_ms)
                    {
                        let lat = end.saturating_sub(start) as f64;
                        latency_ms = Some(lat);
                        entry.2.push(lat);
                    }
                }
                PacketStatus::Lost => entry.3.lost_count += 1,
                PacketStatus::Collided => entry.3.collided_count += 1,
                PacketStatus::Created | PacketStatus::Transmitting => {}
            }

            if let Some(rssi) = pkt.rssi_dbm {
                entry.0.push(rssi);
                entry.3.last_rssi_dbm = Some(rssi);
                node_rssi.entry(src).or_default().push(rssi);
                if dst != src {
                    node_rssi.entry(dst).or_default().push(rssi);
                }
            }
            if let Some(snr) = pkt.snr_db {
                entry.1.push(snr);
                entry.3.last_snr_db = Some(snr);
                node_snr.entry(src).or_default().push(snr);
                if dst != src {
                    node_snr.entry(dst).or_default().push(snr);
                }
            }

            if entry.3.history.len() >= 64 {
                entry.3.history.remove(0);
            }
            entry.3.history.push(LinkMeasurementSample {
                timestamp_ms: ts,
                rssi_dbm: pkt.rssi_dbm,
                snr_db: pkt.snr_db,
                delivered,
                latency_ms,
            });
        }

        let missing_sequence_count = node_seqs
            .values()
            .map(|seqs| {
                if let (Some(&first), Some(&last)) = (seqs.first(), seqs.last()) {
                    let span = (last.saturating_sub(first) + 1) as usize;
                    span.saturating_sub(seqs.len()) as u64
                } else {
                    0
                }
            })
            .sum();

        let mut per_node_forwards: BTreeMap<NodeId, u64> = BTreeMap::new();
        for ev in events {
            if ev.source_category != expected_source {
                continue;
            }
            if let SimulationEvent::PacketForwarded { via_relay, .. } = ev.event {
                *per_node_forwards.entry(via_relay).or_insert(0) += 1;
            }
        }

        let avg_f32 = |v: &[f32]| -> Option<f32> {
            if v.is_empty() {
                None
            } else {
                Some(v.iter().sum::<f32>() / v.len() as f32)
            }
        };
        let avg_f64 = |v: &[f64]| -> Option<f64> {
            if v.is_empty() {
                None
            } else {
                Some(v.iter().sum::<f64>() / v.len() as f64)
            }
        };

        let mut directional = BTreeMap::new();
        for (lid, (rssis, snrs, lats, mut m)) in dir_acc {
            if m.tx_count > 0 {
                let pdr = (m.rx_count as f64 / m.tx_count as f64) * 100.0;
                let loss = ((m.lost_count + m.collided_count) as f64 / m.tx_count as f64) * 100.0;
                m.pdr_pct = Some(pdr.clamp(0.0, 100.0));
                m.packet_loss_pct = Some(loss.clamp(0.0, 100.0));
            }
            m.avg_rssi_dbm = avg_f32(&rssis);
            m.avg_snr_db = avg_f32(&snrs);
            m.avg_latency_ms = avg_f64(&lats);

            let topo_link_active = topology.get_link(lid).is_none_or(|l| l.active);
            let sens_dbm = topology
                .get_node(lid.destination)
                .or_else(|| topology.get_node(lid.source))
                .map_or(-123.0, |n| match n.radio_config.spreading_factor {
                    SpreadingFactor::SF7 => -123.0,
                    SpreadingFactor::SF8 => -126.0,
                    SpreadingFactor::SF9 => -129.0,
                    SpreadingFactor::SF10 => -132.0,
                    SpreadingFactor::SF11 => -134.5,
                    SpreadingFactor::SF12 => -137.0,
                });

            let (qual, stale) =
                m.evaluate_quality(metric, topo_link_active, sens_dbm, now_ms, thresholds);
            m.quality_status = qual;
            m.is_stale = stale;
            directional.insert(lid, m);
        }

        let mut per_node_signal = BTreeMap::new();
        for &node_id in topology.nodes.keys() {
            let tx = node_tx.get(&node_id).copied().unwrap_or(0);
            let rx = node_rx_delivered.get(&node_id).copied().unwrap_or(0);
            let forwards = per_node_forwards.get(&node_id).copied().unwrap_or(0);
            let pdr_pct = if tx > 0 {
                Some((rx as f64 / tx as f64) * 100.0)
            } else {
                None
            };
            let loss_pct = pdr_pct.map(|p| (100.0 - p).clamp(0.0, 100.0));
            per_node_signal.insert(
                node_id,
                NodeSignalSummary {
                    last_seen_ms: node_last_seen.get(&node_id).copied(),
                    avg_rssi_dbm: node_rssi.get(&node_id).and_then(|v| avg_f32(v)),
                    avg_snr_db: node_snr.get(&node_id).and_then(|v| avg_f32(v)),
                    pdr_pct,
                    loss_pct,
                    forwarded_count: forwards,
                    forwarding_success_rate_pct: None,
                },
            );
        }

        Self {
            directional,
            per_node_signal,
            missing_sequence_count,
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

    #[test]
    fn test_directional_link_analytics_preserves_asymmetry_and_missing_values() {
        let topo = NetworkTopology::create_default_star();
        let cfg = RadioConfiguration::default();

        // A -> GW succeeds with RSSI/SNR; reverse direction GW -> A has zero traffic
        let mut p1 = Packet::new(
            NodeId(2),
            NodeId(1),
            1,
            "ping",
            &cfg,
            1000,
            DataSource::Hardware,
        );
        p1.status = PacketStatus::Delivered;
        p1.transmission_start_ms = Some(1000);
        p1.completed_at_ms = Some(1045);
        p1.rssi_dbm = Some(-88.0);
        p1.snr_db = Some(6.5);

        // Missing RSSI/SNR stays None rather than fabricating 0 dBm
        let mut p2 = Packet::new(
            NodeId(2),
            NodeId(1),
            3, // gap: seq 2 missing
            "ping2",
            &cfg,
            2000,
            DataSource::Hardware,
        );
        p2.status = PacketStatus::Lost;

        // Simulation packet must NOT leak into Hardware snapshot
        let mut sim_pkt = Packet::new(
            NodeId(1),
            NodeId(2),
            1,
            "sim",
            &cfg,
            2500,
            DataSource::Simulation,
        );
        sim_pkt.status = PacketStatus::Delivered;
        sim_pkt.rssi_dbm = Some(-50.0);

        let snap = LinkAnalyticsSnapshot::compute(
            &topo,
            &[p1, p2, sim_pkt],
            &[],
            LinkQualityMetric::Pdr,
            DataSource::Hardware,
            200_000,
            &LinkQualityThresholds::default(),
        );

        let fwd = snap
            .directional
            .get(&LinkId::new(NodeId(2), NodeId(1)))
            .expect("2->1 exists");
        assert_eq!(fwd.tx_count, 2);
        assert_eq!(fwd.rx_count, 1);
        assert_eq!(fwd.lost_count, 1);
        assert_eq!(fwd.pdr_pct, Some(50.0));
        assert_eq!(fwd.packet_loss_pct, Some(50.0));
        assert_eq!(fwd.avg_rssi_dbm, Some(-88.0));
        assert_eq!(fwd.avg_snr_db, Some(6.5));
        assert_eq!(fwd.quality_status, LinkQualityStatus::Poor);
        assert!(fwd.is_stale, "200s > 120s stale timeout");

        // Reverse link 1->2 was never measured in Hardware (sim packet filtered out)
        assert!(!snap
            .directional
            .contains_key(&LinkId::new(NodeId(1), NodeId(2))));
        // Receiver node (NodeId(1)) also exposes measured RSSI/SNR from incoming packets
        let rx_sig = snap
            .per_node_signal
            .get(&NodeId(1))
            .expect("receiver signal summary");
        assert_eq!(rx_sig.avg_rssi_dbm, Some(-88.0));
        assert_eq!(rx_sig.avg_snr_db, Some(6.5));
        assert_eq!(snap.missing_sequence_count, 1);
    }
}
