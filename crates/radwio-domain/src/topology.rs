use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use uuid::Uuid;

use crate::error::DomainError;
use crate::node::{Node, NodeId, NodeRole, NodeStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LinkId {
    pub source: NodeId,
    pub destination: NodeId,
}

impl LinkId {
    pub const fn new(source: NodeId, destination: NodeId) -> Self {
        Self {
            source,
            destination,
        }
    }

    pub const fn reversed(self) -> Self {
        Self {
            source: self.destination,
            destination: self.source,
        }
    }
}

impl fmt::Display for LinkId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} -> {}", self.source, self.destination)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LinkRelationship {
    #[default]
    Simulated,
    Configured,
    Observed,
}

impl LinkRelationship {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Simulated => "Simulated",
            Self::Configured => "Configured",
            Self::Observed => "Observed RF",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LinkDirection {
    #[default]
    Unidirectional,
    Bidirectional,
}

impl LinkDirection {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Unidirectional => "Unidirectional",
            Self::Bidirectional => "Bidirectional",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LinkQualityMetric {
    #[default]
    Pdr,
    Rssi,
    Snr,
    PacketLoss,
}

impl LinkQualityMetric {
    pub fn all() -> &'static [Self] {
        &[Self::Pdr, Self::Rssi, Self::Snr, Self::PacketLoss]
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Pdr => "PDR",
            Self::Rssi => "RSSI",
            Self::Snr => "SNR",
            Self::PacketLoss => "Loss",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TopologyLayoutPreset {
    Star,
    Circular,
    ForceDirected,
}

impl TopologyLayoutPreset {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Star => "Star",
            Self::Circular => "Circular",
            Self::ForceDirected => "Force-Directed",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TopologyVisualConfig {
    pub show_grid: bool,
    pub snap_to_grid: bool,
    pub grid_spacing_px: f32,
    pub show_range_rings: bool,
    pub show_link_quality: bool,
    pub show_packet_animation: bool,
    pub quality_metric: LinkQualityMetric,
    pub show_deployment_view: bool,
}

impl Default for TopologyVisualConfig {
    fn default() -> Self {
        Self {
            show_grid: true,
            snap_to_grid: false,
            grid_spacing_px: 32.0,
            show_range_rings: true,
            show_link_quality: true,
            show_packet_animation: true,
            quality_metric: LinkQualityMetric::Pdr,
            show_deployment_view: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetworkLink {
    pub source: NodeId,
    pub destination: NodeId,
    pub link_quality_percent: u8,
    pub active: bool,
    #[serde(default)]
    pub direction: LinkDirection,
    #[serde(default)]
    pub relationship: LinkRelationship,
}

impl NetworkLink {
    pub fn id(&self) -> LinkId {
        LinkId::new(self.source, self.destination)
    }
}

fn default_topology_name() -> String {
    "Default Topology".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetworkTopology {
    #[serde(default = "Uuid::new_v4")]
    pub id: Uuid,
    #[serde(default = "default_topology_name")]
    pub name: String,
    pub coordinator_id: NodeId,
    pub nodes: BTreeMap<NodeId, Node>,
    pub links: Vec<NetworkLink>,
    #[serde(default)]
    pub is_mesh: bool,
    #[serde(default)]
    pub manual_positions: BTreeMap<NodeId, (f32, f32)>,
    #[serde(default)]
    pub visual_config: TopologyVisualConfig,
}

impl Default for NetworkTopology {
    fn default() -> Self {
        Self::create_default_star()
    }
}

impl NetworkTopology {
    pub fn new(coordinator_id: NodeId) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: default_topology_name(),
            coordinator_id,
            nodes: BTreeMap::new(),
            links: Vec::new(),
            is_mesh: false,
            manual_positions: BTreeMap::new(),
            visual_config: TopologyVisualConfig::default(),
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
            id: Uuid::new_v4(),
            name: "Star Network".to_string(),
            coordinator_id: coord_id,
            nodes,
            links: Vec::new(),
            is_mesh: false,
            manual_positions: BTreeMap::new(),
            visual_config: TopologyVisualConfig::default(),
        };
        topology.rebuild_links();
        topology.snapshot_manual_positions();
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
            id: Uuid::new_v4(),
            name: "Multi-Hop Mesh".to_string(),
            coordinator_id: coord_id,
            nodes,
            links: Vec::new(),
            is_mesh: true,
            manual_positions: BTreeMap::new(),
            visual_config: TopologyVisualConfig::default(),
        };
        topo.rebuild_links();
        topo.snapshot_manual_positions();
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
                        direction: LinkDirection::Bidirectional,
                        relationship: LinkRelationship::Simulated,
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
                        direction: LinkDirection::Bidirectional,
                        relationship: LinkRelationship::Simulated,
                    });
                    self.links.push(NetworkLink {
                        source: b,
                        destination: a,
                        link_quality_percent: quality,
                        active: true,
                        direction: LinkDirection::Bidirectional,
                        relationship: LinkRelationship::Simulated,
                    });
                }
            }
        }
    }

    pub fn add_configured_link(
        &mut self,
        source: NodeId,
        destination: NodeId,
        direction: LinkDirection,
        relationship: LinkRelationship,
    ) {
        if source == destination {
            return;
        }
        if !self
            .links
            .iter()
            .any(|l| l.source == source && l.destination == destination)
        {
            self.links.push(NetworkLink {
                source,
                destination,
                link_quality_percent: 0,
                active: true,
                direction,
                relationship,
            });
        }
        if direction == LinkDirection::Bidirectional
            && !self
                .links
                .iter()
                .any(|l| l.source == destination && l.destination == source)
        {
            self.links.push(NetworkLink {
                source: destination,
                destination: source,
                link_quality_percent: 0,
                active: true,
                direction,
                relationship,
            });
        }
    }

    pub fn remove_link(&mut self, link_id: LinkId) {
        self.links.retain(|l| l.id() != link_id);
    }

    pub fn get_link(&self, link_id: LinkId) -> Option<&NetworkLink> {
        self.links.iter().find(|l| l.id() == link_id)
    }

    pub fn snapshot_manual_positions(&mut self) {
        self.manual_positions.clear();
        for (&id, node) in &self.nodes {
            self.manual_positions.insert(id, node.position);
        }
    }

    pub fn restore_manual_positions(&mut self) -> bool {
        if self.manual_positions.is_empty() {
            return false;
        }
        let mut restored = false;
        for (&id, node) in &mut self.nodes {
            if let Some(&pos) = self.manual_positions.get(&id) {
                node.position = pos;
                restored = true;
            }
        }
        if restored && self.is_mesh {
            self.rebuild_links();
        }
        restored
    }

    /// Applies an automatic graph layout in 2D canvas world coordinates without touching
    /// physical deployment metadata. Snapshots existing positions first if no manual snapshot exists.
    pub fn apply_auto_layout(&mut self, preset: TopologyLayoutPreset) {
        if self.nodes.is_empty() {
            return;
        }
        if self.manual_positions.is_empty() {
            self.snapshot_manual_positions();
        }

        let center = self
            .coordinator()
            .map(|c| c.position)
            .unwrap_or((350.0, 250.0));

        match preset {
            TopologyLayoutPreset::Star => {
                if let Some(gw) = self.nodes.get_mut(&self.coordinator_id) {
                    gw.position = center;
                }
                let relays: Vec<NodeId> = self
                    .nodes
                    .iter()
                    .filter(|(id, n)| **id != self.coordinator_id && n.role == NodeRole::Relay)
                    .map(|(id, _)| *id)
                    .collect();
                let others: Vec<NodeId> = self
                    .nodes
                    .iter()
                    .filter(|(id, n)| **id != self.coordinator_id && n.role != NodeRole::Relay)
                    .map(|(id, _)| *id)
                    .collect();

                for (i, id) in relays.iter().enumerate() {
                    let angle = (i as f32 / relays.len().max(1) as f32) * std::f32::consts::TAU;
                    if let Some(n) = self.nodes.get_mut(id) {
                        n.position = (
                            center.0 + 110.0 * angle.cos(),
                            center.1 + 110.0 * angle.sin(),
                        );
                    }
                }
                let outer_r = if relays.is_empty() { 175.0 } else { 225.0 };
                for (i, id) in others.iter().enumerate() {
                    let angle = (i as f32 / others.len().max(1) as f32) * std::f32::consts::TAU;
                    if let Some(n) = self.nodes.get_mut(id) {
                        n.position = (
                            center.0 + outer_r * angle.cos(),
                            center.1 + outer_r * angle.sin(),
                        );
                    }
                }
            }
            TopologyLayoutPreset::Circular => {
                let ids: Vec<NodeId> = self.nodes.keys().copied().collect();
                let n_count = ids.len();
                let radius = (120.0 + (n_count as f32) * 14.0).min(280.0);
                for (i, id) in ids.iter().enumerate() {
                    let angle = (i as f32 / n_count.max(1) as f32) * std::f32::consts::TAU;
                    if let Some(n) = self.nodes.get_mut(id) {
                        n.position = (
                            center.0 + radius * angle.cos(),
                            center.1 + radius * angle.sin(),
                        );
                    }
                }
            }
            TopologyLayoutPreset::ForceDirected => {
                // Deterministic Fruchterman-Reingold-inspired pass seeded from current layout
                let ids: Vec<NodeId> = self.nodes.keys().copied().collect();
                let n_count = ids.len();
                if n_count <= 1 {
                    return;
                }
                // Spread coincident nodes slightly before relaxing
                for (idx, &id) in ids.iter().enumerate() {
                    if let Some(n) = self.nodes.get_mut(&id) {
                        if (n.position.0 - center.0).abs() < 1.0
                            && (n.position.1 - center.1).abs() < 1.0
                            && id != self.coordinator_id
                        {
                            let a = (idx as f32) * 1.1;
                            n.position = (center.0 + 80.0 * a.cos(), center.1 + 80.0 * a.sin());
                        }
                    }
                }

                let ideal_k = 135.0_f32;
                let mut pos_map: BTreeMap<NodeId, (f32, f32)> =
                    self.nodes.iter().map(|(&id, n)| (id, n.position)).collect();

                for iter in 0..48 {
                    let step_cap = 28.0 * (1.0 - (iter as f32 / 56.0)).max(0.1);
                    let mut disp: BTreeMap<NodeId, (f32, f32)> =
                        ids.iter().map(|&id| (id, (0.0, 0.0))).collect();

                    // Repulsion between all node pairs
                    for i in 0..n_count {
                        for j in (i + 1)..n_count {
                            let a = ids[i];
                            let b = ids[j];
                            let pa = pos_map[&a];
                            let pb = pos_map[&b];
                            let dx = pa.0 - pb.0;
                            let dy = pa.1 - pb.1;
                            let dist = (dx * dx + dy * dy).sqrt().max(12.0);
                            let force = (ideal_k * ideal_k) / dist;
                            let ux = dx / dist;
                            let uy = dy / dist;
                            disp.get_mut(&a).unwrap().0 += ux * force;
                            disp.get_mut(&a).unwrap().1 += uy * force;
                            disp.get_mut(&b).unwrap().0 -= ux * force;
                            disp.get_mut(&b).unwrap().1 -= uy * force;
                        }
                    }

                    // Attraction along existing links
                    for link in &self.links {
                        if let (Some(&pa), Some(&pb)) =
                            (pos_map.get(&link.source), pos_map.get(&link.destination))
                        {
                            let dx = pa.0 - pb.0;
                            let dy = pa.1 - pb.1;
                            let dist = (dx * dx + dy * dy).sqrt().max(1.0);
                            let force = (dist * dist) / (ideal_k * 2.0);
                            let ux = dx / dist;
                            let uy = dy / dist;
                            disp.get_mut(&link.source).unwrap().0 -= ux * force;
                            disp.get_mut(&link.source).unwrap().1 -= uy * force;
                            disp.get_mut(&link.destination).unwrap().0 += ux * force;
                            disp.get_mut(&link.destination).unwrap().1 += uy * force;
                        }
                    }

                    // Apply clamped displacement (keep coordinator anchored)
                    for &id in &ids {
                        if id == self.coordinator_id {
                            continue;
                        }
                        let (dx, dy) = disp[&id];
                        let mag = (dx * dx + dy * dy).sqrt();
                        if mag > 0.001 {
                            let scale = mag.min(step_cap) / mag;
                            let p = pos_map.get_mut(&id).unwrap();
                            p.0 = (p.0 + dx * scale).clamp(center.0 - 420.0, center.0 + 420.0);
                            p.1 = (p.1 + dy * scale).clamp(center.1 - 320.0, center.1 + 320.0);
                        }
                    }
                }

                for (id, pos) in pos_map {
                    if let Some(n) = self.nodes.get_mut(&id) {
                        n.position = pos;
                    }
                }
            }
        }

        if self.is_mesh {
            self.rebuild_links();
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
        self.manual_positions.insert(id, node.position);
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
        self.manual_positions.remove(&node_id);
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

/// Persisted named topology layout (independent from running hardware state).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedTopologyLayout {
    pub id: Uuid,
    pub name: String,
    pub topology_type: String,
    pub topology: NetworkTopology,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Persistent physical hardware device record, separate from transient canvas node layout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisteredHardwareDevice {
    pub id: Uuid,
    pub port_path: String,
    pub label: String,
    pub logical_role: NodeRole,
    pub notes: String,
    pub firmware: Option<String>,
    pub dev_addr: Option<String>,
    pub dev_eui: Option<String>,
    pub supports_raw_lora: Option<bool>,
    pub supports_lorawan: Option<bool>,
    pub in_topology: bool,
    pub assigned_node_id: Option<NodeId>,
    pub created_at: DateTime<Utc>,
    pub last_seen_at: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_auto_layout_presets_and_manual_restore() {
        let mut topo = NetworkTopology::create_default_star();
        let orig = topo.nodes.get(&NodeId(2)).unwrap().position;

        topo.apply_auto_layout(TopologyLayoutPreset::Circular);
        let after_circ = topo.nodes.get(&NodeId(2)).unwrap().position;
        assert_ne!(orig, after_circ);

        topo.apply_auto_layout(TopologyLayoutPreset::ForceDirected);
        assert!(topo.restore_manual_positions());
        let restored = topo.nodes.get(&NodeId(2)).unwrap().position;
        assert!((restored.0 - orig.0).abs() < 0.01 && (restored.1 - orig.1).abs() < 0.01);
    }

    #[test]
    fn test_physical_deployment_distance_does_not_use_canvas_coords() {
        use crate::node::PhysicalDeployment;
        let a = PhysicalDeployment {
            coordinates_m: Some((0.0, 0.0)),
            height_m: Some(1.5),
            ..Default::default()
        };
        let b = PhysicalDeployment {
            coordinates_m: Some((30.0, 40.0)),
            height_m: Some(1.5),
            ..Default::default()
        };
        let d = a.physical_distance_m(&b).expect("distance computed");
        assert!((d - 50.0).abs() < 1e-6);
    }
}
