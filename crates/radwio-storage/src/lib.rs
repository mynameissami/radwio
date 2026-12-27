pub mod database;
pub mod migrations;
pub mod repository;

pub use crate::repository::SavedPowerDataset;

pub mod prelude {
    pub use crate::database::{DatabaseManager, StorageError};
    pub use crate::repository::{ExperimentRepository, SavedPowerDataset};
}

#[cfg(test)]
mod tests {
    use super::prelude::*;
    use radwio_domain::prelude::*;

    #[test]
    fn test_in_memory_db_migrations_and_crud() {
        let db = DatabaseManager::open_in_memory().expect("Should initialize in-memory DB");
        let repo = ExperimentRepository::new(&db);

        let mut exp = Experiment::new("Star Network Test 1", "Testing baseline star sim", 12345);
        exp.total_packets = 50;
        exp.delivered_packets = 47;
        exp.lost_packets = 3;

        repo.save_experiment(&exp)
            .expect("Failed to save experiment");

        let loaded = repo
            .get_experiment(&exp.id)
            .expect("Failed to query experiment")
            .expect("Experiment not found");

        assert_eq!(loaded.name, "Star Network Test 1");
        assert_eq!(loaded.seed, 12345);
        assert_eq!(loaded.delivered_packets, 47);

        // Topology persistence
        let topo = NetworkTopology::create_default_star();
        repo.save_topology(&exp.id, &topo)
            .expect("Failed to save topology");

        let loaded_topo = repo
            .load_latest_topology(&exp.id)
            .expect("Failed to load topology")
            .expect("Topology should exist");

        assert_eq!(loaded_topo.coordinator_id, topo.coordinator_id);
        assert_eq!(loaded_topo.nodes.len(), topo.nodes.len());

        // Packet persistence & reload
        let cfg = RadioConfiguration::default();
        let mut p1 = Packet::new(
            NodeId(2),
            NodeId(1),
            1,
            "DATA:temp=24.1",
            &cfg,
            100,
            DataSource::Simulation,
        );
        p1.status = PacketStatus::Delivered;
        p1.completed_at_ms = Some(140);
        p1.rssi_dbm = Some(-88.0);
        p1.snr_db = Some(7.5);

        let mut p2 = Packet::new(
            NodeId(2),
            NodeId(1),
            2,
            "DATA:temp=25.0",
            &cfg,
            200,
            DataSource::Hardware,
        );
        p2.status = PacketStatus::Delivered;
        p2.completed_at_ms = Some(260);
        p2.rssi_dbm = Some(-101.0);
        p2.snr_db = Some(3.5);

        repo.save_packets(&exp.id, &[p1.clone(), p2.clone()])
            .expect("Failed to save packets");

        let loaded_packets = repo.load_packets(&exp.id).expect("Failed to load packets");
        assert_eq!(loaded_packets.len(), 2);
        assert_eq!(loaded_packets[0].payload_preview, "DATA:temp=24.1");
        // Provenance must survive the database round-trip and stay separated.
        assert_eq!(loaded_packets[0].source, DataSource::Simulation);
        assert_eq!(loaded_packets[1].source, DataSource::Hardware);

        // Update experiment notes
        repo.update_experiment_notes(&exp.id, "Lab bench verified @ AS923")
            .expect("Notes update should succeed");
        let refreshed = repo
            .get_experiment(&exp.id)
            .expect("Query succeeds")
            .expect("Experiment exists");
        assert_eq!(refreshed.notes, "Lab bench verified @ AS923");

        // Named topology layouts CRUD
        let layout = SavedTopologyLayout {
            id: uuid::Uuid::new_v4(),
            name: "Campus Rooftop Mesh".to_string(),
            topology_type: "Mesh".to_string(),
            topology: NetworkTopology::create_default_mesh(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        repo.save_topology_layout(&layout)
            .expect("Failed to save topology layout");
        let layouts = repo
            .list_topology_layouts()
            .expect("Failed to list topology layouts");
        assert_eq!(layouts.len(), 1);
        assert_eq!(layouts[0].name, "Campus Rooftop Mesh");
        assert_eq!(layouts[0].topology.nodes.len(), 7);
        repo.delete_topology_layout(&layout.id)
            .expect("Failed to delete topology layout");
        assert!(repo.list_topology_layouts().unwrap().is_empty());

        // Registered hardware device CRUD
        let dev = RegisteredHardwareDevice {
            id: uuid::Uuid::new_v4(),
            port_path: "/dev/ttyUSB0".to_string(),
            label: "Wio-E5 Bench GW".to_string(),
            logical_role: NodeRole::Gateway,
            notes: "Roof antenna feed".to_string(),
            firmware: Some("4.0.11".to_string()),
            dev_addr: Some("26:01:27:85".to_string()),
            dev_eui: None,
            supports_raw_lora: Some(true),
            supports_lorawan: Some(true),
            in_topology: true,
            assigned_node_id: Some(NodeId(1)),
            created_at: chrono::Utc::now(),
            last_seen_at: None,
        };
        repo.save_registered_hardware_device(&dev)
            .expect("save registered device");
        let devs = repo
            .list_registered_hardware_devices()
            .expect("list registered devices");
        assert_eq!(devs.len(), 1);
        assert_eq!(devs[0].label, "Wio-E5 Bench GW");

        // PPK2 Power Dataset CRUD
        let ds_id = uuid::Uuid::new_v4();
        let pds = SavedPowerDataset {
            id: ds_id,
            experiment_id: Some(exp.id),
            name: "tx_burst.csv".to_string(),
            device_name: "Wio-E5 Mini".to_string(),
            supply_voltage_v: 3.3,
            notes: "SF10 14dBm TX burst".to_string(),
            sample_count: 2,
            average_current_ma: 15.0,
            max_current_ma: 28.0,
            min_current_ma: 2.0,
            duration_sec: 1.5,
            total_charge_mah: 0.0062,
            samples_json: "[{\"timestamp_sec\":0.0,\"current_ma\":2.0}]".to_string(),
            saved_at: chrono::Utc::now(),
        };
        repo.save_power_dataset(&pds)
            .expect("Save power dataset must succeed");
        let list = repo
            .list_power_datasets()
            .expect("List power datasets must succeed");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "tx_burst.csv");
        repo.delete_power_dataset(&ds_id)
            .expect("Delete power dataset must succeed");
        assert!(repo.list_power_datasets().unwrap().is_empty());
    }
}
