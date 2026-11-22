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
            SimulationEvent::PacketCreated { timestamp_ms, .. } => *timestamp_ms,
            SimulationEvent::TransmissionStarted { timestamp_ms, .. } => *timestamp_ms,
            SimulationEvent::TransmissionCompleted { timestamp_ms, .. } => *timestamp_ms,
            SimulationEvent::PacketReceived { timestamp_ms, .. } => *timestamp_ms,
            SimulationEvent::PacketLost { timestamp_ms, .. } => *timestamp_ms,
            SimulationEvent::CollisionDetected { timestamp_ms, .. } => *timestamp_ms,
            SimulationEvent::NodeStatusChanged { timestamp_ms, .. } => *timestamp_ms,
        }
    }

    pub fn event_type_name(&self) -> &'static str {
        match self {
            SimulationEvent::PacketCreated { .. } => "PacketCreated",
            SimulationEvent::TransmissionStarted { .. } => "TransmissionStarted",
            SimulationEvent::TransmissionCompleted { .. } => "TransmissionCompleted",
            SimulationEvent::PacketReceived { .. } => "PacketReceived",
            SimulationEvent::PacketLost { .. } => "PacketLost",
            SimulationEvent::CollisionDetected { .. } => "CollisionDetected",
            SimulationEvent::NodeStatusChanged { .. } => "NodeStatusChanged",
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
