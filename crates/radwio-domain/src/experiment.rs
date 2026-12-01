use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DataSource {
    Simulation,
    Hardware,
    ImportedMeasurement,
    Inferred,
}

impl DataSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            DataSource::Simulation => "Simulation",
            DataSource::Hardware => "Hardware",
            DataSource::ImportedMeasurement => "ImportedMeasurement",
            DataSource::Inferred => "Inferred",
        }
    }

    /// Parses a persisted provenance label.
    ///
    /// Returns `None` for unknown labels instead of silently reclassifying
    /// the data, so callers can decide how to handle corrupt/legacy values.
    pub fn from_str_opt(value: &str) -> Option<Self> {
        match value {
            "Simulation" => Some(DataSource::Simulation),
            "Hardware" => Some(DataSource::Hardware),
            "ImportedMeasurement" => Some(DataSource::ImportedMeasurement),
            "Inferred" => Some(DataSource::Inferred),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Experiment {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub source_type: DataSource,
    pub seed: u64,
    pub total_packets: u64,
    pub delivered_packets: u64,
    pub lost_packets: u64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub configuration_json: String,
    pub notes: String,
}

impl Experiment {
    pub fn new(name: impl Into<String>, description: impl Into<String>, seed: u64) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            description: description.into(),
            source_type: DataSource::Simulation,
            seed,
            total_packets: 0,
            delivered_packets: 0,
            lost_packets: 0,
            created_at: now,
            updated_at: now,
            configuration_json: String::new(),
            notes: String::new(),
        }
    }

    pub fn packet_delivery_ratio(&self) -> f64 {
        if self.total_packets == 0 {
            0.0
        } else {
            (self.delivered_packets as f64) / (self.total_packets as f64)
        }
    }
}
