use lorascope_analytics::PacketStats;
use lorascope_domain::prelude::*;
use lorascope_simulation::prelude::*;
use lorascope_storage::prelude::*;

#[test]
fn test_end_to_end_simulation_and_persistence_flow() {
    let seed = 20261123;
    let topology = NetworkTopology::create_default_star();
    let mut engine = SimulationEngine::new(topology, seed);

    // Run simulation for 20,000 ms (20 seconds virtual time)
    let events = engine.step_until(20_000);
    assert!(!events.is_empty(), "Should produce discrete events");

    // Compute analytics
    let stats = PacketStats::compute_from_packets(&engine.packet_history);
    assert!(
        stats.total_transmitted > 0,
        "Packets must have been transmitted"
    );
    assert!(
        stats.delivery_ratio > 0.0,
        "Some packets must have been delivered"
    );
    assert!(stats.total_airtime_ms > 0.0, "Airtime must be non-zero");

    // Initialize in-memory SQLite database
    let db = DatabaseManager::open_in_memory().expect("In-memory DB should initialize");
    let repo = ExperimentRepository::new(&db);

    let mut exp = Experiment::new("Star Topology Integration Test", "E2E automated test", seed);
    exp.total_packets = stats.total_transmitted;
    exp.delivered_packets = stats.total_received;
    exp.lost_packets = stats.total_lost;

    // Persist experiment, topology, and packet logs
    repo.save_experiment(&exp)
        .expect("Failed to save experiment");
    repo.save_topology(&exp.id, &engine.topology)
        .expect("Failed to save topology");
    repo.save_packets(&exp.id, &engine.packet_history)
        .expect("Failed to save packets");

    // Retrieve and verify from SQLite
    let loaded_exp = repo
        .get_experiment(&exp.id)
        .expect("DB query error")
        .expect("Experiment must exist");

    assert_eq!(loaded_exp.id, exp.id);
    assert_eq!(loaded_exp.seed, seed);
    assert_eq!(loaded_exp.total_packets, stats.total_transmitted);
    assert_eq!(loaded_exp.source_type, DataSource::Simulation);

    let loaded_topo = repo
        .load_latest_topology(&exp.id)
        .expect("DB query error")
        .expect("Topology must exist");

    assert_eq!(loaded_topo.coordinator_id, NodeId(1));
    assert_eq!(loaded_topo.nodes.len(), 5);
}
