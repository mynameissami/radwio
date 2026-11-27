use serde::{Deserialize, Serialize};

use crate::experiment::DataSource;
use crate::node::{NodeId, NodeStatus};
use crate::packet::PacketId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SimulationEvent {
    PacketCreated {
        packet_id: PacketId,
        node_id: NodeId,
        seq: u32,
        timestamp_ms: u64,
    },
    TransmissionStarted {
        packet_id: PacketId,
        source_id: NodeId,
        destination_id: NodeId,
        airtime_ms: f64,
        timestamp_ms: u64,
    },
    TransmissionCompleted {
        packet_id: PacketId,
        source_id: NodeId,
        destination_id: NodeId,
        timestamp_ms: u64,
    },
    PacketReceived {
        packet_id: PacketId,
        source_id: NodeId,
        destination_id: NodeId,
        rssi_dbm: f32,
        snr_db: f32,
        timestamp_ms: u64,
    },
    PacketLost {
        packet_id: PacketId,
        source_id: NodeId,
        destination_id: NodeId,
        reason: String,
        timestamp_ms: u64,
    },
    CollisionDetected {
        packet_id: PacketId,
        colliding_with: PacketId,
        timestamp_ms: u64,
    },
    AckScheduled {
        packet_id: PacketId,
        destination_id: NodeId,
        timestamp_ms: u64,
    },
    AckReceived {
        packet_id: PacketId,
        source_id: NodeId,
        timestamp_ms: u64,
    },
    TimeoutTriggered {
        packet_id: PacketId,
        attempt: u8,
        timestamp_ms: u64,
    },
    RetransmissionScheduled {
        packet_id: PacketId,
        attempt: u8,
        execute_at_ms: u64,
        timestamp_ms: u64,
    },
    DuplicateDetected {
        source_id: NodeId,
        seq: u32,
        timestamp_ms: u64,
    },
    PacketForwarded {
        packet_id: PacketId,
        via_relay: NodeId,
        next_hop: NodeId,
        hop_count: u8,
        timestamp_ms: u64,
    },
    NodeStatusChanged {
        node_id: NodeId,
        old_status: NodeStatus,
        new_status: NodeStatus,
        timestamp_ms: u64,
    },
}

impl SimulationEvent {
    pub fn timestamp_ms(&self) -> u64 {
        match self {
            Self::PacketCreated { timestamp_ms, .. }
            | Self::TransmissionStarted { timestamp_ms, .. }
            | Self::TransmissionCompleted { timestamp_ms, .. }
            | Self::PacketReceived { timestamp_ms, .. }
            | Self::PacketLost { timestamp_ms, .. }
            | Self::CollisionDetected { timestamp_ms, .. }
            | Self::AckScheduled { timestamp_ms, .. }
            | Self::AckReceived { timestamp_ms, .. }
            | Self::TimeoutTriggered { timestamp_ms, .. }
            | Self::RetransmissionScheduled { timestamp_ms, .. }
            | Self::DuplicateDetected { timestamp_ms, .. }
            | Self::PacketForwarded { timestamp_ms, .. }
            | Self::NodeStatusChanged { timestamp_ms, .. } => *timestamp_ms,
        }
    }

    pub fn event_type_name(&self) -> &'static str {
        match self {
            Self::PacketCreated { .. } => "PacketCreated",
            Self::TransmissionStarted { .. } => "TransmissionStarted",
            Self::TransmissionCompleted { .. } => "TransmissionCompleted",
            Self::PacketReceived { .. } => "PacketReceived",
            Self::PacketLost { .. } => "PacketLost",
            Self::CollisionDetected { .. } => "CollisionDetected",
            Self::AckScheduled { .. } => "AckScheduled",
            Self::AckReceived { .. } => "AckReceived",
            Self::TimeoutTriggered { .. } => "TimeoutTriggered",
            Self::RetransmissionScheduled { .. } => "RetransmissionScheduled",
            Self::DuplicateDetected { .. } => "DuplicateDetected",
            Self::PacketForwarded { .. } => "PacketForwarded",
            Self::NodeStatusChanged { .. } => "NodeStatusChanged",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationEventRecord {
    pub seq_id: u64,
    pub event: SimulationEvent,
    pub source_category: DataSource,
    pub recorded_at: chrono::DateTime<chrono::Utc>,
}

impl SimulationEventRecord {
    pub fn new(seq_id: u64, source_category: DataSource, event: SimulationEvent) -> Self {
        Self {
            seq_id,
            event,
            source_category,
            recorded_at: chrono::Utc::now(),
        }
    }
}
