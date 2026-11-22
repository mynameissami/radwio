use chrono::{DateTime, Utc};
use rusqlite::params;
use uuid::Uuid;

use lorascope_domain::prelude::*;

use crate::database::{DatabaseManager, StorageError};

pub struct ExperimentRepository<'a> {
    db: &'a DatabaseManager,
}

impl<'a> ExperimentRepository<'a> {
    pub fn new(db: &'a DatabaseManager) -> Self {
        Self { db }
    }

    pub fn save_experiment(&self, exp: &Experiment) -> Result<(), StorageError> {
        let conn = self.db.connection();
        let id_str = exp.id.to_string();
        let created_str = exp.created_at.to_rfc3339();
        let updated_str = exp.updated_at.to_rfc3339();
        let source_str = exp.source_type.as_str();

        conn.execute(
            r#"
            INSERT INTO experiments (
                id, name, description, source_type, seed,
                total_packets, delivered_packets, lost_packets,
                created_at, updated_at, configuration_json, notes
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                description = excluded.description,
                source_type = excluded.source_type,
                seed = excluded.seed,
                total_packets = excluded.total_packets,
                delivered_packets = excluded.delivered_packets,
                lost_packets = excluded.lost_packets,
                updated_at = excluded.updated_at,
                configuration_json = excluded.configuration_json,
                notes = excluded.notes;
            "#,
            params![
                id_str,
                exp.name,
                exp.description,
                source_str,
                exp.seed as i64,
                exp.total_packets as i64,
                exp.delivered_packets as i64,
                exp.lost_packets as i64,
                created_str,
                updated_str,
                exp.configuration_json,
                exp.notes,
            ],
        )?;

        Ok(())
    }

    pub fn get_experiment(&self, id: &Uuid) -> Result<Option<Experiment>, StorageError> {
        let conn = self.db.connection();
        let id_str = id.to_string();

        let mut stmt = conn.prepare(
            r#"
            SELECT id, name, description, source_type, seed,
                   total_packets, delivered_packets, lost_packets,
                   created_at, updated_at, configuration_json, notes
            FROM experiments WHERE id = ?1
            "#,
        )?;

        let mut rows = stmt.query(params![id_str])?;
        if let Some(row) = rows.next()? {
            let id_raw: String = row.get(0)?;
            let parsed_id = Uuid::parse_str(&id_raw).unwrap_or(*id);
            let name: String = row.get(1)?;
            let description: String = row.get(2)?;
            let source_str: String = row.get(3)?;
            let seed: i64 = row.get(4)?;
            let total_packets: i64 = row.get(5)?;
            let delivered_packets: i64 = row.get(6)?;
            let lost_packets: i64 = row.get(7)?;
            let created_str: String = row.get(8)?;
            let updated_str: String = row.get(9)?;
            let configuration_json: String = row.get(10)?;
            let notes: String = row.get(11)?;

            let source_type = match source_str.as_str() {
                "Hardware" => DataSource::Hardware,
                "ImportedMeasurement" => DataSource::ImportedMeasurement,
                _ => DataSource::Simulation,
            };

            let created_at = DateTime::parse_from_rfc3339(&created_str)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());
            let updated_at = DateTime::parse_from_rfc3339(&updated_str)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());

            Ok(Some(Experiment {
                id: parsed_id,
                name,
                description,
                source_type,
                seed: seed as u64,
                total_packets: total_packets as u64,
                delivered_packets: delivered_packets as u64,
                lost_packets: lost_packets as u64,
                created_at,
                updated_at,
                configuration_json,
                notes,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn list_experiments(&self) -> Result<Vec<Experiment>, StorageError> {
        let conn = self.db.connection();
        let mut stmt = conn.prepare(
            r#"
            SELECT id, name, description, source_type, seed,
                   total_packets, delivered_packets, lost_packets,
                   created_at, updated_at, configuration_json, notes
            FROM experiments ORDER BY updated_at DESC
            "#,
        )?;

        let rows = stmt.query_map([], |row| {
            let id_raw: String = row.get(0)?;
            let parsed_id = Uuid::parse_str(&id_raw).unwrap_or_default();
            let name: String = row.get(1)?;
            let description: String = row.get(2)?;
            let source_str: String = row.get(3)?;
            let seed: i64 = row.get(4)?;
            let total_packets: i64 = row.get(5)?;
            let delivered_packets: i64 = row.get(6)?;
            let lost_packets: i64 = row.get(7)?;
            let created_str: String = row.get(8)?;
            let updated_str: String = row.get(9)?;
            let configuration_json: String = row.get(10)?;
            let notes: String = row.get(11)?;

            let source_type = match source_str.as_str() {
                "Hardware" => DataSource::Hardware,
                "ImportedMeasurement" => DataSource::ImportedMeasurement,
                _ => DataSource::Simulation,
            };

            let created_at = DateTime::parse_from_rfc3339(&created_str)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());
            let updated_at = DateTime::parse_from_rfc3339(&updated_str)
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now());

            Ok(Experiment {
                id: parsed_id,
                name,
                description,
                source_type,
                seed: seed as u64,
                total_packets: total_packets as u64,
                delivered_packets: delivered_packets as u64,
                lost_packets: lost_packets as u64,
                created_at,
                updated_at,
                configuration_json,
                notes,
            })
        })?;

        let mut list = Vec::new();
        for item in rows {
            list.push(item?);
        }
        Ok(list)
    }

    pub fn save_topology(
        &self,
        exp_id: &Uuid,
        topology: &NetworkTopology,
    ) -> Result<(), StorageError> {
        let conn = self.db.connection();
        let json_str = serde_json::to_string(topology)?;
        let id_str = exp_id.to_string();
        let now_str = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO topologies (experiment_id, topology_json, saved_at) VALUES (?1, ?2, ?3)",
            params![id_str, json_str, now_str],
        )?;
        Ok(())
    }

    pub fn load_latest_topology(
        &self,
        exp_id: &Uuid,
    ) -> Result<Option<NetworkTopology>, StorageError> {
        let conn = self.db.connection();
        let id_str = exp_id.to_string();

        let mut stmt = conn.prepare(
            "SELECT topology_json FROM topologies WHERE experiment_id = ?1 ORDER BY id DESC LIMIT 1",
        )?;

        let mut rows = stmt.query(params![id_str])?;
        if let Some(row) = rows.next()? {
            let json_str: String = row.get(0)?;
            let topo: NetworkTopology = serde_json::from_str(&json_str)?;
            Ok(Some(topo))
        } else {
            Ok(None)
        }
    }

    pub fn save_packets(&self, exp_id: &Uuid, packets: &[Packet]) -> Result<(), StorageError> {
        let conn = self.db.connection();
        let id_str = exp_id.to_string();

        let mut stmt = conn.prepare(
            r#"
            INSERT OR REPLACE INTO packets (
                id, experiment_id, source_id, destination_id, sequence_number,
                spreading_factor, tx_power, airtime_ms, status, payload_preview,
                created_at_ms, completed_at_ms, rssi_dbm, snr_db
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
            "#,
        )?;

        for p in packets {
            let status_str = format!("{:?}", p.status);
            stmt.execute(params![
                p.id.0.to_string(),
                id_str,
                p.header.source_id.0 as i64,
                p.header.destination_id.0 as i64,
                p.header.sequence_number as i64,
                p.header.spreading_factor.value() as i64,
                p.header.tx_power_dbm as i64,
                p.header.airtime_ms,
                status_str,
                p.payload_preview,
                p.created_at_ms as i64,
                p.completed_at_ms.map(|v| v as i64),
                p.rssi_dbm,
                p.snr_db,
            ])?;
        }

        Ok(())
    }
}
