use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::error::DomainError;
use crate::node::{Node, NodeId, NodeRole};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetworkLink {
    pub source: NodeId,
    pub destination: NodeId,
    pub link_quality_percent: u8,
    pub active: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetworkTopology {
    pub coordinator_id: NodeId,
    pub nodes: BTreeMap<NodeId, Node>,
    pub links: Vec<NetworkLink>,
}

impl Default for NetworkTopology {
    fn default() -> Self {
        Self::create_default_star()
    }
}

impl NetworkTopology {
    pub fn new(coordinator_id: NodeId) -> Self {
        Self {
            coordinator_id,
            nodes: BTreeMap::new(),
            links: Vec::new(),
        }
    }

    /// Creates a standard default Star Network with 1 Coordinator/Gateway and 4 End Nodes.
    pub fn create_default_star() -> Self {
        let coord_id = NodeId(1);
        let mut nodes = BTreeMap::new();

        // Gateway at center
        nodes.insert(
            coord_id,
            Node::new_gateway(1, "Gateway-Alpha", (350.0, 250.0)),
        );

        // 4 End Nodes in circular orbit around the gateway
        let angles = [0.0f32, 90.0, 180.0, 270.0];
        let radius = 170.0f32;
        let center = (350.0f32, 250.0f32);

        for (i, angle_deg) in angles.iter().enumerate() {
            let id = (i + 2) as u32;
            let rad = angle_deg.to_radians();
            let x = center.0 + radius * rad.cos();
            let y = center.1 + radius * rad.sin();
            let mut node = Node::new_end_node(id, format!("Node-{:02}", id), (x, y));
            // Slight variation in transmission interval and loss rate for realistic behavior
            node.tx_interval_secs = 4.0 + (i as f64) * 1.5;
            node.tx_jitter_secs = 0.5;
            node.packet_loss_rate = 0.05 + (i as f64) * 0.02;
            nodes.insert(node.id, node);
        }

        let mut topology = Self {
            coordinator_id: coord_id,
            nodes,
            links: Vec::new(),
        };
        topology.rebuild_links();
        topology
    }

    pub fn rebuild_links(&mut self) {
        self.links.clear();
        for &node_id in self.nodes.keys() {
            if node_id != self.coordinator_id {
                self.links.push(NetworkLink {
                    source: node_id,
                    destination: self.coordinator_id,
                    link_quality_percent: 95,
                    active: true,
                });
            }
        }
    }

    pub fn add_node(&mut self, node: Node) -> Result<(), DomainError> {
        if self.nodes.contains_key(&node.id) {
            return Err(DomainError::DuplicateNodeId(node.id.0));
        }
        let id = node.id;
        self.nodes.insert(id, node);
        if id != self.coordinator_id {
            self.links.push(NetworkLink {
                source: id,
                destination: self.coordinator_id,
                link_quality_percent: 95,
                active: true,
            });
        }
        Ok(())
    }

    pub fn remove_node(&mut self, node_id: NodeId) -> Result<(), DomainError> {
        if node_id == self.coordinator_id {
            return Err(DomainError::ValidationError(
                "Cannot remove the star network coordinator node".to_string(),
            ));
        }
        self.nodes.remove(&node_id);
        self.links
            .retain(|l| l.source != node_id && l.destination != node_id);
        Ok(())
    }

    pub fn coordinator(&self) -> Option<&Node> {
        self.nodes.get(&self.coordinator_id)
    }

    pub fn get_node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(&id)
    }

    pub fn get_node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.nodes.get_mut(&id)
    }

    pub fn end_nodes(&self) -> Vec<&Node> {
        self.nodes
            .values()
            .filter(|n| n.role == NodeRole::EndNode)
            .collect()
    }
}
