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
    pub use crate::node::{Node, NodeId, NodeRole, NodeStatus};
    pub use crate::packet::{Packet, PacketHeader, PacketId, PacketStatus};
    pub use crate::radio::{
        Bandwidth, CodingRate, RadioConfiguration, RegionalBand, SpreadingFactor,
    };
    pub use crate::topology::{NetworkLink, NetworkTopology};
    pub use crate::wire::{crc16_ccitt, WireFlags, WireFrame};
}
