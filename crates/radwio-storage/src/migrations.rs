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
