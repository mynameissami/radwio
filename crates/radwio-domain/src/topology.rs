use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::error::DomainError;
use crate::node::{Node, NodeId, NodeRole, NodeStatus};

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
    #[serde(default)]
    pub is_mesh: bool,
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
            is_mesh: false,
        }
    }

    /// Creates a standard default Star Network with 1 Coordinator/Gateway and 4 End Nodes.
    pub fn create_default_star() -> Self {
        let coord_id = NodeId(1);
        let mut nodes = BTreeMap::new();

        nodes.insert(
            coord_id,
            Node::new_gateway(1, "Gateway-Alpha", (350.0, 250.0)),
        );

        let angles = [0.0f32, 90.0, 180.0, 270.0];
        let radius = 170.0f32;
        let center = (350.0f32, 250.0f32);

        for (i, angle_deg) in angles.iter().enumerate() {
            let id = (i + 2) as u32;
            let rad = angle_deg.to_radians();
            let x = center.0 + radius * rad.cos();
            let y = center.1 + radius * rad.sin();
            let mut node = Node::new_end_node(id, format!("Node-{:02}", id), (x, y));
            node.tx_interval_secs = 4.0 + (i as f64) * 1.5;
            node.tx_jitter_secs = 0.5;
            node.packet_loss_rate = 0.05 + (i as f64) * 0.02;
            nodes.insert(node.id, node);
        }

        let mut topology = Self {
            coordinator_id: coord_id,
            nodes,
            links: Vec::new(),
            is_mesh: false,
        };
        topology.rebuild_links();
        topology
    }

    /// Creates a multi-hop Mesh topology (1 Gateway, 2 Relays, 4 outer End Nodes).
    pub fn create_default_mesh() -> Self {
        let coord_id = NodeId(1);
        let mut nodes = BTreeMap::new();
        nodes.insert(
            coord_id,
            Node::new_gateway(1, "Gateway-Alpha", (350.0, 250.0)),
        );

        // Two intermediate relay nodes left and right of Gateway
        nodes.insert(NodeId(2), Node::new_relay(2, "Relay-West", (220.0, 250.0)));
        nodes.insert(NodeId(3), Node::new_relay(3, "Relay-East", (480.0, 250.0)));

        // Four outer end nodes reachable primarily through Relay-West / Relay-East
        let specs = [
            (4, "Node-04", (110.0, 160.0), 4.5),
            (5, "Node-05", (110.0, 340.0), 6.0),
            (6, "Node-06", (590.0, 160.0), 5.2),
            (7, "Node-07", (590.0, 340.0), 6.8),
        ];
        for (id, name, pos, interval) in specs {
            let mut n = Node::new_end_node(id, name, pos);
            n.tx_interval_secs = interval;
            n.tx_jitter_secs = 0.4;
            n.packet_loss_rate = 0.04;
            nodes.insert(n.id, n);
        }

        let mut topo = Self {
            coordinator_id: coord_id,
            nodes,
            links: Vec::new(),
            is_mesh: true,
        };
        topo.rebuild_links();
        topo
    }

    pub fn rebuild_links(&mut self) {
        self.links.clear();
        if !self.is_mesh {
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
            return;
        }

        // Deterministic distance-based bidirectional mesh links within RF neighborhood radius
        let mesh_range_px = 195.0_f32;
        let ids: Vec<NodeId> = self.nodes.keys().copied().collect();
        for (i, &a) in ids.iter().enumerate() {
            for &b in ids.iter().skip(i + 1) {
                let pa = self.nodes[&a].position;
                let pb = self.nodes[&b].position;
                let dist = ((pa.0 - pb.0).powi(2) + (pa.1 - pb.1).powi(2)).sqrt();
                if dist <= mesh_range_px {
                    let quality = (100.0 - (dist / mesh_range_px) * 30.0).clamp(40.0, 99.0) as u8;
                    self.links.push(NetworkLink {
                        source: a,
                        destination: b,
                        link_quality_percent: quality,
                        active: true,
                    });
                    self.links.push(NetworkLink {
                        source: b,
                        destination: a,
                        link_quality_percent: quality,
                        active: true,
                    });
                }
            }
        }
    }

    /// Computes deterministic next hop toward `coordinator_id` using BFS over active nodes/links.
    pub fn next_hop_toward_gateway(&self, from_id: NodeId) -> Option<NodeId> {
        if from_id == self.coordinator_id {
            return None;
        }
        if !self.is_mesh {
            return Some(self.coordinator_id);
        }

        let gw = self.nodes.get(&self.coordinator_id)?;
        if gw.status != NodeStatus::Active {
            return None;
        }

        // Reverse BFS starting from coordinator_id over active links & active nodes
        let mut parent_toward_gw: BTreeMap<NodeId, NodeId> = BTreeMap::new();
        let mut visited: BTreeSet<NodeId> = BTreeSet::new();
        let mut queue = VecDeque::new();

        visited.insert(self.coordinator_id);
        queue.push_back(self.coordinator_id);

        while let Some(curr) = queue.pop_front() {
            if curr == from_id {
                return parent_toward_gw.get(&from_id).copied();
            }
            for link in &self.links {
                if !link.active {
                    continue;
                }
                let neighbor = if link.destination == curr {
                    link.source
                } else if link.source == curr {
                    link.destination
                } else {
                    continue;
                };
                if visited.contains(&neighbor) {
                    continue;
                }
                let is_active = self
                    .nodes
                    .get(&neighbor)
                    .is_some_and(|n| n.status == NodeStatus::Active);
                if !is_active {
                    continue;
                }
                visited.insert(neighbor);
                parent_toward_gw.insert(neighbor, curr);
                queue.push_back(neighbor);
            }
        }

        None
    }

    pub fn add_node(&mut self, node: Node) -> Result<(), DomainError> {
        if self.nodes.contains_key(&node.id) {
            return Err(DomainError::DuplicateNodeId(node.id.0));
        }
        let id = node.id;
        self.nodes.insert(id, node);
        self.rebuild_links();
        Ok(())
    }

    pub fn remove_node(&mut self, node_id: NodeId) -> Result<(), DomainError> {
        if node_id == self.coordinator_id {
            return Err(DomainError::ValidationError(
                "Cannot remove the star network coordinator node".to_string(),
            ));
        }
        self.nodes.remove(&node_id);
        self.rebuild_links();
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
