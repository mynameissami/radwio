use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

use crate::experiment::DataSource;
use crate::node::NodeId;
use crate::radio::{RadioConfiguration, SpreadingFactor};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PacketId(pub Uuid);

impl PacketId {
    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for PacketId {
    fn default() -> Self {
        Self::new_v4()
    }
}

impl fmt::Display for PacketId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", &self.0.to_string()[..8])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PacketStatus {
    #[default]
    Created,
    Transmitting,
    Delivered,
    Lost,
    Collided,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PacketHeader {
    pub source_id: NodeId,
    pub destination_id: NodeId,
    pub sequence_number: u32,
    pub spreading_factor: SpreadingFactor,
    pub tx_power_dbm: i8,
    pub airtime_ms: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Packet {
    pub id: PacketId,
    pub header: PacketHeader,
    pub payload: Vec<u8>,
    pub payload_preview: String,
    pub status: PacketStatus,
    pub created_at_ms: u64,
    pub transmission_start_ms: Option<u64>,
    pub completed_at_ms: Option<u64>,
    pub rssi_dbm: Option<f32>,
    pub snr_db: Option<f32>,
    pub source: DataSource,
    #[serde(default)]
    pub retry_attempt: u8,
    #[serde(default)]
    pub is_duplicate: bool,
    #[serde(default)]
    pub ack_received: bool,
    #[serde(default)]
    pub hop_count: u8,
    #[serde(default)]
    pub loss_reason: Option<String>,
}

impl Packet {
    pub fn new(
        source_id: NodeId,
        destination_id: NodeId,
        sequence_number: u32,
        payload_text: impl Into<String>,
        radio_config: &RadioConfiguration,
        created_at_ms: u64,
        source: DataSource,
    ) -> Self {
        let text = payload_text.into();
        let bytes = text.as_bytes().to_vec();
        let airtime_ms = radio_config.calculate_time_on_air_ms(bytes.len());

        Self {
            id: PacketId::new_v4(),
            header: PacketHeader {
                source_id,
                destination_id,
                sequence_number,
                spreading_factor: radio_config.spreading_factor,
                tx_power_dbm: radio_config.tx_power_dbm,
                airtime_ms,
            },
            payload: bytes,
            payload_preview: text,
            status: PacketStatus::Created,
            created_at_ms,
            transmission_start_ms: None,
            completed_at_ms: None,
            rssi_dbm: None,
            snr_db: None,
            source,
            retry_attempt: 0,
            is_duplicate: false,
            ack_received: false,
            hop_count: 1,
            loss_reason: None,
        }
    }

    pub fn payload_length(&self) -> usize {
        self.payload.len()
    }
}
