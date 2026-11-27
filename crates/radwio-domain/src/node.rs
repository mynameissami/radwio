use serde::{Deserialize, Serialize};
use std::fmt;

use crate::radio::RadioConfiguration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NodeId(pub u32);

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Node-{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum NodeRole {
    #[default]
    EndNode,
    Gateway,
    Relay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum NodeStatus {
    #[default]
    Active,
    Sleeping,
    Offline,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub name: String,
    pub role: NodeRole,
    pub status: NodeStatus,
    pub radio_config: RadioConfiguration,
    /// 2D visual position in canvas coordinates (x, y)
    pub position: (f32, f32),
    /// Average transmission interval in seconds (for periodic end-nodes)
    pub tx_interval_secs: f64,
    /// Random jitter added to transmission interval (in seconds)
    pub tx_jitter_secs: f64,
    /// Simulated channel packet loss probability for this node [0.0, 1.0]
    pub packet_loss_rate: f64,
    /// Transmission power (dBm)
    pub tx_power_dbm: i8,
    /// Packet statistics counters
    pub packets_sent: u64,
    pub packets_received: u64,
    /// Cumulative RF time-on-air consumed (ms)
    #[serde(default)]
    pub total_airtime_ms: f64,
}

impl Node {
    pub fn new_end_node(id: u32, name: impl Into<String>, position: (f32, f32)) -> Self {
        Self {
            id: NodeId(id),
            name: name.into(),
            role: NodeRole::EndNode,
            status: NodeStatus::Active,
            radio_config: RadioConfiguration::default(),
            position,
            tx_interval_secs: 5.0,
            tx_jitter_secs: 0.5,
            packet_loss_rate: 0.05,
            tx_power_dbm: 14,
            packets_sent: 0,
            packets_received: 0,
            total_airtime_ms: 0.0,
        }
    }

    pub fn new_relay(id: u32, name: impl Into<String>, position: (f32, f32)) -> Self {
        Self {
            id: NodeId(id),
            name: name.into(),
            role: NodeRole::Relay,
            status: NodeStatus::Active,
            radio_config: RadioConfiguration::default(),
            position,
            tx_interval_secs: 0.0,
            tx_jitter_secs: 0.0,
            packet_loss_rate: 0.02,
            tx_power_dbm: 14,
            packets_sent: 0,
            packets_received: 0,
            total_airtime_ms: 0.0,
        }
    }

    pub fn new_gateway(id: u32, name: impl Into<String>, position: (f32, f32)) -> Self {
        Self {
            id: NodeId(id),
            name: name.into(),
            role: NodeRole::Gateway,
            status: NodeStatus::Active,
            radio_config: RadioConfiguration::default(),
            position,
            tx_interval_secs: 0.0,
            tx_jitter_secs: 0.0,
            packet_loss_rate: 0.0,
            tx_power_dbm: 20,
            packets_sent: 0,
            packets_received: 0,
            total_airtime_ms: 0.0,
        }
    }

    pub fn is_gateway(&self) -> bool {
        self.role == NodeRole::Gateway
    }
}
