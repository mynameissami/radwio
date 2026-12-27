# radwio — Network Topology User Guide

## Canvas Navigation & Interaction

- **Pan:** Drag any empty canvas space (or middle-mouse drag). Gateway, end nodes, relays, links, and scale rings move together cleanly.
- **Zoom:** Scroll the mouse wheel over the canvas to zoom toward the cursor (`25%` to `400%`), or use `+` / `−`, `Fit`, `Reset`, `Center GW`, and `Center Sel` in the toolbar.
- **Move Nodes:** Drag any node directly (even if not previously selected). Enable **Snap** to snap coordinates to the background grid.
- **Multi-Select:** Hold `Shift` and click multiple nodes, or `Shift + Drag` on empty canvas to box-select and move a group together.
- **Inspect Links:** Click directly on any link line or link badge to inspect `Forward (A -> B)` and `Reverse (B -> A)` statistics independently.
- **Distance Ruler:** Toggle **Measure** and drag between two points to inspect visual canvas units (`u`). Visual canvas distance never substitutes for physical distance.

## Auto Layout & Named Layouts

- **Auto Layout ▾:** Choose **Star Arrangement**, **Circular Arrangement**, or **Force-Directed Relaxation**. Your previous manual coordinates are snapshotted automatically so **Restore Manual Positions** reverts cleanly.
- **Layouts ▾:** Save named layouts to SQLite (`Save Current Layout`), load, duplicate, delete (with confirmation), or switch between Simulation Star/Mesh presets.

## Physical Deployment Metadata

Toggle **Physical** in the topology toolbar to record manually measured physical site coordinates `(X m, Y m)`, antenna height `(m)`, environment (`Indoor`/`Outdoor`/`Mixed`), line-of-sight status, and antenna notes per node. Physical distance to the gateway is computed solely from entered physical coordinates and displays `Not measured` until both nodes have physical coordinates.

## Hardware Mode Registration

When top-bar mode is set to **Hardware**:

1. Click **Scan Ports** or open **Register Device ▾** to select a discovered serial port (e.g., `/dev/ttyUSB0`), assign a label and logical role (`Gateway`, `End Node`, `Relay`, `Unknown Device`), and add it to the hardware topology.
2. Persistent device records can be hidden/placed (`Hide` / `Place`) or removed (`Forget`) without losing simulation topologies.
3. Solid vs dashed edges distinguish **Observed RF** links (backed by actual packets) from **Configured** logical links.

## Bottom Activity Panel

- **Packet Stream:** Search payload/ID/seq, filter by Node, Direction (`Uplink`/`Downlink`), and Status, **Pause/Resume** live table updates, toggle **Auto-scroll**, expand row details (`+`), or **Export CSV**.
- **Events:** Discrete simulation and hardware packet/state events with timestamps and severity tags.
- **Diagnostics:** Aggregated runtime, serial, AT error, unsupported firmware, missing sequence gap, and stale-link warnings.
- **Link Metrics:** Tabular view of every directional link with explicit provenance and units; click a link row to open it in the Right Inspector.

## Light Mode & Dark Mode

Switch live between **Dark Instrument** and **Light Daylight** in **Settings → Visual Theme** (persisted across restarts in `settings.json`). Both themes share the centralized `Theme` token palette across canvas, inspectors, charts, and activity tables.
