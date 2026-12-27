pub mod error;
pub mod event;
pub mod experiment;
pub mod node;
pub mod packet;
pub mod radio;
pub mod topology;
pub mod wire;

pub mod prelude {
    pub use crate::error::DomainError;
    pub use crate::event::{SimulationEvent, SimulationEventRecord};
    pub use crate::experiment::{DataSource, Experiment};
    pub use crate::node::{
        DeploymentEnvironment, HardwareNodeBinding, LineOfSight, Node, NodeId, NodeRole,
        NodeStatus, PhysicalDeployment,
    };
    pub use crate::packet::{Packet, PacketHeader, PacketId, PacketStatus};
    pub use crate::radio::{
        Bandwidth, CodingRate, RadioConfiguration, RegionalBand, SpreadingFactor,
    };
    pub use crate::topology::{
        LinkDirection, LinkId, LinkQualityMetric, LinkRelationship, NetworkLink, NetworkTopology,
        RegisteredHardwareDevice, SavedTopologyLayout, TopologyLayoutPreset, TopologyVisualConfig,
    };
    pub use crate::wire::{crc16_ccitt, WireFlags, WireFrame};
}
