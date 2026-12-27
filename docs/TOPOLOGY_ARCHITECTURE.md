# radwio — Network Topology Architecture

This document describes the upgraded Network Topology architecture across `radwio-domain`, `radwio-analytics`, `radwio-storage`, `radwio-ui`, and `radwio-app`.

---

## 1. Unified Viewport Coordinate System (`radwio-ui/src/views/topology_canvas.rs`)

All world-space topology primitives — Gateway, End Nodes, Relays, Unknown devices, links, directional arrowheads, packet pulses, coverage/scale rings, crosshairs, background grid, box-select marquee, and measurement rulers — use a single `ViewportTransform`:

```text
world_to_screen(origin, world) = origin + pan + world * zoom
screen_to_world(origin, screen) = (screen - origin - pan) / zoom
```

- **Bounds:** `zoom` is clamped to `[0.25, 4.0]`.
- **Cursor-Centered Zoom:** `zoom_around_screen_point` computes `world_under_cursor` before scaling, updates `zoom`, and solves for `pan` so the world coordinate beneath the cursor stays invariant.
- **Explicit Interaction State (`CanvasInteractionState`):** Pointer press resolves hit priority unambiguously in world space before dragging:
  1. `MeasuringDistance` (when Measure tool active)
  2. `DraggingNode { node_id, drag_offset_world }` (zoom-compensated circular hit target `max(base_radius, 16 / zoom)`)
  3. Link selection (`hit_test_link` with perpendicular segment distance `<= 8.5px`)
  4. `BoxSelecting` (Shift + drag empty canvas)
  5. `Panning { last_pointer_pos }` (drag empty canvas or middle-drag)

This eliminates the previous bug where dragging empty canvas dragged `*selected_node_id` and nodes/rings desynced from gateway movement.

---

## 2. Mode & Data Provenance Separation

`RadwioApp` maintains **two separate topology instances** using shared data models (`NetworkTopology`) and the shared renderer (`TopologyView`):

- **`self.topology`** (`DataSource::Simulation`): Virtual nodes, Star/Mesh auto-routing, simulated traffic profiles, and `SimulationEngine` packet/event history.
- **`self.hw_topology`** (`DataSource::Hardware`): Physical devices registered via `RegisteredHardwareDevice` or discovered serial ports (`/dev/ttyUSB*`), with `Configured` links (user-defined relationships) visually dashed and distinct from `Observed` RF links (created/updated only upon real `WorkerResponse::HardwareRxPackets`).

Simulation-only parameters (`tx_interval_secs`, `tx_jitter_secs`, `packet_loss_rate`, `payload_size_bytes`, `repeated_tx_enabled`) are strictly hidden in `RightInspector` when `!is_simulation_mode`.

---

## 3. Directional Link Analytics (`radwio-analytics/src/lib.rs`)

`LinkAnalyticsSnapshot::compute(...)` computes per-direction metrics (`LinkId(source, destination)`) strictly matching `expected_source`:

- Forward (`A -> B`) and Reverse (`B -> A`) directions remain completely independent.
- Missing metrics remain `None` (`MetricAvailability::NotMeasured` / `Unknown`), rendered as `Not measured` or `—` rather than invented zeros.
- Supports configurable quality visualization (`PDR`, `RSSI`, `SNR`, `PacketLoss`) with radio-sensitivity-aware thresholds (`LinkQualityThresholds`) and stale-link detection (`is_stale`).

---

## 4. Persistence (`radwio-storage`)

SQLite migration `004_topology_layouts_and_devices` adds:

- `topology_layouts`: Stores named `SavedTopologyLayout` JSON snapshots independently of running experiments.
- `registered_hardware_devices`: Stores persistent physical device identities (`RegisteredHardwareDevice`) separately from temporary 2D canvas positions (`in_topology`, `assigned_node_id`).
- `topologies`: Continues storing per-experiment topology snapshots, now queried via `list_experiment_topologies()` for side-by-side comparison in `ExperimentsView` and saved separately for Simulation vs Hardware experiments.
