use chrono::{DateTime, Utc};
use rusqlite::params;
use uuid::Uuid;

use radwio_domain::prelude::*;

use crate::database::{DatabaseManager, StorageError};

#[derive(Debug, Clone)]
pub struct SavedPowerDataset {
    pub id: Uuid,
    pub experiment_id: Option<Uuid>,
    pub name: String,
    pub device_name: String,
    pub supply_voltage_v: f64,
    pub notes: String,
    pub sample_count: usize,
    pub average_current_ma: f64,
    pub max_current_ma: f64,
    pub min_current_ma: f64,
    pub duration_sec: f64,
    pub total_charge_mah: f64,
    pub samples_json: String,
    pub saved_at: DateTime<Utc>,
}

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

            // Legacy rows may predate a provenance label; they were simulation
            // records, so fall back to Simulation only for unknown/absent text.
            let source_type =
                DataSource::from_str_opt(&source_str).unwrap_or(DataSource::Simulation);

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

            // Legacy rows may predate a provenance label; they were simulation
            // records, so fall back to Simulation only for unknown/absent text.
            let source_type =
                DataSource::from_str_opt(&source_str).unwrap_or(DataSource::Simulation);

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
                created_at_ms, completed_at_ms, rssi_dbm, snr_db, source
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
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
                p.source.as_str(),
            ])?;
        }

        Ok(())
    }

    pub fn load_packets(&self, exp_id: &Uuid) -> Result<Vec<Packet>, StorageError> {
        let conn = self.db.connection();
        let id_str = exp_id.to_string();

        let mut stmt = conn.prepare(
            r#"
            SELECT id, source_id, destination_id, sequence_number,
                   spreading_factor, tx_power, airtime_ms, status, payload_preview,
                   created_at_ms, completed_at_ms, rssi_dbm, snr_db, source
            FROM packets WHERE experiment_id = ?1 ORDER BY created_at_ms ASC
            "#,
        )?;

        let rows = stmt.query_map(params![id_str], |row| {
            let id_raw: String = row.get(0)?;
            let parsed_uuid = Uuid::parse_str(&id_raw).unwrap_or_else(|_| Uuid::new_v4());
            let source_id: i64 = row.get(1)?;
            let dest_id: i64 = row.get(2)?;
            let seq: i64 = row.get(3)?;
            let sf_val: i64 = row.get(4)?;
            let tx_power: i64 = row.get(5)?;
            let airtime_ms: f64 = row.get(6)?;
            let status_str: String = row.get(7)?;
            let payload_preview: String = row.get(8)?;
            let created_at_ms: i64 = row.get(9)?;
            let completed_at_ms: Option<i64> = row.get(10)?;
            let rssi_dbm: Option<f64> = row.get(11)?;
            let snr_db: Option<f64> = row.get(12)?;
            let source_str: String = row.get(13)?;

            let sf = match sf_val {
                7 => SpreadingFactor::SF7,
                8 => SpreadingFactor::SF8,
                9 => SpreadingFactor::SF9,
                10 => SpreadingFactor::SF10,
                11 => SpreadingFactor::SF11,
                _ => SpreadingFactor::SF12,
            };
            let status = match status_str.as_str() {
                "Delivered" => PacketStatus::Delivered,
                "Lost" => PacketStatus::Lost,
                "Collided" => PacketStatus::Collided,
                "Transmitting" => PacketStatus::Transmitting,
                _ => PacketStatus::Created,
            };

            Ok(Packet {
                id: PacketId(parsed_uuid),
                header: PacketHeader {
                    source_id: NodeId(source_id.max(0) as u32),
                    destination_id: NodeId(dest_id.max(0) as u32),
                    sequence_number: seq.max(0) as u32,
                    spreading_factor: sf,
                    tx_power_dbm: tx_power as i8,
                    airtime_ms,
                },
                payload: payload_preview.as_bytes().to_vec(),
                payload_preview,
                status,
                created_at_ms: created_at_ms.max(0) as u64,
                transmission_start_ms: Some(created_at_ms.max(0) as u64),
                completed_at_ms: completed_at_ms.map(|v| v.max(0) as u64),
                rssi_dbm: rssi_dbm.map(|v| v as f32),
                snr_db: snr_db.map(|v| v as f32),
                // The migration backfills legacy rows as Simulation; a corrupt
                // or unknown label is likewise treated as legacy simulation
                // rather than silently converted into a measured record.
                source: DataSource::from_str_opt(&source_str).unwrap_or(DataSource::Simulation),
                retry_attempt: 0,
                is_duplicate: false,
                ack_received: false,
                hop_count: 0,
                loss_reason: None,
            })
        })?;

        let mut list = Vec::new();
        for item in rows {
            list.push(item?);
        }
        Ok(list)
    }

    pub fn update_experiment_notes(&self, id: &Uuid, notes: &str) -> Result<(), StorageError> {
        let conn = self.db.connection();
        conn.execute(
            "UPDATE experiments SET notes = ?1, updated_at = ?2 WHERE id = ?3",
            params![notes, Utc::now().to_rfc3339(), id.to_string()],
        )?;
        Ok(())
    }

    pub fn save_power_dataset(&self, ds: &SavedPowerDataset) -> Result<(), StorageError> {
        let conn = self.db.connection();
        conn.execute(
            r#"
            INSERT INTO power_datasets (
                id, experiment_id, name, device_name, supply_voltage_v, notes,
                sample_count, average_current_ma, max_current_ma, min_current_ma,
                duration_sec, total_charge_mah, samples_json, saved_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
            ON CONFLICT(id) DO UPDATE SET
                experiment_id = excluded.experiment_id,
                name = excluded.name,
                device_name = excluded.device_name,
                supply_voltage_v = excluded.supply_voltage_v,
                notes = excluded.notes,
                sample_count = excluded.sample_count,
                average_current_ma = excluded.average_current_ma,
                max_current_ma = excluded.max_current_ma,
                min_current_ma = excluded.min_current_ma,
                duration_sec = excluded.duration_sec,
                total_charge_mah = excluded.total_charge_mah,
                samples_json = excluded.samples_json,
                saved_at = excluded.saved_at;
            "#,
            params![
                ds.id.to_string(),
                ds.experiment_id.map(|u| u.to_string()),
                ds.name,
                ds.device_name,
                ds.supply_voltage_v,
                ds.notes,
                ds.sample_count as i64,
                ds.average_current_ma,
                ds.max_current_ma,
                ds.min_current_ma,
                ds.duration_sec,
                ds.total_charge_mah,
                ds.samples_json,
                ds.saved_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn list_power_datasets(&self) -> Result<Vec<SavedPowerDataset>, StorageError> {
        let conn = self.db.connection();
        let mut stmt = conn.prepare(
            r#"
            SELECT id, experiment_id, name, device_name, supply_voltage_v, notes,
                   sample_count, average_current_ma, max_current_ma, min_current_ma,
                   duration_sec, total_charge_mah, samples_json, saved_at
            FROM power_datasets ORDER BY saved_at DESC
            "#,
        )?;
        let rows = stmt.query_map([], |row| {
            let id_raw: String = row.get(0)?;
            let exp_raw: Option<String> = row.get(1)?;
            let saved_raw: String = row.get(13)?;
            Ok(SavedPowerDataset {
                id: Uuid::parse_str(&id_raw).unwrap_or_else(|_| Uuid::new_v4()),
                experiment_id: exp_raw.and_then(|s| Uuid::parse_str(&s).ok()),
                name: row.get(2)?,
                device_name: row.get(3)?,
                supply_voltage_v: row.get(4)?,
                notes: row.get(5)?,
                sample_count: row.get::<_, i64>(6)?.max(0) as usize,
                average_current_ma: row.get(7)?,
                max_current_ma: row.get(8)?,
                min_current_ma: row.get(9)?,
                duration_sec: row.get(10)?,
                total_charge_mah: row.get(11)?,
                samples_json: row.get(12)?,
                saved_at: DateTime::parse_from_rfc3339(&saved_raw)
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now()),
            })
        })?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item?);
        }
        Ok(out)
    }

    pub fn delete_power_dataset(&self, id: &Uuid) -> Result<(), StorageError> {
        let conn = self.db.connection();
        conn.execute(
            "DELETE FROM power_datasets WHERE id = ?1",
            params![id.to_string()],
        )?;
        Ok(())
    }

    pub fn save_topology_layout(&self, layout: &SavedTopologyLayout) -> Result<(), StorageError> {
        let conn = self.db.connection();
        let topo_json = serde_json::to_string(&layout.topology)?;
        conn.execute(
            r#"
            INSERT INTO topology_layouts (id, name, topology_type, topology_json, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                topology_type = excluded.topology_type,
                topology_json = excluded.topology_json,
                updated_at = excluded.updated_at;
            "#,
            params![
                layout.id.to_string(),
                layout.name,
                layout.topology_type,
                topo_json,
                layout.created_at.to_rfc3339(),
                layout.updated_at.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn list_topology_layouts(&self) -> Result<Vec<SavedTopologyLayout>, StorageError> {
        let conn = self.db.connection();
        let mut stmt = conn.prepare(
            "SELECT id, name, topology_type, topology_json, created_at, updated_at FROM topology_layouts ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let id_raw: String = row.get(0)?;
            let name: String = row.get(1)?;
            let topology_type: String = row.get(2)?;
            let topo_json: String = row.get(3)?;
            let created_raw: String = row.get(4)?;
            let updated_raw: String = row.get(5)?;
            let topology: NetworkTopology = serde_json::from_str(&topo_json)
                .unwrap_or_else(|_| NetworkTopology::create_default_star());
            Ok(SavedTopologyLayout {
                id: Uuid::parse_str(&id_raw).unwrap_or_else(|_| Uuid::new_v4()),
                name,
                topology_type,
                topology,
                created_at: DateTime::parse_from_rfc3339(&created_raw)
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now()),
                updated_at: DateTime::parse_from_rfc3339(&updated_raw)
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now()),
            })
        })?;
        let mut list = Vec::new();
        for item in rows {
            list.push(item?);
        }
        Ok(list)
    }

    pub fn delete_topology_layout(&self, id: &Uuid) -> Result<(), StorageError> {
        let conn = self.db.connection();
        conn.execute(
            "DELETE FROM topology_layouts WHERE id = ?1",
            params![id.to_string()],
        )?;
        Ok(())
    }

    pub fn save_registered_hardware_device(
        &self,
        device: &RegisteredHardwareDevice,
    ) -> Result<(), StorageError> {
        let conn = self.db.connection();
        let json_str = serde_json::to_string(device)?;
        conn.execute(
            r#"
            INSERT INTO registered_hardware_devices (id, port_path, label, record_json, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5)
            ON CONFLICT(id) DO UPDATE SET
                port_path = excluded.port_path,
                label = excluded.label,
                record_json = excluded.record_json,
                updated_at = excluded.updated_at;
            "#,
            params![
                device.id.to_string(),
                device.port_path,
                device.label,
                json_str,
                Utc::now().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn list_registered_hardware_devices(
        &self,
    ) -> Result<Vec<RegisteredHardwareDevice>, StorageError> {
        let conn = self.db.connection();
        let mut stmt = conn.prepare(
            "SELECT record_json FROM registered_hardware_devices ORDER BY updated_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let json_str: String = row.get(0)?;
            Ok(serde_json::from_str::<RegisteredHardwareDevice>(&json_str).ok())
        })?;
        let mut list = Vec::new();
        for item in rows {
            if let Some(dev) = item? {
                list.push(dev);
            }
        }
        Ok(list)
    }

    pub fn delete_registered_hardware_device(&self, id: &Uuid) -> Result<(), StorageError> {
        let conn = self.db.connection();
        conn.execute(
            "DELETE FROM registered_hardware_devices WHERE id = ?1",
            params![id.to_string()],
        )?;
        Ok(())
    }

    pub fn list_experiment_topologies(
        &self,
    ) -> Result<std::collections::HashMap<Uuid, NetworkTopology>, StorageError> {
        let conn = self.db.connection();
        let mut stmt =
            conn.prepare("SELECT experiment_id, topology_json FROM topologies ORDER BY id ASC")?;
        let mut out = std::collections::HashMap::new();
        let rows = stmt.query_map([], |row| {
            let exp_raw: String = row.get(0)?;
            let topo_raw: String = row.get(1)?;
            Ok((exp_raw, topo_raw))
        })?;
        for item in rows {
            let (exp_raw, topo_raw) = item?;
            if let (Ok(id), Ok(topo)) = (
                Uuid::parse_str(&exp_raw),
                serde_json::from_str::<NetworkTopology>(&topo_raw),
            ) {
                out.insert(id, topo);
            }
        }
        Ok(out)
    }
}
