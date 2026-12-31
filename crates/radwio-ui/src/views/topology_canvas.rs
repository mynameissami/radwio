use egui::{Pos2, Rect, Vec2};
use radwio_analytics::LinkQualityThresholds;
use radwio_domain::prelude::*;
use uuid::Uuid;

/// Shared coordinate transformation for the Topology Canvas.
/// All world-space elements (gateway, end nodes, relays, links, coverage rings, grid)
/// pass through this single transform so panning, zooming, and dragging stay consistent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportTransform {
    pub pan: Vec2,
    pub zoom: f32,
}

impl Default for ViewportTransform {
    fn default() -> Self {
        Self {
            pan: Vec2::ZERO,
            zoom: 1.0,
        }
    }
}

impl ViewportTransform {
    pub const MIN_ZOOM: f32 = 0.25;
    pub const MAX_ZOOM: f32 = 4.0;

    pub fn world_to_screen(&self, canvas_origin: Pos2, world: Pos2) -> Pos2 {
        Pos2::new(
            canvas_origin.x + self.pan.x + world.x * self.zoom,
            canvas_origin.y + self.pan.y + world.y * self.zoom,
        )
    }

    pub fn screen_to_world(&self, canvas_origin: Pos2, screen: Pos2) -> Pos2 {
        let z = self.zoom.max(Self::MIN_ZOOM);
        Pos2::new(
            (screen.x - canvas_origin.x - self.pan.x) / z,
            (screen.y - canvas_origin.y - self.pan.y) / z,
        )
    }

    pub fn zoom_around_screen_point(
        &mut self,
        canvas_origin: Pos2,
        cursor_screen: Pos2,
        zoom_factor: f32,
    ) {
        let world_under_cursor = self.screen_to_world(canvas_origin, cursor_screen);
        self.zoom = (self.zoom * zoom_factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        let rel = cursor_screen - canvas_origin;
        self.pan = Vec2::new(
            rel.x - world_under_cursor.x * self.zoom,
            rel.y - world_under_cursor.y * self.zoom,
        );
    }

    pub fn center_on_world_point(&mut self, canvas_size: Vec2, world: Pos2) {
        self.pan = Vec2::new(
            canvas_size.x * 0.5 - world.x * self.zoom,
            canvas_size.y * 0.5 - world.y * self.zoom,
        );
    }

    pub fn fit_to_topology(&mut self, canvas_size: Vec2, topology: &NetworkTopology, padding: f32) {
        if canvas_size.x <= 1.0 || canvas_size.y <= 1.0 {
            return;
        }
        if topology.nodes.is_empty() {
            self.zoom = 1.0;
            self.center_on_world_point(canvas_size, Pos2::new(350.0, 250.0));
            return;
        }

        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_x = f32::MIN;
        let mut max_y = f32::MIN;
        for n in topology.nodes.values() {
            min_x = min_x.min(n.position.0);
            min_y = min_y.min(n.position.1);
            max_x = max_x.max(n.position.0);
            max_y = max_y.max(n.position.1);
        }

        let bounds = Rect::from_min_max(Pos2::new(min_x, min_y), Pos2::new(max_x, max_y));
        let world_w = (bounds.width() + 60.0).max(160.0);
        let world_h = (bounds.height() + 60.0).max(160.0);
        let avail_w = (canvas_size.x - padding * 2.0).max(60.0);
        let avail_h = (canvas_size.y - padding * 2.0).max(60.0);

        self.zoom = (avail_w / world_w)
            .min(avail_h / world_h)
            .clamp(Self::MIN_ZOOM, 1.25);
        self.center_on_world_point(canvas_size, bounds.center());
    }

    pub fn reset_view(&mut self, canvas_size: Vec2, topology: &NetworkTopology) {
        self.zoom = 1.0;
        let anchor = topology
            .coordinator()
            .map(|c| Pos2::new(c.position.0, c.position.1))
            .unwrap_or_else(|| Pos2::new(350.0, 250.0));
        self.center_on_world_point(canvas_size, anchor);
    }

    pub fn node_visual_radius(node: &Node) -> f32 {
        if node.is_gateway() {
            22.0
        } else {
            16.0
        }
    }

    pub fn node_hit_radius_world(&self, node: &Node) -> f32 {
        let base = Self::node_visual_radius(node);
        let z = self.zoom.max(Self::MIN_ZOOM);
        // Ensure a minimum ~16 screen-px hit target even when zoomed out
        base.max(16.0 / z)
    }

    pub fn hit_test_node(
        &self,
        canvas_origin: Pos2,
        screen_pos: Pos2,
        topology: &NetworkTopology,
    ) -> Option<NodeId> {
        let world_pt = self.screen_to_world(canvas_origin, screen_pos);
        let mut best: Option<(f32, NodeId)> = None;
        for (&id, node) in &topology.nodes {
            let center = Pos2::new(node.position.0, node.position.1);
            let dist = center.distance(world_pt);
            let hit_r = self.node_hit_radius_world(node);
            if dist <= hit_r && best.is_none_or(|(bd, _)| dist < bd) {
                best = Some((dist, id));
            }
        }
        best.map(|(_, id)| id)
    }

    pub fn point_to_segment_distance(p: Pos2, a: Pos2, b: Pos2) -> f32 {
        let ab = b - a;
        let len_sq = ab.length_sq();
        if len_sq < 1e-6 {
            return p.distance(a);
        }
        let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
        let proj = a + ab * t;
        p.distance(proj)
    }

    pub fn hit_test_link(
        &self,
        canvas_origin: Pos2,
        screen_pos: Pos2,
        topology: &NetworkTopology,
    ) -> Option<LinkId> {
        if self
            .hit_test_node(canvas_origin, screen_pos, topology)
            .is_some()
        {
            return None;
        }
        let mut best: Option<(f32, LinkId)> = None;
        for link in &topology.links {
            let (Some(src), Some(dst)) = (
                topology.get_node(link.source),
                topology.get_node(link.destination),
            ) else {
                continue;
            };
            let sa = self.world_to_screen(canvas_origin, Pos2::new(src.position.0, src.position.1));
            let sb = self.world_to_screen(canvas_origin, Pos2::new(dst.position.0, dst.position.1));
            let dist = Self::point_to_segment_distance(screen_pos, sa, sb);
            if dist <= 8.5 && best.is_none_or(|(bd, _)| dist < bd) {
                best = Some((dist, link.id()));
            }
        }
        best.map(|(_, id)| id)
    }
}

/// Explicit interaction state machine to prevent ambiguous drag/pan/select behavior.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum CanvasInteractionState {
    #[default]
    Idle,
    Panning {
        last_pointer_pos: Pos2,
    },
    DraggingNode {
        node_id: NodeId,
        drag_offset_world: Vec2,
    },
    BoxSelecting {
        start_world: Pos2,
        current_world: Pos2,
    },
    MeasuringDistance {
        start_world: Option<Pos2>,
        end_world: Option<Pos2>,
    },
}

/// Pure pointer gesture step helpers (also unit-tested independently of pointer events).
pub fn snap_world_point(world: Pos2, snap: bool, grid_spacing: f32) -> Pos2 {
    if !snap || grid_spacing <= 1.0 {
        return world;
    }
    Pos2::new(
        (world.x / grid_spacing).round() * grid_spacing,
        (world.y / grid_spacing).round() * grid_spacing,
    )
}

#[derive(Debug, Clone)]
pub struct TopologyUiState {
    pub viewport: ViewportTransform,
    pub interaction: CanvasInteractionState,
    pub selected_link_id: Option<LinkId>,
    pub multi_selected_nodes: Vec<NodeId>,
    pub measure_tool_active: bool,
    pub layout_save_name: String,
    pub pending_delete_layout: Option<(Uuid, String)>,
    pub needs_initial_fit: bool,
    pub quality_thresholds: LinkQualityThresholds,
    pub new_hw_port: String,
    pub new_hw_label: String,
    pub new_hw_role: NodeRole,
    pub new_remote_label: String,
    pub new_remote_id: u32,
    pub new_remote_role: NodeRole,
    pub link_create_source: Option<NodeId>,
    pub link_create_dest: Option<NodeId>,
    pub link_create_dir: LinkDirection,
    pub diagnostic_banner: Option<String>,
}

impl Default for TopologyUiState {
    fn default() -> Self {
        Self {
            viewport: ViewportTransform::default(),
            interaction: CanvasInteractionState::Idle,
            selected_link_id: None,
            multi_selected_nodes: Vec::new(),
            measure_tool_active: false,
            layout_save_name: String::new(),
            pending_delete_layout: None,
            needs_initial_fit: true,
            quality_thresholds: LinkQualityThresholds::default(),
            new_hw_port: String::new(),
            new_hw_label: String::new(),
            new_hw_role: NodeRole::EndNode,
            new_remote_label: String::new(),
            new_remote_id: 2,
            new_remote_role: NodeRole::EndNode,
            link_create_source: None,
            link_create_dest: None,
            link_create_dir: LinkDirection::Bidirectional,
            diagnostic_banner: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_world_screen_roundtrip_under_arbitrary_pan_and_zoom() {
        let origin = Pos2::new(220.0, 64.0);
        let vp = ViewportTransform {
            pan: Vec2::new(-140.0, 88.5),
            zoom: 1.75,
        };
        let world = Pos2::new(350.0, 250.0);
        let screen = vp.world_to_screen(origin, world);
        let back = vp.screen_to_world(origin, screen);
        assert!((back.x - world.x).abs() < 1e-4);
        assert!((back.y - world.y).abs() < 1e-4);
    }

    #[test]
    fn test_cursor_centered_zoom_keeps_world_point_under_cursor_fixed() {
        let origin = Pos2::new(100.0, 50.0);
        let cursor = Pos2::new(430.0, 290.0);
        let mut vp = ViewportTransform {
            pan: Vec2::new(30.0, -20.0),
            zoom: 1.0,
        };
        let before = vp.screen_to_world(origin, cursor);
        vp.zoom_around_screen_point(origin, cursor, 1.5);
        let after = vp.screen_to_world(origin, cursor);
        assert!((before.x - after.x).abs() < 1e-3);
        assert!((before.y - after.y).abs() < 1e-3);

        // Zoom out also keeps world point under cursor invariant
        vp.zoom_around_screen_point(origin, cursor, 0.5);
        let after_out = vp.screen_to_world(origin, cursor);
        assert!((before.x - after_out.x).abs() < 1e-3);
        assert!((before.y - after_out.y).abs() < 1e-3);
    }

    #[test]
    fn test_pan_preserves_gateway_and_node_relative_positions() {
        let origin = Pos2::new(0.0, 0.0);
        let topo = NetworkTopology::create_default_star();
        let gw_world = Pos2::new(
            topo.coordinator().unwrap().position.0,
            topo.coordinator().unwrap().position.1,
        );
        let n2_world = Pos2::new(
            topo.get_node(NodeId(2)).unwrap().position.0,
            topo.get_node(NodeId(2)).unwrap().position.1,
        );

        let mut vp = ViewportTransform::default();
        let diff_before =
            vp.world_to_screen(origin, n2_world) - vp.world_to_screen(origin, gw_world);
        vp.pan += Vec2::new(125.0, -73.0);
        let diff_after =
            vp.world_to_screen(origin, n2_world) - vp.world_to_screen(origin, gw_world);
        assert!((diff_before.x - diff_after.x).abs() < 1e-4);
        assert!((diff_before.y - diff_after.y).abs() < 1e-4);
    }

    #[test]
    fn test_hit_testing_nodes_and_links_across_zooms_and_pans() {
        let origin = Pos2::new(50.0, 40.0);
        let topo = NetworkTopology::create_default_star();
        for zoom in [0.4_f32, 1.0, 2.5] {
            let vp = ViewportTransform {
                pan: Vec2::new(-80.0, 45.0),
                zoom,
            };
            // Hit Gateway
            let gw = topo.coordinator().unwrap();
            let gw_screen = vp.world_to_screen(origin, Pos2::new(gw.position.0, gw.position.1));
            assert_eq!(vp.hit_test_node(origin, gw_screen, &topo), Some(gw.id));

            // Hit EndNode 2
            let n2 = topo.get_node(NodeId(2)).unwrap();
            let n2_screen = vp.world_to_screen(origin, Pos2::new(n2.position.0, n2.position.1));
            assert_eq!(vp.hit_test_node(origin, n2_screen, &topo), Some(n2.id));

            // Hit link midpoint between Node 2 and Gateway
            let mid_screen = Pos2::new(
                (gw_screen.x + n2_screen.x) * 0.5,
                (gw_screen.y + n2_screen.y) * 0.5,
            );
            let hit_link = vp.hit_test_link(origin, mid_screen, &topo);
            assert!(
                hit_link.is_some(),
                "link midpoint should hit at zoom={zoom}"
            );

            // Empty space far from nodes and links misses
            assert_eq!(
                vp.hit_test_node(origin, Pos2::new(5000.0, 5000.0), &topo),
                None
            );
        }
    }

    #[test]
    fn test_node_drag_and_gateway_drag_combined_with_pan_and_zoom() {
        let origin = Pos2::new(10.0, 10.0);
        let mut topo = NetworkTopology::create_default_star();
        let vp = ViewportTransform {
            pan: Vec2::new(60.0, -30.0),
            zoom: 2.0,
        };

        let gw_orig = topo.coordinator().unwrap().position;
        let n2_orig = topo.get_node(NodeId(2)).unwrap().position;

        // Drag Node 2 by screen delta (40, -20) => world delta (20, -10)
        let start_screen = vp.world_to_screen(origin, Pos2::new(n2_orig.0, n2_orig.1));
        let end_screen = start_screen + Vec2::new(40.0, -20.0);
        let new_world = vp.screen_to_world(origin, end_screen);
        topo.get_node_mut(NodeId(2)).unwrap().position = (new_world.x, new_world.y);

        assert!((topo.get_node(NodeId(2)).unwrap().position.0 - (n2_orig.0 + 20.0)).abs() < 1e-3);
        assert!((topo.get_node(NodeId(2)).unwrap().position.1 - (n2_orig.1 - 10.0)).abs() < 1e-3);
        // Gateway unaffected
        assert_eq!(topo.coordinator().unwrap().position, gw_orig);

        // Drag Gateway by screen delta (-20, 40) => world delta (-10, 20)
        let gw_start_s = vp.world_to_screen(origin, Pos2::new(gw_orig.0, gw_orig.1));
        let gw_new_w = vp.screen_to_world(origin, gw_start_s + Vec2::new(-20.0, 40.0));
        topo.get_node_mut(NodeId(1)).unwrap().position = (gw_new_w.x, gw_new_w.y);
        assert!((topo.coordinator().unwrap().position.0 - (gw_orig.0 - 10.0)).abs() < 1e-3);
        assert!((topo.coordinator().unwrap().position.1 - (gw_orig.1 + 20.0)).abs() < 1e-3);
    }

    #[test]
    fn test_fit_to_topology_centers_and_stays_in_zoom_bounds() {
        let topo = NetworkTopology::create_default_mesh();
        let mut vp = ViewportTransform::default();
        let canvas = Vec2::new(800.0, 500.0);
        vp.fit_to_topology(canvas, &topo, 48.0);
        assert!(vp.zoom >= ViewportTransform::MIN_ZOOM && vp.zoom <= ViewportTransform::MAX_ZOOM);

        // Every node projects inside the canvas rectangle!
        let rect = Rect::from_min_size(Pos2::ZERO, canvas);
        for n in topo.nodes.values() {
            let sp = vp.world_to_screen(Pos2::ZERO, Pos2::new(n.position.0, n.position.1));
            assert!(
                rect.contains(sp),
                "node {} projected outside canvas {:?}: {:?}",
                n.id,
                rect,
                sp
            );
        }
    }
}
