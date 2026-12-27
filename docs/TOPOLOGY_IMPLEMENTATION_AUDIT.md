# radwio — Network Topology Implementation Audit (Phase 0)

**Module:** Network Topology  
**Audit Target:** `radwio-domain`, `radwio-simulation`, `radwio-analytics`, `radwio-hardware`, `radwio-storage`, `radwio-ui`, `radwio-app`  
**Audit Date:** 2026-12-12

---

## 1. Existing Architecture Summary

The current Network Topology feature spans five crates:

1. **Domain Models (`crates/radwio-domain/src/`)**:
   - `node.rs`: `NodeId(u32)`, `NodeRole` (`EndNode`, `Gateway`, `Relay`), `NodeStatus` (`Active`, `Sleeping`, `Offline`), and `Node` storing `position: (f32, f32)`, `radio_config: RadioConfiguration`, traffic parameters (`tx_interval_secs`, `tx_jitter_secs`, `packet_loss_rate`, `tx_power_dbm`), and counters (`packets_sent`, `packets_received`, `total_airtime_ms`).
   - `topology.rs`: `NetworkLink` (`source`, `destination`, `link_quality_percent`, `active`) and `NetworkTopology` (`coordinator_id`, `nodes: BTreeMap<NodeId, Node>`, `links: Vec<NetworkLink>`, `is_mesh`). Includes `create_default_star()`, `create_default_mesh()`, `rebuild_links()` (distance threshold `195.0` world units in mesh mode), `next_hop_toward_gateway()`.
2. **Simulation Engine (`crates/radwio-simulation/src/engine.rs`)**:
   - Discrete-event ChaCha8 simulator (`SimulationEngine`) consumes `NetworkTopology`, schedules periodic `EndNode` TX events, propagates via Star or multi-hop BFS over `Relay` nodes, computes collisions/capture/SNR, and emits `Packet` + `SimulationEventRecord` batches.
3. **Hardware Abstraction (`crates/radwio-hardware/src/lib.rs`, `crates/radwio-app/src/worker.rs`)**:
   - Discovers USB/ACM serial ports (`discover_serial_ports()`, `detect_wio_nodes()`), connects up to two physical Wio-E5 boards (`SerialWioE5Adapter`), executes safety-classified AT commands (`CommandSafety`), retrieves device info (`AT+VER`, `AT+ID`, `AT+MODE=?`, `AT+DR=?`, `AT+CH=?`), parses capabilities (`DeviceCapabilities`), and ingests unsolicited RX frames (`+TEST: RXLRPKT`, `RxStreamAccumulator`).
   - `RadwioApp::rebuild_hardware_topology()` (`crates/radwio-app/src/app.rs:908-946`) overwrites `self.topology` with 1 or 2 hardcoded nodes (`Wio-Node-1`, `Wio-Node-2`) when serial hardware connects, falling back to `create_default_star()` when disconnected.
4. **Storage (`crates/radwio-storage/src/`)**:
   - SQLite WAL database (`migrations.rs`, `repository.rs`) persists `experiments`, `packets` (with provenance `source`), `simulation_events`, `power_datasets`, and per-experiment JSON `topologies` snapshots (`save_topology`, `load_latest_topology`).
5. **UI (`crates/radwio-ui/src/`)**:
   - `views/topology.rs` (`TopologyView::show`): Full-page topology editor with top header bar, hardcoded `Add End Node` / `Add Relay` buttons, fixed pixel canvas, dot grid, range rings, crosshairs, link lines, in-flight packet pulses, circles for nodes, and custom painted hover tooltip.
   - `widgets/topology_widget.rs` (`TopologyCanvasWidget::show`): Compact read-only dashboard overview widget that auto-scales simulation nodes around the coordinator or renders 1-node/2-node physical Wio-E5 diagram in Hardware Mode.
   - `inspector.rs` (`RightInspector::show`): Node inspector (`Status`, simulation `Traffic Profile`, `Radio Parameters`) and Packet inspector (`Packet Details`, `SignalMeter`, `HexViewer`).
   - `bottom_panel.rs` (`BottomPanel::show`): `Packet Stream`, `Events`, and static `Diagnostics` tabs.

---

## 2. Feature Inventory & Audit Classification

| Feature | Current Status | Root Cause / Details | Required Action |
|---|---|---|---|
| **Canvas Rendering** | Partially Working | Renders nodes, links, dot grid, and crosshairs directly with `to_screen.min + node.position` (`topology.rs:81-88, 158-165, 215-218`) with zero zoom or pan transform. | Introduce unified `ViewportTransform` and `CanvasInteractionState`. |
| **Node Dragging** | Broken / Buggy | `topology.rs:136-150` drags whichever node happens to be `*selected_node_id` on *any* canvas drag regardless of cursor location; pressing an unselected node fails to drag it immediately (`clicked()` runs on release). | Track `CanvasInteractionState::DraggingNode { node_id, offset }` on pointer press via inverse `screen_to_world` hit-test. |
| **Canvas Panning** | Missing / Broken | No pan state or offset exists; dragging empty canvas drags `*selected_node_id` instead of panning. | Implement empty-canvas / middle-drag panning with `ViewportTransform::pan`. |
| **Canvas Zooming** | Missing | No mouse-wheel zoom, cursor-centered zoom, min/max bounds, zoom buttons, fit-to-screen, reset, or center-on-node controls. | Implement cursor-centered zoom, bounds `[0.25, 4.0]`, Fit/Reset/Center actions. |
| **Gateway Positioning & New Nodes** | Buggy | `Add End Node` (`topology.rs:47`) uses `(380, 260)` and `Add Relay` (`topology.rs:56`) uses `(350, 250)` rather than actual `coordinator().position`; after dragging gateway, new nodes and rings desync. Range rings label `r * 2.5m` (`topology.rs:113`) conflating canvas pixels with physical meters. | Anchor rings/crosshairs via `ViewportTransform` on coordinator's world pos; spawn relative to gateway; label visual scale clearly as canvas units separate from physical distance. |
| **Node Rendering & Roles** | Partially Working | Shows `GW`/`RL`/`EN` and status ring, but Hardware Mode defaults virtual `NodeStatus::Active` (green) even before RF probe/traffic, and lacks multi-select / Unknown state. | Preserve Dark/Light palette, differentiate roles visually, keep honest hardware state badges. |
| **Star & Mesh Topologies** | Working (Sim) | `create_default_star()`, `create_default_mesh()`, and `rebuild_links()` function deterministically in simulation. | Preserve and add Auto Layouts (Star, Circular, Force-Directed + Restore Manual) without overwriting physical deployment data. |
| **Link Visualization & Selection** | Incomplete | Links draw as plain lines (`1.3px`), with no directional arrows, no click/hover hit-testing, no selected-link state, no `Configured` vs `Observed` vs `Simulated` distinction, and no quality coloring/labels. | Add `LinkId`, hit-testing, directional arrows, configured vs observed styling, quality color modes, and labels. |
| **Inspectors (GW/EN/Relay/Link)** | Incomplete | `RightInspector` only inspects generic `Node` (always showing simulation `packet_loss_rate`/`tx_interval_secs` even in Hardware Mode!) or `Packet`. Missing Gateway hardware details, Relay forwarding limits, Link directional (`A->B` vs `B->A`) inspector, and `Not measured`/`Unknown` states. | Split role-specific views + Link inspector, hide Sim-only controls in Hardware Mode, never fabricate `0` for unmeasured RF metrics. |
| **Hardware Mode Topology Integration** | Incomplete / Coupled | `rebuild_hardware_topology()` destroys custom topology layout on connect/disconnect and cannot register/name/role-map discovered ports persistently or separate USB connection from RF link health. | Add explicit `RegisteredHardwareDevice` registry, discovery-to-topology workflow, honest HW connection/radio states, and Configured vs Observed link relationships. |
| **Real-time Packet & Link Monitoring** | Partially Working | Animates only active simulation packets along straight edges (`topology.rs:177-206`); ignores TX vs RX vs failure/ACK distinction, has no toggle/throttling, and computes no historical link metrics (`RSSI`, `SNR`, `PDR`, loss timelines). | Add `radwio-analytics` directional link engine, throttled distinct packet pulses, clickable packet events, and historical link timelines. |
| **Bottom Activity Panel** | Partially Working | Has Packet Stream, Events, and hardcoded static Diagnostics (`bottom_panel.rs:345-348`). Missing search/node/direction/status filtering, pause/auto-scroll, CSV export, live hardware/simulator diagnostics, and Link Metrics tab. | Expand `BottomPanel` with interactive filters, CSV export, live diagnostic aggregation, and Link Metrics tab. |
| **Topology Persistence & Layouts** | Partial | Saves/loads per-experiment topology blobs (`topologies` table), but has no named layout management (save/load/duplicate/rename/delete/restore default) and `ExperimentsView` comparison omits topology comparison. | Add `topology_layouts` migration + repository CRUD + Topology Layout Manager + Experiment topology comparison. |
| **Physical Deployment View** | Not Implemented | No model or UI to record user-supplied physical meters coordinates, height, antenna, indoor/outdoor, LoS, and deployment notes separately from canvas coordinates. | Add `PhysicalDeployment` domain struct & toggleable Deployment sub-panel in TopologyView. |

---

## 3. Root Causes of Reported Canvas & State Bugs

1. **Bug 1 — Pointer Drag Always Moves `*selected_node_id` (`crates/radwio-ui/src/views/topology.rs:136-150`)**:
   Dragging anywhere on the canvas checks `if let Some(sel_id) = *selected_node_id`, so dragging empty canvas drags the selected node instead of panning, and dragging an *unselected* node moves the *previously* selected node or nothing.
2. **Bug 2 — Missing Shared World-to-Screen / Screen-to-World Transform (`topology.rs:81-133, 158-218`)**:
   There is no `ViewportTransform { pan, zoom }`. Canvas elements add `to_screen.min` directly to world positions, clipping nodes below `~390px` on `1280×720` screens and preventing cursor-centered zoom or panning.
3. **Bug 3 — Conflicting Hardcoded Origins & Misleading Range Units (`topology.rs:47, 56, 113`)**:
   New End Nodes spawn around `(380, 260)`, Relays around `(350, 250)`, and range rings paint `format!("{:.0}m", r * 2.5)` directly from pixel radii without physical scale or calibration.
4. **Bug 4 — Mode Bleed in `RightInspector` (`inspector.rs:137-187`)**:
   `EndNode` inspection unconditionally renders simulation-only `Traffic Profile` controls (`Interval`, `Jitter`, `Packet Loss`) even in Hardware Mode.
5. **Bug 5 — Ephemeral Hardware Topology Override (`app.rs:908-946`)**:
   Connecting/disconnecting a port calls `rebuild_hardware_topology()`, discarding user layout changes and conflating serial connection with an active RF link.

---

## 4. Reusable Components Preserved

- `NetworkTopology`, `Node`, `NodeRole`, `NodeStatus`, `RadioConfiguration` in `radwio-domain`
- `SimulationEngine` & `SimulationConfig` in `radwio-simulation`
- `SerialWioE5Adapter`, `MockDeviceAdapter`, `discover_serial_ports`, `detect_wio_nodes`, `WioE5DeviceInfo`, `DeviceCapabilities`, `HardwareConnectionState`, `HardwareSessionLog` in `radwio-hardware`
- `PacketStats` & `NetworkAnalytics` in `radwio-analytics`
- `DatabaseManager` & `ExperimentRepository` in `radwio-storage`
- `Theme`, `card`, `section_header`, `status_pill`, `provenance_badge`, `SignalMeter`, `HexViewer`, `TopologyCanvasWidget` in `radwio-ui`
