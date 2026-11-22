pub mod channel;
pub mod engine;
pub mod scheduler;
pub mod virtual_time;

pub mod prelude {
    pub use crate::channel::ChannelModel;
    pub use crate::engine::SimulationEngine;
    pub use crate::scheduler::{EventScheduler, ScheduledAction, ScheduledItem};
    pub use crate::virtual_time::VirtualTime;
}

#[cfg(test)]
mod tests {
    use super::prelude::*;
    use lorascope_domain::prelude::*;

    #[test]
    fn test_deterministic_reproducibility() {
        let seed = 424242;
        let mut sim1 = SimulationEngine::new(NetworkTopology::create_default_star(), seed);
        let mut sim2 = SimulationEngine::new(NetworkTopology::create_default_star(), seed);

        // Run both for 30,000 ms (30 virtual seconds)
        let events1 = sim1.step_until(30_000);
        let events2 = sim2.step_until(30_000);

        assert!(!events1.is_empty(), "Should generate simulation events");
        assert_eq!(
            events1.len(),
            events2.len(),
            "Event count must match under identical seeds"
        );

        for (e1, e2) in events1.iter().zip(events2.iter()) {
            assert_eq!(
                e1.timestamp_ms(),
                e2.timestamp_ms(),
                "Timestamps must be identical"
            );
            assert_eq!(
                e1.event_type_name(),
                e2.event_type_name(),
                "Event types must match"
            );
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
            assert_eq!(
                packet.status,
                PacketStatus::Delivered,
                "Packet should be delivered when loss rate is 0.0"
            );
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
            assert_eq!(
                packet.status,
                PacketStatus::Lost,
                "Packet should be lost when loss rate is 1.0"
            );
        }
    }
}
