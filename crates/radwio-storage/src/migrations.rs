use crate::database::StorageError;
use rusqlite::Connection;

const MIGRATIONS: &[(&str, &str)] = &[
    (
        "001_initial_schema",
        r#"
        CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS experiments (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            description TEXT NOT NULL,
            source_type TEXT NOT NULL,
            seed INTEGER NOT NULL,
            total_packets INTEGER NOT NULL DEFAULT 0,
            delivered_packets INTEGER NOT NULL DEFAULT 0,
            lost_packets INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            configuration_json TEXT NOT NULL,
            notes TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS packets (
            id TEXT PRIMARY KEY,
            experiment_id TEXT NOT NULL,
            source_id INTEGER NOT NULL,
            destination_id INTEGER NOT NULL,
            sequence_number INTEGER NOT NULL,
            spreading_factor INTEGER NOT NULL,
            tx_power INTEGER NOT NULL,
            airtime_ms REAL NOT NULL,
            status TEXT NOT NULL,
            payload_preview TEXT NOT NULL,
            created_at_ms INTEGER NOT NULL,
            completed_at_ms INTEGER,
            rssi_dbm REAL,
            snr_db REAL,
            FOREIGN KEY(experiment_id) REFERENCES experiments(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS simulation_events (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            experiment_id TEXT NOT NULL,
            seq_id INTEGER NOT NULL,
            event_type TEXT NOT NULL,
            event_json TEXT NOT NULL,
            source_category TEXT NOT NULL,
            timestamp_ms INTEGER NOT NULL,
            recorded_at TEXT NOT NULL,
            FOREIGN KEY(experiment_id) REFERENCES experiments(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS topologies (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            experiment_id TEXT NOT NULL,
            topology_json TEXT NOT NULL,
            saved_at TEXT NOT NULL,
            FOREIGN KEY(experiment_id) REFERENCES experiments(id) ON DELETE CASCADE
        );
        "#,
    ),
    (
        "002_power_datasets",
        r#"
        CREATE TABLE IF NOT EXISTS power_datasets (
            id TEXT PRIMARY KEY,
            experiment_id TEXT,
            name TEXT NOT NULL,
            device_name TEXT NOT NULL,
            supply_voltage_v REAL NOT NULL,
            notes TEXT NOT NULL,
            sample_count INTEGER NOT NULL,
            average_current_ma REAL NOT NULL,
            max_current_ma REAL NOT NULL,
            min_current_ma REAL NOT NULL,
            duration_sec REAL NOT NULL,
            total_charge_mah REAL NOT NULL,
            samples_json TEXT NOT NULL,
            saved_at TEXT NOT NULL
        );
        "#,
    ),
    (
        "003_packet_provenance",
        r#"
        -- Additive: legacy packet rows predate provenance and were always
        -- written from simulation experiments, so 'Simulation' is the honest
        -- default for them. New rows always write an explicit source.
        ALTER TABLE packets ADD COLUMN source TEXT NOT NULL DEFAULT 'Simulation';
        "#,
    ),
    (
        "004_topology_layouts_and_devices",
        r#"
        CREATE TABLE IF NOT EXISTS topology_layouts (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            topology_type TEXT NOT NULL,
            topology_json TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS registered_hardware_devices (
            id TEXT PRIMARY KEY,
            port_path TEXT NOT NULL,
            label TEXT NOT NULL,
            record_json TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        "#,
    ),
];

pub fn run_migrations(conn: &mut Connection) -> Result<(), StorageError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )?;

    for (idx, (name, sql)) in MIGRATIONS.iter().enumerate() {
        let version = (idx + 1) as i64;
        let already_applied: bool = conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = ?1)",
            [version],
            |row| row.get(0),
        )?;

        if !already_applied {
            conn.execute_batch(sql)?;
            conn.execute(
                "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, datetime('now'))",
                (version, name),
            )?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_packet_provenance_migration_is_additive() {
        let mut conn = Connection::open_in_memory().expect("in-memory db");

        // Simulate a database created before 003: apply 001/002 and record them.
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                applied_at TEXT NOT NULL
            );",
        )
        .expect("create migration table");

        for (idx, (name, sql)) in MIGRATIONS.iter().take(2).enumerate() {
            let version = (idx + 1) as i64;
            conn.execute_batch(sql).expect("apply legacy migration");
            conn.execute(
                "INSERT INTO schema_migrations (version, name, applied_at) VALUES (?1, ?2, datetime('now'))",
                (version, *name),
            )
            .expect("record legacy migration");
        }

        // Parent experiment required by the packet foreign key.
        conn.execute(
            "INSERT INTO experiments (
                id, name, description, source_type, seed, created_at, updated_at,
                configuration_json, notes
             ) VALUES (
                'exp', 'legacy', 'legacy', 'Simulation', 1,
                '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z', '{}', ''
             )",
            [],
        )
        .expect("insert legacy experiment");

        // A legacy packet row written before provenance existed.
        conn.execute(
            "INSERT INTO packets (
                id, experiment_id, source_id, destination_id, sequence_number,
                spreading_factor, tx_power, airtime_ms, status, payload_preview, created_at_ms
             ) VALUES ('legacy', 'exp', 2, 1, 1, 12, 14, 100.0, 'Delivered', 'legacy', 100)",
            [],
        )
        .expect("insert legacy packet");

        run_migrations(&mut conn).expect("migration should apply");

        let source: String = conn
            .query_row(
                "SELECT source FROM packets WHERE id = 'legacy'",
                [],
                |row| row.get(0),
            )
            .expect("legacy row must survive migration");
        assert_eq!(source, "Simulation");

        // New rows can store a different provenance value.
        conn.execute(
            "INSERT INTO packets (
                id, experiment_id, source_id, destination_id, sequence_number,
                spreading_factor, tx_power, airtime_ms, status, payload_preview,
                created_at_ms, source
             ) VALUES ('hw', 'exp', 2, 1, 2, 12, 14, 100.0, 'Delivered', 'hw', 200, 'Hardware')",
            [],
        )
        .expect("insert hardware packet");
        let hw_source: String = conn
            .query_row("SELECT source FROM packets WHERE id = 'hw'", [], |row| {
                row.get(0)
            })
            .expect("hardware row readable");
        assert_eq!(hw_source, "Hardware");
    }
}
