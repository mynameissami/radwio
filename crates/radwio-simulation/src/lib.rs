pub mod channel;
pub mod engine;
pub mod scheduler;
pub mod virtual_time;

pub use channel::SimulationConfig;

pub mod prelude {
    pub use crate::channel::{ChannelModel, SimulationConfig};
    pub use crate::engine::SimulationEngine;
    pub use crate::scheduler::{EventScheduler, ScheduledAction, ScheduledItem};
    pub use crate::virtual_time::VirtualTime;
}

#[cfg(test)]
mod tests {
    use super::prelude::*;
    use radwio_domain::prelude::*;

    #[test]
    fn test_deterministic_reproducibility() {
        let seed = 424242;
        let mut sim1 = SimulationEngine::new(NetworkTopology::create_default_star(), seed);
        let mut sim2 = SimulationEngine::new(NetworkTopology::create_default_star(), seed);

        let events1 = sim1.step_until(30_000);
        let events2 = sim2.step_until(30_000);

        assert!(!events1.is_empty(), "Should generate simulation events");
        assert_eq!(events1.len(), events2.len());

        for (e1, e2) in events1.iter().zip(events2.iter()) {
            assert_eq!(e1.timestamp_ms(), e2.timestamp_ms());
            assert_eq!(e1.event_type_name(), e2.event_type_name());
        }

        assert_eq!(sim1.packet_history.len(), sim2.packet_history.len());
        for (p1, p2) in sim1.packet_history.iter().zip(sim2.packet_history.iter()) {
            assert_eq!(p1.status, p2.status);
            assert_eq!(p1.header.source_id, p2.header.source_id);
            assert_eq!(p1.header.sequence_number, p2.header.sequence_number);
        }
    }

    #[test]
    fn test_zero_loss_delivers_all_packets() {
        let mut topology = NetworkTopology::create_default_star();
        for node in topology.nodes.values_mut() {
            node.packet_loss_rate = 0.0;
        }

        let mut sim = SimulationEngine::new(topology, 9999);
        sim.step_until(25_000);

        assert!(!sim.packet_history.is_empty());
        for packet in &sim.packet_history {
            assert_eq!(packet.status, PacketStatus::Delivered);
        }
    }

    #[test]
    fn test_hundred_percent_loss_drops_all() {
        let mut topology = NetworkTopology::create_default_star();
        for node in topology.nodes.values_mut() {
            node.packet_loss_rate = 1.0;
        }

        let mut sim = SimulationEngine::new(topology, 9999);
        sim.step_until(25_000);

        assert!(!sim.packet_history.is_empty());
        for packet in &sim.packet_history {
            assert_eq!(packet.status, PacketStatus::Lost);
        }
    }

    #[test]
    fn test_co_sf_collision_without_capture_drops_overlapping() {
        let mut topology = NetworkTopology::create_default_star();
        for node in topology.nodes.values_mut() {
            node.packet_loss_rate = 0.0;
        }
        let mut sim = SimulationEngine::new(topology, 100);
        sim.config.collision_modeling = true;
        sim.config.capture_effect = false;

        // Launch two immediate transmissions on same SF12 at same instant
        sim.trigger_immediate_transmission(NodeId(2), "PKT_A");
        sim.trigger_immediate_transmission(NodeId(3), "PKT_B");
        sim.step_until(5_000);

        let collided = sim
            .packet_history
            .iter()
            .filter(|p| p.status == PacketStatus::Collided)
            .count();
        assert_eq!(
            collided, 2,
            "Both equal-priority co-SF packets must collide"
        );
    }

    #[test]
    fn test_ack_timeout_triggers_retransmission() {
        let mut topology = NetworkTopology::create_default_star();
        for node in topology.nodes.values_mut() {
            node.packet_loss_rate = 1.0;
        }
        let mut sim = SimulationEngine::new(topology, 777);
        sim.config.acks_enabled = true;
        sim.config.max_retries = 2;
        sim.config.ack_timeout_ms = 500;

        sim.trigger_immediate_transmission(NodeId(2), "CONFIRMED_MSG");
        sim.step_until(10_000);

        let retried = sim
            .packet_history
            .iter()
            .filter(|p| p.header.source_id == NodeId(2) && p.header.sequence_number == 1)
            .count();
        assert_eq!(
            retried, 3,
            "1 initial transmission + 2 retries should execute for sequence #1"
        );
    }

    #[test]
    fn test_mesh_multi_hop_forwarding_and_partition_loss() {
        let mut mesh = NetworkTopology::create_default_mesh();
        for node in mesh.nodes.values_mut() {
            node.packet_loss_rate = 0.0;
        }
        let mut sim = SimulationEngine::new(mesh, 42);
        sim.config.mesh_routing_enabled = true;
        sim.config.max_hops = 4;

        // Node-04 -> Relay-West -> Gateway-Alpha
        sim.trigger_immediate_transmission(NodeId(4), "MESH_PING");
        sim.step_until(8_000);

        let forwarded = sim
            .event_history
            .iter()
            .any(|e| matches!(e.event, SimulationEvent::PacketForwarded { .. }));
        assert!(forwarded, "Mesh packet must forward through relay");

        let delivered_at_gw = sim.packet_history.iter().any(|p| {
            p.status == PacketStatus::Delivered
                && p.header.destination_id == NodeId(1)
                && p.hop_count >= 2
        });
        assert!(delivered_at_gw, "Multi-hop packet must reach Gateway");

        // Now take Relay-West offline -> verify partitioned loss
        sim.topology.get_node_mut(NodeId(2)).unwrap().status = NodeStatus::Offline;
        sim.trigger_immediate_transmission(NodeId(4), "MESH_PARTITIONED");
        sim.step_until(10_000);
        let lost = sim.packet_history.iter().any(|p| {
            p.status == PacketStatus::Lost
                && p.loss_reason
                    .as_deref()
                    .is_some_and(|r| r.contains("No active route"))
        });
        assert!(lost, "Partitioned end node must report route failure");
    }

    #[test]
    fn test_eu868_duty_cycle_enforcement_blocks_back_to_back_tx() {
        let mut topology = NetworkTopology::create_default_star();
        for node in topology.nodes.values_mut() {
            node.packet_loss_rate = 0.0;
        }
        let mut sim = SimulationEngine::new(topology, 123);
        sim.config.regional_band = RegionalBand::EU868;
        sim.config.enforce_duty_cycle = true;

        // Trigger two immediate transmissions from NodeId(2) at t=0
        sim.trigger_immediate_transmission(NodeId(2), "FIRST_PKT");
        sim.trigger_immediate_transmission(NodeId(2), "SECOND_PKT");
        sim.step_until(5_000);

        let dc_lost = sim.packet_history.iter().any(|p| {
            p.status == PacketStatus::Lost
                && p.loss_reason
                    .as_deref()
                    .is_some_and(|r| r.contains("Duty cycle limit exceeded"))
        });
        assert!(
            dc_lost,
            "Second immediate EU868 packet must be blocked by 1% duty-cycle enforcement"
        );
    }
}
