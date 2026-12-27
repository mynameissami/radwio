# radwio — Network Topology Module: Complete Implementation & Enhancement Plan

**Project:** radwio  
**Module:** Network Topology  
**Technology:** Rust, egui/eframe  
**Primary Objective:** Transform the existing Network Topology tab into a professional, interactive LoRa network visualization, simulation and hardware monitoring environment.

---

# 1. PROJECT OBJECTIVE

The current Network Topology tab provides a basic topology visualization with:

- Central gateway.
- End nodes.
- Relay nodes.
- Star topology.
- Draggable nodes.
- Network connections.
- Right-side node inspector.
- Bottom packet stream, events and diagnostics.
- Simulation and Hardware modes.

However, the current implementation has interaction and visualization problems and lacks several capabilities needed for a complete LoRa network research application.

The objective is to significantly improve this module while preserving the existing architecture and working functionality.

The upgraded Network Topology module must support two distinct operational environments:

## A. Simulation Mode

A virtual network environment where users can:

- Create virtual LoRa nodes.
- Configure gateway and end-node roles.
- Add relay nodes.
- Arrange network topologies.
- Configure traffic profiles.
- Simulate packet transmission and reception.
- Simulate packet loss, latency, jitter and signal quality.
- Observe packet movement.
- Monitor virtual network statistics.
- Inspect individual nodes and links.
- Run reproducible network experiments.

## B. Hardware Mode

A physical LoRa network monitoring environment where users can:

- Discover compatible physical LoRa devices.
- Connect and manage devices.
- Register discovered devices in a topology.
- Assign logical network roles.
- Visualize known network relationships.
- Monitor actual packet transmission and reception.
- Display measured RSSI and SNR.
- Calculate PDR and packet loss from recorded packet data.
- Inspect individual devices and communication links.
- Monitor device availability and communication activity.
- Record physical network experiments.

Both modes should share a common visualization engine and compatible topology data structures, but their data sources, capabilities and operational behavior must remain separate.

**Critical principle:** Never present simulated measurements as physical measurements. Every important metric must retain its provenance: Measured, Simulated or Inferred.

---

# 2. PHASE 0 — REPOSITORY AUDIT AND EXISTING IMPLEMENTATION ANALYSIS

Before implementing anything, inspect the current radwio repository.

Do not assume the implementation is incomplete simply because a feature needs improvement.

## 2.1 Inspect the existing topology implementation

Locate and inspect:

- Network topology UI.
- Canvas rendering logic.
- Node models.
- Gateway implementation.
- End-node implementation.
- Relay implementation.
- Link and connection models.
- Pointer interaction handling.
- Dragging logic.
- Panning logic.
- Zoom implementation.
- Selection and hit-testing.
- Inspector implementation.
- Packet stream.
- Event system.
- Diagnostics.
- Simulation integration.
- Hardware integration.
- State management.
- Persistence and configuration.

Understand how the existing implementation works before modifying it.

## 2.2 Create a feature inventory

Classify existing functionality:

| Feature | Current Status | Required Action |
|---|---|---|
| Canvas rendering | Audit | Preserve or improve |
| Node dragging | Audit | Verify and fix |
| Canvas panning | Bug reported | Diagnose and fix |
| Canvas zooming | Audit | Verify and improve |
| Gateway rendering | Bug reported | Fix transform consistency |
| End-node rendering | Audit | Preserve |
| Relay rendering | Audit | Verify |
| Star topology | Audit | Preserve and improve |
| Node selection | Audit | Verify |
| Node inspector | Audit | Extend |
| Link visualization | Audit | Improve |
| Packet stream | Audit | Extend |
| Simulation integration | Audit | Preserve |
| Hardware integration | Audit | Extend |
| Layout persistence | Audit | Implement if missing |
| Link metrics | Audit | Implement if missing |
| Device discovery | Audit | Integrate if missing |

Create:

`docs/TOPOLOGY_IMPLEMENTATION_AUDIT.md`

Document the current architecture, identified bugs, reusable components and implementation gaps.

Do not create duplicate systems for features that already exist.

---

# 3. PHASE 1 — FIX THE CANVAS COORDINATE SYSTEM

Priority: CRITICAL

This is the first implementation task.

## 3.1 Current problem

The existing Network Topology canvas has a positioning problem.

When the user moves or pans the graph, nodes do not remain aligned with the gateway.

The screenshots show the gateway and other nodes becoming spatially inconsistent.

Potential causes include:

- Different coordinate systems for gateway and end nodes.
- Incorrect pan-offset application.
- Incorrect zoom transformation.
- Node positions being stored in screen coordinates.
- Incorrect conversion between pointer and world coordinates.
- Different rendering paths for different node types.
- Incorrect use of canvas origin or clipping rectangle.
- Inconsistent rendering and hit-testing transformations.

Do not assume which cause is responsible. Inspect the actual implementation and identify the root cause.

## 3.2 Introduce a shared coordinate transformation

Implement a centralized canvas transformation model.

Conceptually:

```rust
struct ViewportTransform {
    pan: Vec2,
    zoom: f32,
}
```

Adapt this to existing types and architecture rather than copying it blindly.

All topology objects must use the same transformation.

World-space objects include:

- Gateway positions.
- End-node positions.
- Relay positions.
- Link endpoints.
- Coverage circles.
- Distance rings.
- Node labels.
- Topology annotations.
- Other topology-related graphics.

The rendering pipeline should conceptually follow:

```text
Topology World Coordinates
          |
          v
Shared Viewport Transform
          |
          v
Screen Coordinates
          |
          v
Canvas Rendering
```

All world-space objects must be rendered using the same transform.

## 3.3 World-to-screen conversion

Use one centralized conversion function.

Conceptually:

```rust
screen_position = canvas_origin + pan + world_position * zoom;
```

The actual implementation may differ depending on how egui's coordinate system and canvas rectangle are currently represented.

The important requirement is consistency.

Do not separately calculate gateway positions, node positions and link endpoints.

## 3.4 Screen-to-world conversion

Pointer interactions must use the inverse transformation.

Conceptually:

```rust
world_position = (screen_position - canvas_origin - pan) / zoom;
```

This is essential for correct:

- Node dragging.
- Node placement.
- Hit-testing.
- Selection.
- Context menus.
- Distance measurements.
- Mouse-centered zoom.

## 3.5 Panning

Implement proper canvas panning.

Requirements:

- Dragging an empty canvas area pans the entire topology.
- Every node moves together.
- The gateway moves together with the other nodes.
- All connections move with their endpoints.
- Coverage rings and labels remain aligned.
- Panning must not accidentally drag a node.
- Panning must not change the stored world positions of nodes.

Use an explicit interaction state so the application distinguishes:

- Idle.
- Panning.
- Dragging a node.
- Selecting nodes.
- Measuring distance.

Avoid ambiguous pointer handling.

## 3.6 Node dragging

Dragging a node should:

- Change only that node's world-space position.
- Preserve all other node positions.
- Update connected link endpoints automatically.
- Preserve the node's identity and selection.
- Work at every zoom level.
- Work after arbitrary panning.
- Avoid accidental selection changes.

The gateway must use the same dragging and coordinate logic as other nodes, unless its role has an explicitly defined interaction restriction.

## 3.7 Zooming

Implement:

- Mouse-wheel zoom.
- Zoom toward cursor position.
- Minimum zoom.
- Maximum zoom.
- Zoom in/out controls.
- Fit to screen.
- Reset view.
- Center on selected node.
- Center on gateway.

Zooming must preserve relative node positions.

Do not allow nodes to drift independently when zooming.

## 3.8 Hit-testing

Ensure that visual positions and interaction positions match.

Verify:

- Clicking nodes selects the correct node.
- Clicking links selects the correct link.
- Clicking empty space clears selection where appropriate.
- Dragging works correctly.
- Tooltips appear at the correct location.
- Selection handles follow the selected node.

Use an appropriate screen-space hit radius so nodes remain easy to select regardless of zoom.

## 3.9 Automated tests

Add tests for:

- World-to-screen conversion.
- Screen-to-world conversion.
- Round-trip coordinate conversion.
- Pan transformation.
- Zoom transformation.
- Cursor-centered zoom.
- Node dragging.
- Gateway movement.
- Link endpoint alignment.
- Hit-testing at different zoom levels.
- Panning after node movement.
- Zooming after panning.
- Combined pan, zoom and drag operations.

The coordinate system must be considered complete only when these tests pass.

---

# 4. PHASE 2 — IMPROVE THE TOPOLOGY CANVAS

Priority: VERY HIGH

The canvas should become a professional network visualization workspace.

Preserve the current overall three-panel layout:

1. Left navigation.
2. Central topology canvas.
3. Right-side inspector.
4. Bottom activity panel.

Improve the existing layout instead of redesigning the entire application unnecessarily.

## 4.1 Canvas toolbar

Add or improve the following controls:

- Topology selector.
- Auto Layout.
- Fit to Screen.
- Reset View.
- Zoom In.
- Zoom Out.
- Center Gateway.
- Center Selected Node.
- Grid toggle.
- Grid snapping toggle.
- Coverage Rings toggle.
- Link Quality toggle.
- Packet Animation toggle.
- Distance Measurement tool.
- Node addition controls.

Avoid overcrowding the toolbar.

Group related controls and use tooltips for icons.

## 4.2 Grid system

Implement a configurable canvas grid.

Requirements:

- Toggle grid visibility.
- Optional grid snapping.
- Consistent grid rendering during pan and zoom.
- Grid remains visually subtle.
- Grid does not interfere with node selection.
- Grid spacing adapts appropriately to zoom.

## 4.3 Automatic layout

Implement an automatic layout system.

Initial supported layouts:

### Star Layout

- Gateway at the center.
- End nodes arranged around the gateway.
- Relays positioned according to their configured relationships.

### Circular Layout

- Arrange nodes around a selected center.
- Useful for larger node counts.

### Force-Directed Layout

- Arrange nodes based on graph relationships.
- Prevent excessive node overlap.
- Maintain readable link distances.
- Allow users to stop or reset the layout.

Automatic layout must not overwrite saved physical deployment coordinates.

Provide a way to return to manually arranged positions.

## 4.4 Node rendering

Improve node appearance.

Each node should visually communicate:

- Node role.
- Node identity.
- Availability state.
- Selection state.
- Optional activity state.

Suggested visual differentiation:

- Gateway: distinctive central icon and outline.
- End node: standard node marker.
- Relay: distinct relay marker.
- Unknown device: neutral marker.

Node status should use a consistent visual language.

Do not use green Active status simply because a virtual node exists or a USB serial connection is open.

## 4.5 Link rendering

Improve connections between nodes.

Support:

- Straight links.
- Directional arrows where appropriate.
- Bidirectional links.
- Selected-link highlighting.
- Inactive links.
- Unknown links.
- Animated packet movement.
- Link labels.
- Optional link-quality indicators.

The visual style must remain readable when many nodes are present.

## 4.6 Coverage rings and distance visualization

Preserve the existing distance rings but make their meaning clearer.

Requirements:

- Configurable ring visibility.
- Optional labels.
- Consistent scaling.
- Clear units.
- Correct alignment with the gateway.
- Optional distance measurement between nodes.

Distinguish carefully between:

- Visual distance on the canvas.
- Configured physical distance.
- Measured or externally supplied physical distance.

Canvas coordinates must never automatically be interpreted as actual geographic or radio distance.

---

# 5. PHASE 3 — IMPROVE NODE AND LINK INSPECTORS

Priority: VERY HIGH

The right inspector should dynamically adapt to the selected object.

Implement separate inspector views for:

1. Gateway.
2. End node.
3. Relay.
4. Communication link.

## 5.1 Gateway inspector

Display:

- Gateway name.
- Node ID.
- Hardware model.
- Firmware version.
- Connection state.
- Supported capabilities.
- Operating mode.
- Region.
- Radio configuration.
- Packet counts.
- Connected logical relationships.
- Last activity.
- Diagnostics.

Only display information that has actually been retrieved or is otherwise explicitly known.

## 5.2 End-node inspector

Display:

- Node name.
- Node ID.
- Node role.
- Device model.
- Connection status.
- Radio configuration.
- Packets sent.
- Packets received.
- Last-seen time.
- RSSI.
- SNR.
- PDR.
- Packet loss.
- Battery or voltage, if available.
- Notes.

Allow editing of user-controlled metadata such as name, group and notes.

Do not pretend that changing the visual node role automatically changes the physical radio device.

## 5.3 Relay inspector

Display:

- Relay identity.
- Device status.
- Upstream relationships.
- Downstream relationships.
- Forwarded packet count.
- Forwarding success rate.
- Last activity.
- Routing information.

Only expose forwarding and routing metrics when the protocol and actual implementation provide them.

A visual relay marker does not prove that the connected hardware supports packet forwarding.

## 5.4 Link inspector

When selecting a link, display:

- Source node.
- Destination node.
- Direction.
- Link state.
- Last packet.
- Last-seen timestamp.
- RSSI.
- SNR.
- PDR.
- Packet loss.
- RTT, if measured.
- Packet count.
- Historical measurements.

For bidirectional links, maintain separate statistics for each direction.

Do not assume that a working A-to-B link proves a working B-to-A link.

## 5.5 Missing data handling

Use explicit states:

- Available.
- Not measured.
- Unsupported.
- Stale.
- Unknown.
- Simulated.

Never display invented zeros for missing measurements.

For example, an unknown RSSI should display `—` or `Not measured`, not `0 dBm`.

---

# 6. PHASE 4 — HARDWARE MODE DEVELOPMENT

Priority: CRITICAL FOR RESEARCH

Hardware mode must represent the physical LoRa network and actual observations.

It must not simply reuse the simulation controls with different labels.

## 6.1 Hardware discovery

Integrate the existing hardware-management infrastructure.

Support:

- Serial-port discovery.
- Manual serial-port selection.
- Compatible-device identification.
- Device information retrieval.
- Firmware information.
- Connection state.
- Disconnection handling.
- Reconnection where appropriate.
- Device capability discovery.

Preserve the existing confirmed Wio-E5 communication.

Do not implement a second independent serial communication system if one already exists.

## 6.2 Device registration

Introduce a device registration workflow.

Possible sequence:

```text
Discover Device
      |
      v
Connect Device
      |
      v
Retrieve Device Information
      |
      v
Inspect Capabilities
      |
      v
Assign Logical Role
      |
      v
Register in Hardware Topology
```

Allow the user to:

- Add a discovered device.
- Assign a name.
- Assign a logical node role.
- Associate it with a network or experiment.
- Add notes.
- Remove it from the current topology without deleting the device record.

Keep persistent device identity separate from temporary topology layout.

## 6.3 Distinguish hardware states

Use separate statuses for:

- Serial disconnected.
- Serial connected.
- Device responding.
- Device information retrieved.
- Radio configured.
- Radio listening.
- Packet received recently.
- Link observed.
- Communication timeout.
- Device offline.

A serial connection does not establish that a radio link exists.

Likewise, an observed packet does not necessarily prove bidirectional connectivity.

## 6.4 Physical network relationships

Support two distinct relationship types:

### Configured relationship

A user-defined or experiment-defined logical relationship between devices.

### Observed communication relationship

A relationship supported by actual packet records.

These must have different visual indicators and different data models.

Do not infer physical network relationships from USB connectivity or the presence of a device in the application.

## 6.5 Wio-E5 integration

Inspect the actual Wio-E5 adapter and firmware support.

Use verified supported operations.

Requirements:

- Read-only discovery by default.
- Capability-aware commands.
- Correct AT response parsing.
- Reliable serial communication.
- Explicit command timeouts.
- Clear unsupported-operation messages.
- No automatic configuration changes.
- No automatic RF transmission.

Do not assume that Wio-E5 firmware exposes arbitrary raw-LoRa functionality.

LoRaWAN and raw LoRa communication must remain distinct.

## 6.6 Hardware availability constraints

Current known hardware situation:

- One Wio-E5 development kit is currently available.
- Additional Wio-E5 Mini boards belong to other student groups.
- An ESP32 and Arduino Uno are available.
- The Nordic PPK2 is available for a separate power-profiling integration.

Therefore:

With one Wio-E5, validate:

- Serial communication.
- Device identification.
- Capability discovery.
- Supported configuration reads.
- Device registration.
- Hardware inspector.
- Read-only monitoring.
- Software integration.

When a second compatible LoRa radio is available, validate:

- Actual packet transmission.
- Actual packet reception.
- RSSI and SNR collection.
- PDR.
- Packet loss.
- Bidirectional communication.
- Application-level RTT.

Do not claim physical two-node functionality until it has actually been tested.

---

# 7. PHASE 5 — REAL-TIME PACKET AND LINK MONITORING

Priority: VERY HIGH

The topology must become a live monitoring interface rather than a static graph.

## 7.1 Packet integration

Integrate the existing packet subsystem.

Every relevant packet record should contain, where available:

- Packet ID.
- Sequence number.
- Source node.
- Destination node.
- Direction.
- Payload.
- Payload length.
- Timestamp.
- RSSI.
- SNR.
- Transmission status.
- Reception status.
- Experiment ID.
- Provenance.

Do not duplicate packet storage logic.

The topology should subscribe to the existing packet/event pipeline.

## 7.2 Packet animation

Implement packet-flow visualization.

Requirements:

- Animate a packet travelling along the relevant link.
- Use direction to determine movement.
- Distinguish TX and RX events.
- Show failed or timed-out operations distinctly.
- Support multiple simultaneous packet events.
- Avoid excessive animations when traffic is high.
- Allow animation to be disabled.
- Avoid unnecessary CPU consumption.

Clicking a packet event should open its corresponding packet details.

Do not animate a packet as successfully delivered merely because transmission was requested.

Distinguish:

- Transmission initiated.
- Transmission completed at sender.
- Packet received by destination.
- Acknowledgment received, if supported.

These are different events.

## 7.3 Link quality

Create a link-quality model.

Use available measurements such as:

- RSSI.
- SNR.
- PDR.
- Packet loss.
- Last-seen timestamp.

Allow the user to choose which metric controls link visualization.

Example visual states:

- Good.
- Degraded.
- Poor.
- Inactive.
- Unknown.

Use configurable thresholds.

Do not apply arbitrary universal RSSI thresholds without considering radio configuration, region, bandwidth and experiment context.

Unknown data must remain visually distinct from poor quality.

## 7.4 Historical link metrics

Record link measurements over time.

Provide:

- RSSI history.
- SNR history.
- PDR history.
- Packet-loss history.
- Link activity timeline.
- Last communication time.

Use the existing experiment and dataset systems where possible.

---

# 8. PHASE 6 — BOTTOM ACTIVITY PANEL

Priority: HIGH

Preserve the existing bottom panel and expand it.

Tabs:

1. Packet Stream.
2. Events.
3. Diagnostics.
4. Link Metrics.

## 8.1 Packet Stream

Display:

- Timestamp.
- Source.
- Destination.
- TX/RX.
- Sequence number.
- Payload length.
- RSSI.
- SNR.
- Status.

Add:

- Search.
- Node filtering.
- Direction filtering.
- Status filtering.
- Pause/resume.
- Auto-scroll.
- Expandable details.
- CSV export.

## 8.2 Events

Display:

- Device discovered.
- Device connected.
- Device disconnected.
- Node registered.
- Packet transmission.
- Packet reception.
- Communication timeout.
- Configuration change.
- Link degradation.
- Experiment start.
- Experiment completion.

Events must have timestamps and appropriate severity.

## 8.3 Diagnostics

Display:

- Serial communication errors.
- Device timeouts.
- Unsupported operations.
- Connection problems.
- Missing sequence numbers.
- Data validation errors.
- Stale device warnings.
- Simulator errors.
- Hardware capability limitations.

## 8.4 Link Metrics

Display historical and live communication statistics for selected links.

Ensure all metrics have clear units and provenance.

---

# 9. PHASE 7 — SIMULATION MODE IMPROVEMENTS

Priority: HIGH

Preserve all working simulation functionality.

Improve the simulation-specific experience.

## 9.1 Node management

Support:

- Add end node.
- Add gateway.
- Add relay.
- Remove node.
- Rename node.
- Configure node role.
- Configure node traffic.
- Configure node radio parameters.
- Configure node position.
- Select multiple nodes.

## 9.2 Traffic profiles

Preserve existing traffic profile settings and improve them.

Support:

- Transmission interval.
- Jitter.
- Packet loss.
- Payload size.
- Traffic generation.
- Node-specific settings.
- Repeated transmission.
- Simulation duration.

Validate values and prevent invalid configuration states.

## 9.3 Simulation metrics

Display:

- Packets generated.
- Packets transmitted.
- Packets received.
- Packet loss.
- PDR.
- Throughput.
- Latency.
- Jitter.
- Airtime.
- Collision count, if supported by the simulation model.
- Node activity.

Ensure calculations use the actual simulation event data.

## 9.4 Simulation controls

Add or improve:

- Start.
- Pause.
- Resume.
- Stop.
- Reset.
- Step simulation, if practical.
- Simulation speed.
- Random seed.
- Reproducible runs.

## 9.5 Simulation and hardware separation

Hardware mode must not expose simulation-only controls such as artificial packet loss and jitter.

Simulation mode may expose these controls, but must label their effects as simulated.

Use a clear operational mode state rather than relying only on UI visibility.

---

# 10. PHASE 8 — TOPOLOGY PERSISTENCE AND EXPERIMENT INTEGRATION

Priority: HIGH

Users must be able to save and restore topology configurations.

## 10.1 Topology persistence

Save:

- Topology ID.
- Topology name.
- Topology type.
- Node IDs.
- Node roles.
- Node positions.
- Link relationships.
- Layout settings.
- Visual configuration.
- Creation timestamp.
- Update timestamp.

Separate visual layout from actual hardware configuration.

Saving a visual topology must not automatically change physical device settings.

## 10.2 Layout management

Support:

- Save layout.
- Load layout.
- Duplicate layout.
- Rename layout.
- Delete layout, with confirmation.
- Restore default layout.

Preserve stable node identifiers.

## 10.3 Experiment integration

Associate topology configurations with experiments.

Record:

- Topology snapshot.
- Device list.
- Node relationships.
- Radio settings.
- Packet records.
- Link metrics.
- Environmental metadata.
- Experiment timestamp.
- Data provenance.

Allow users to compare saved experiment topologies.

Never overwrite original experiment records silently.

---

# 11. PHASE 9 — PHYSICAL DEPLOYMENT VIEW

Priority: FUTURE ENHANCEMENT

Add an optional deployment-oriented view.

This is separate from the normal graph layout.

Support:

- User-entered physical coordinates.
- Distance between nodes.
- Node height.
- Antenna information.
- Indoor/outdoor classification.
- Line-of-sight information.
- Deployment notes.

Allow users to record physical measurements independently of canvas positions.

If map visualization is not part of the current architecture, keep this phase optional.

Do not infer GPS coordinates from topology layout.

---

# 12. PHASE 10 — USER INTERFACE AND EXPERIENCE

Improve the existing interface while preserving radwio's design language.

## 12.1 Preserve the existing layout

Keep:

- Left navigation.
- Central topology canvas.
- Right inspector.
- Bottom activity panel.
- Simulation/Hardware mode selector.

Improve spacing, readability and interaction consistency.

## 12.2 Hardware and simulation mode indicators

Make the active mode immediately recognizable.

Hardware mode should indicate:

- Physical hardware.
- Connected device count.
- Actual communication status.
- Hardware warnings.

Simulation mode should indicate:

- Virtual network.
- Active simulation state.
- Simulation time.
- Simulation seed.

Never use identical status indicators for fundamentally different states.

## 12.3 Responsive panels

Allow:

- Collapsing the inspector.
- Resizing side panels.
- Expanding the topology canvas.
- Resizing the activity panel.
- Preserving panel sizes between sessions, if supported.

## 12.4 Accessibility and visual clarity

Ensure:

- Readable node labels.
- Adequate text contrast.
- Clear status indicators.
- Consistent iconography.
- Useful tooltips.
- Distinct selection states.
- No overlapping labels where reasonably avoidable.

Preserve compatibility with both Light Mode and Dark Mode.

---

# 13. PHASE 11 — ARCHITECTURE AND DATA MODEL

Do not create an entirely new architecture if the existing radwio code already provides equivalent abstractions.

The following is the target logical design.

## 13.1 Core topology models

Consider models equivalent to:

```rust
struct Topology {
    id: TopologyId,
    name: String,
    topology_type: TopologyType,
    nodes: Vec<TopologyNode>,
    links: Vec<TopologyLink>,
}

struct TopologyNode {
    id: NodeId,
    name: String,
    role: NodeRole,
    position: WorldPosition,
    source: NodeSource,
}

struct TopologyLink {
    id: LinkId,
    source: NodeId,
    destination: NodeId,
    direction: LinkDirection,
    relationship: LinkRelationship,
}
```

Adapt naming, types and serialization to the existing project.

## 13.2 Separate logical and physical data

Maintain distinct concepts:

- Persistent device identity.
- Topology node identity.
- Visual position.
- Physical deployment position.
- Configured relationship.
- Observed communication relationship.
- Current connection state.
- Historical link measurements.

Do not combine these into one overloaded model.

## 13.3 Provenance-aware metrics

Consider a common measurement structure:

```rust
enum MeasurementSource {
    Measured,
    Simulated,
    Inferred,
}
```

Each metric should also retain appropriate metadata, such as:

- Timestamp.
- Source device.
- Experiment ID.
- Measurement method.
- Units.
- Validity.

Reuse existing provenance models if already present.

## 13.4 Shared visualization engine

Both modes should use the same topology renderer.

The data source must remain separate:

```text
                 Topology UI
                      |
             Shared Graph Renderer
                      |
              Topology View Model
                      |
             Mode-specific Adapter
                 /          \
                /            \
          Simulation        Hardware
          Data Source       Data Source
```

This avoids duplicating the topology rendering system.

It also prevents hardware and simulation states from becoming accidentally mixed.

---

# 14. PHASE 12 — PERFORMANCE AND SCALABILITY

The topology should remain responsive as network size increases.

Optimize for:

- Dozens of nodes.
- Hundreds of nodes where practical.
- Multiple links per node.
- Continuous packet activity.
- Repeated metric updates.
- Historical data.

Requirements:

- Avoid unnecessary full graph reconstruction every frame.
- Avoid unnecessary allocations during rendering.
- Avoid blocking the UI thread.
- Batch or limit expensive rendering operations.
- Decouple telemetry updates from frame rendering.
- Avoid retaining unbounded packet animations.
- Provide sensible limits for visible packet history.
- Use efficient node and link lookup structures.

Measure performance before introducing complex optimization.

Do not compromise correctness for premature optimization.

---

# 15. PHASE 13 — TESTING AND VALIDATION

This is mandatory.

A successful build alone is not sufficient.

## 15.1 Unit tests

Test:

- Topology models.
- Node registration.
- Link relationships.
- Coordinate conversions.
- Pan and zoom.
- Node dragging.
- Gateway rendering position.
- Hit-testing.
- Automatic layouts.
- Link metric calculations.
- PDR.
- Packet-loss calculations.
- Stale-link detection.
- Persistence.
- Provenance handling.

## 15.2 Interaction tests

Verify:

- Selecting a gateway.
- Selecting an end node.
- Selecting a relay.
- Selecting a link.
- Panning the canvas.
- Dragging nodes.
- Zooming.
- Zooming after panning.
- Dragging after zooming.
- Resizing the window.
- Collapsing panels.
- Switching modes.
- Switching screens.
- Saving and restoring layouts.

## 15.3 Simulation tests

Verify:

- Creating a star network.
- Adding nodes.
- Adding relays.
- Starting simulation.
- Pausing simulation.
- Resuming simulation.
- Stopping simulation.
- Resetting simulation.
- Packet generation.
- Packet loss.
- Metric calculations.
- Reproducible runs.

## 15.4 Hardware tests

Use mock adapters for automated tests.

Verify:

- Device discovery integration.
- Device registration.
- Connection-state handling.
- Packet event processing.
- Device disconnection.
- Unsupported capability handling.
- Missing metric handling.
- Hardware event propagation.

Physical tests should be separately documented.

## 15.5 Regression tests

Verify that existing radwio functionality remains operational.

In particular:

- Existing Wio-E5 serial communication.
- Existing hardware adapter.
- Existing simulator.
- Existing packet-analysis functionality.
- Existing experiment management.
- Existing dataset functionality.
- Existing theme system.
- Existing application navigation.

## 15.6 Build validation

Run:

```bash
cargo fmt --check
cargo check --workspace
cargo build --workspace
cargo build --release --workspace
cargo test --workspace
```

Run existing Clippy checks where configured.

Fix regressions introduced by the implementation.

Do not remove failing tests to obtain a passing result.

---

# 16. IMPLEMENTATION ORDER

Implement the project in the following order.

| Phase | Work | Priority |
|---|---|---|
| 0 | Repository and architecture audit | P0 |
| 1 | Coordinate-system and canvas bug fixes | P0 |
| 2 | Canvas interactions and rendering improvements | P0 |
| 3 | Node and link inspectors | P1 |
| 4 | Hardware discovery and topology integration | P1 |
| 5 | Real-time packet and link monitoring | P1 |
| 6 | Activity panel improvements | P1 |
| 7 | Simulation enhancements | P1 |
| 8 | Topology persistence and experiments | P1 |
| 9 | Physical deployment view | P3 |
| 10 | UI/UX improvements | P1 |
| 11 | Data model and architecture consolidation | Throughout |
| 12 | Performance and scalability | P2 |
| 13 | Testing, regression and final validation | Every phase |

Do not implement everything in a single large code change.

Complete and verify each logical phase before proceeding.

---

# 17. ACCEPTANCE CRITERIA

The Network Topology module is considered successfully upgraded when all applicable criteria are satisfied.

## Canvas

- Gateway and all nodes move consistently during panning.
- All world-space objects share one coordinate system.
- Zooming preserves relative positions.
- Mouse-centered zoom works.
- Node dragging works at different zoom levels.
- Links remain attached to nodes.
- Hit-testing works.
- Fit-to-screen works.
- Layout can be saved and restored.

## Visualization

- Gateway, end nodes and relays are distinguishable.
- Links communicate their state.
- Selected nodes and links have clear inspector views.
- Packet events can be visualized.
- The canvas remains readable at larger network sizes.

## Hardware

- Physical devices can be discovered through existing hardware infrastructure.
- Compatible devices can be registered in a topology.
- Hardware state is represented accurately.
- Actual packet records can update the topology.
- Link metrics use real recorded data.
- Unknown measurements are not fabricated.
- Hardware limitations are visible.

## Simulation

- Existing simulation functionality remains operational.
- Virtual nodes and links work.
- Traffic profiles work.
- Simulation metrics are correct.
- Packet activity is visualized.
- Simulation results remain distinguishable from hardware results.

## Integration

- Topology can be associated with experiments.
- Layouts can be saved and restored.
- Packet and event records are consistent with existing application models.
- No duplicate serial communication architecture is introduced.
- No unrelated application features regress.

---

# 18. CODING AGENT EXECUTION RULES

Follow these rules throughout implementation.

1. Inspect existing code before modifying it.
2. Reuse existing models and services.
3. Do not duplicate working functionality.
4. Identify the root cause of the current canvas bug.
5. Do not apply visual workarounds instead of fixing coordinate transformations.
6. Do not rewrite the entire topology module unnecessarily.
7. Preserve working simulation behavior.
8. Preserve confirmed Wio-E5 communication.
9. Keep hardware and simulation data separate.
10. Do not invent hardware capabilities or AT commands.
11. Do not claim physical communication without actual validation.
12. Do not expose simulation-only controls in hardware mode.
13. Do not interpret canvas coordinates as physical distances.
14. Do not block the UI thread with hardware operations.
15. Add tests for every significant change.
16. Preserve Light Mode and Dark Mode compatibility.
17. Update documentation as implementation progresses.
18. Report incomplete work honestly.

When a feature depends on unavailable physical hardware, implement the software architecture and mock tests where possible, then mark physical validation as pending.

Do not delay unrelated software development because a second Wio-E5 board is unavailable.

---

# 19. REQUIRED DOCUMENTATION

Create or update:

- `docs/TOPOLOGY_IMPLEMENTATION_AUDIT.md`
- `docs/TOPOLOGY_ARCHITECTURE.md`
- `docs/TOPOLOGY_USER_GUIDE.md`
- `docs/TOPOLOGY_HARDWARE_VALIDATION.md`

Document:

- Existing implementation.
- Architecture decisions.
- Coordinate transformation model.
- Node and link models.
- Simulation integration.
- Hardware integration.
- Data provenance.
- User interactions.
- Test results.
- Hardware limitations.
- Outstanding issues.

Avoid creating redundant documents if equivalent documentation already exists; update existing files instead.

---

# 20. FINAL DELIVERY REPORT

When implementation is complete, provide:

## A. Summary

Explain what was improved and what remains incomplete.

## B. Original Canvas Bug

- Root cause.
- Files changed.
- Fix applied.
- Tests demonstrating the fix.

## C. Canvas Improvements

List completed interaction and visualization improvements.

## D. Hardware Mode

List implemented hardware capabilities and actual physical validation results.

## E. Simulation Mode

List improvements and regression results.

## F. Node and Link Inspectors

Document supported fields and metrics.

## G. Packet Monitoring

Explain packet event integration and visualization.

## H. Testing

Provide exact commands and results.

## I. Hardware Validation

Separate:

- Mock-tested.
- Software-tested.
- Physically tested.
- Hardware-unverified.

## J. Changed Files

List important additions, modifications and deletions.

## K. Remaining Work

Identify all incomplete features, known limitations and suggested next steps.

Include screenshots of:

1. Full Network Topology in Simulation mode.
2. Full Network Topology in Hardware mode.
3. Selected gateway inspector.
4. Selected end-node inspector.
5. Selected link inspector.
6. Packet activity panel.
7. Light Mode.
8. Dark Mode.

Do not use fabricated data in screenshots without clearly identifying it as simulation or demo data.

---

# FINAL PRODUCT VISION

The finished radwio Network Topology module should function as a professional LoRa network visualization and monitoring console.

It should combine:

- Interactive network topology visualization.
- Accurate node and link management.
- Virtual multi-node simulation.
- Physical device discovery.
- Real-time packet monitoring.
- Link-quality analysis.
- Network diagnostics.
- Experiment integration.
- Reproducible topology configurations.

The central objective is not simply to make the topology look better.

It must become a technically reliable tool that allows a researcher to build a virtual network, configure a physical network, observe communication, analyze network performance and preserve experimental results within one application.

**Prioritize correctness, hardware accuracy, reproducibility and reliability over decorative UI features.**