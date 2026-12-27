use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

use crate::experiment::DataSource;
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
    Unknown,
}

impl NodeRole {
    pub fn label(&self) -> &'static str {
        match self {
            Self::EndNode => "End Node",
            Self::Gateway => "Gateway",
            Self::Relay => "Relay",
            Self::Unknown => "Unknown Device",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum NodeStatus {
    #[default]
    Active,
    Sleeping,
    Offline,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DeploymentEnvironment {
    #[default]
    Unknown,
    Indoor,
    Outdoor,
    Mixed,
}

impl DeploymentEnvironment {
    pub fn all() -> &'static [Self] {
        &[Self::Unknown, Self::Indoor, Self::Outdoor, Self::Mixed]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Unknown => "Unspecified",
            Self::Indoor => "Indoor",
            Self::Outdoor => "Outdoor",
            Self::Mixed => "Mixed (Indoor/Outdoor)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LineOfSight {
    #[default]
    Unknown,
    Clear,
    Obstructed,
    Nlos,
}

impl LineOfSight {
    pub fn all() -> &'static [Self] {
        &[Self::Unknown, Self::Clear, Self::Obstructed, Self::Nlos]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Unknown => "Unknown",
            Self::Clear => "Clear LoS",
            Self::Obstructed => "Partial Obstruction",
            Self::Nlos => "Non-Line-of-Sight",
        }
    }
}

/// Optional physical deployment record entered manually by a researcher.
/// Never derived or inferred from 2D topology canvas pixel coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct PhysicalDeployment {
    pub coordinates_m: Option<(f64, f64)>,
    pub height_m: Option<f32>,
    pub antenna_info: String,
    pub environment: DeploymentEnvironment,
    pub line_of_sight: LineOfSight,
    pub notes: String,
}

impl PhysicalDeployment {
    /// Physical Euclidean distance in meters between two manually measured positions.
    pub fn physical_distance_m(&self, other: &Self) -> Option<f64> {
        let (ax, ay) = self.coordinates_m?;
        let (bx, by) = other.coordinates_m?;
        if !ax.is_finite() || !ay.is_finite() || !bx.is_finite() || !by.is_finite() {
            return None;
        }
        let dz = match (self.height_m, other.height_m) {
            (Some(ha), Some(hb)) if ha.is_finite() && hb.is_finite() => (ha - hb) as f64,
            _ => 0.0,
        };
        let dx = bx - ax;
        let dy = by - ay;
        Some((dx * dx + dy * dy + dz * dz).sqrt())
    }
}

/// Hardware identity & observed capability snapshot bound to a topology node in Hardware Mode.
/// Kept strictly separate from virtual simulation parameters.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct HardwareNodeBinding {
    pub device_record_id: Option<Uuid>,
    pub port_path: String,
    pub profile_label: String,
    pub firmware: Option<String>,
    pub dev_addr: Option<String>,
    pub dev_eui: Option<String>,
    pub connection_state_label: String,
    pub capabilities_summary: String,
    pub operating_mode: Option<String>,
    pub regional_band: Option<String>,
    pub supports_raw_lora: Option<bool>,
    pub supports_lorawan: Option<bool>,
    pub battery_mv: Option<u32>,
    pub last_activity_label: Option<String>,
    pub link_observed: bool,
}

fn default_source_kind() -> DataSource {
    DataSource::Simulation
}

fn default_payload_size() -> usize {
    20
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Node {
    pub id: NodeId,
    pub name: String,
    pub role: NodeRole,
    pub status: NodeStatus,
    pub radio_config: RadioConfiguration,
    /// 2D visual position in canvas world coordinates (x, y)
    pub position: (f32, f32),
    /// Average transmission interval in seconds (simulation end-nodes only)
    pub tx_interval_secs: f64,
    /// Random jitter added to transmission interval in seconds (simulation only)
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
    /// Optional logical group tag (e.g., "Roof", "Lab Bench", "Cluster A")
    #[serde(default)]
    pub group: String,
    /// Researcher notes for this node
    #[serde(default)]
    pub notes: String,
    /// Provenance of the node instance (Simulation vs Hardware)
    #[serde(default = "default_source_kind")]
    pub source_kind: DataSource,
    /// Simulated payload byte count for generated frames
    #[serde(default = "default_payload_size")]
    pub payload_size_bytes: usize,
    /// Whether periodic repeated transmissions are active in simulation
    #[serde(default = "default_true")]
    pub repeated_tx_enabled: bool,
    /// Hardware device binding & capabilities when backed by a physical radio
    #[serde(default)]
    pub hardware_binding: Option<HardwareNodeBinding>,
    /// Optional manually entered physical deployment site metadata
    #[serde(default)]
    pub physical_deployment: Option<PhysicalDeployment>,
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
            group: String::new(),
            notes: String::new(),
            source_kind: DataSource::Simulation,
            payload_size_bytes: 20,
            repeated_tx_enabled: true,
            hardware_binding: None,
            physical_deployment: None,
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
            group: String::new(),
            notes: String::new(),
            source_kind: DataSource::Simulation,
            payload_size_bytes: 20,
            repeated_tx_enabled: false,
            hardware_binding: None,
            physical_deployment: None,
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
            group: String::new(),
            notes: String::new(),
            source_kind: DataSource::Simulation,
            payload_size_bytes: 20,
            repeated_tx_enabled: false,
            hardware_binding: None,
            physical_deployment: None,
        }
    }

    pub fn new_unknown_hardware(id: u32, name: impl Into<String>, position: (f32, f32)) -> Self {
        Self {
            id: NodeId(id),
            name: name.into(),
            role: NodeRole::Unknown,
            status: NodeStatus::Offline,
            radio_config: RadioConfiguration::default(),
            position,
            tx_interval_secs: 0.0,
            tx_jitter_secs: 0.0,
            packet_loss_rate: 0.0,
            tx_power_dbm: 14,
            packets_sent: 0,
            packets_received: 0,
            total_airtime_ms: 0.0,
            group: String::new(),
            notes: String::new(),
            source_kind: DataSource::Hardware,
            payload_size_bytes: 20,
            repeated_tx_enabled: false,
            hardware_binding: None,
            physical_deployment: None,
        }
    }

    pub fn is_gateway(&self) -> bool {
        self.role == NodeRole::Gateway
    }
}
