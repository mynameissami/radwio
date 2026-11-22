pub mod database;
pub mod migrations;
pub mod repository;

pub mod prelude {
    pub use crate::database::{DatabaseManager, StorageError};
    pub use crate::repository::ExperimentRepository;
}

#[cfg(test)]
mod tests {
    use super::prelude::*;
    use lorascope_domain::prelude::*;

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
    }
}
