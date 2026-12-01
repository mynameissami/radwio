# radwio — Software Architecture Document (SAD)

Version: 0.2 — updated for Research Suite Phase 0 audit.  
Audit snapshot: commit `e0b41c0`. Historical workspace structure is unchanged; this document now records current boundaries, known gaps, and reuse seams for the research suite.

## 1. Architectural Approach

radwio uses a layered, decoupled Rust workspace. Domain entities and rules live in a pure crate; simulation, hardware, storage, analytics, and import are independently testable libraries; `radwio-ui` renders views and widgets; `radwio-app` is the composition root that owns native startup, worker threads, channels, and report export helpers.

Research-suite rule: extend these existing layers rather than introducing parallel foundations. `WireFrame`, `DeviceAdapter`, the AT safety classifier, `RadioConfiguration`, `ExperimentRepository`, `PacketStats`, and shared UI widgets are the intended seams.

```mermaid
graph TD
    App["radwio-app<br/>binary, worker wiring, exports"]
    Worker["SimulationWorker<br/>simulation + hardware threads"]
    UI["radwio-ui<br/>egui views and widgets"]
    Sim["radwio-simulation<br/>discrete-event engine"]
    Store["radwio-storage<br/>SQLite persistence"]
    Analytics["radwio-analytics<br/>metrics"]
    Hw["radwio-hardware<br/>serial, safety, adapters"]
    Import["radwio-import<br/>PPK2 CSV"]
    Domain["radwio-domain<br/>pure entities and rules"]

    App --> UI
    App --> Worker
    Worker --> Sim
    Worker --> Hw
    Worker --> Store
    UI --> Domain
    UI --> Analytics
    UI --> Import
    Sim --> Domain
    Store --> Domain
    Analytics --> Domain
    Hw --> Domain
    Import --> Domain
```

Boundary intent:

- `radwio-domain` must remain free of I/O, UI, serial, and database concerns.
- Core libraries depend only on `radwio-domain`; they do not depend on each other.
- `radwio-ui` may reference library types for rendering, but new domain logic belongs in libraries.
- `radwio-app` owns cross-cutting orchestration and is the only crate that creates native windows or worker threads.

---

## 2. Concurrency Model

The UI thread remains responsible for egui frame loop, input, and rendering. Compute-heavy simulation, serial I/O, and SQLite work are handled off the UI thread.

- **UI thread**: `RadwioApp`, views, widgets, canvas painting, and command dispatch.
- **Worker owner**: `SimulationWorker::spawn` creates command/response channels and owns background execution.
- **Simulation thread**: owns `SimulationEngine`, `VirtualTime`, `EventScheduler`, and deterministic stepping.
- **Hardware thread**: owns `DeviceAdapter` state, discovery, connect/disconnect, AT command execution, RX polling, and logging.
- **Channel communication**: `crossbeam_channel::unbounded` carries `WorkerCommand` and `WorkerResponse`.

Current command families:

| Family | Examples |
|---|---|
| Simulation | `Step`, `AdvanceTime`, `BatchRun`, `Reset`, `Reseed`, `InjectPacket`, `UpdateTopology`, `UpdateSimConfig` |
| Hardware | discovery, connect/disconnect, send AT command, clear logs, region/antenna confirmation |
| Storage | save/load experiments, update notes, refresh experiments, save/import/delete power datasets |

Research-suite implication: device management, packet lifecycle, diagnostics, and session-log features should extend the existing worker protocol. Do not create a second concurrency model.

---

## 3. Crate Breakdown

### 1. `radwio-domain`

Pure entities and rules, with no workspace dependencies.

- `Node`, `NodeId`, `NodeRole`, `NodeStatus`
- `RadioConfiguration`, `RegionalBand`, `calculate_time_on_air_ms`
- `Packet`, `PacketHeader`, `PacketId`, `PacketStatus`
- `WireFrame v1`, `WireFlags`, `crc16_ccitt`, hex codec
- `NetworkTopology`, `NetworkLink`, BFS `next_hop_toward_gateway`
- `SimulationEvent`, `SimulationEventRecord`
- `Experiment`, `DataSource`

P0-0 addressed `Inferred` provenance and packet-level provenance. Remaining gaps: no typed sensor/telemetry model, no named radio profile, and `RegionalBand` lacks `IN865`/`CN470` despite UI entries.

### 2. `radwio-simulation`

- `VirtualTime`: discrete simulation clock.
- `EventScheduler`: priority queue of scheduled actions.
- `ChannelModel`: drop decisions, sensitivity, RSSI/SNR estimation, collision overlap.
- `SimulationEngine`: deterministic orchestration, ACK/retry handling, duplicate filter, duty-cycle deferral, mesh forwarding.

Phase 0 gap: simulator payloads are strings, not `WireFrame`; traffic generation is periodic-only; no explicit congestion metric, metric time series, node recovery, or typed telemetry.

### 3. `radwio-storage`

- `DatabaseManager`: file-based or in-memory SQLite with WAL.
- `migrations`: `001_initial_schema` and `002_power_datasets`.
- `ExperimentRepository`: experiments, topologies, packets, notes, power datasets.

Phase 0 gap: `simulation_events` table exists but has no repository API; no packet correlation columns, no experiment archive/delete/status, no config diff, and no library exporter. Packet provenance is now persisted via `003_packet_provenance` (`packets.source`).

### 4. `radwio-analytics`

- `PacketStats`: transmitted/received/lost/collided counts, PDR, latency, airtime.
- `LossBreakdown`, `NodeAnalytics`, `NetworkAnalytics`.
- `HilComparison`: sim-vs-hardware RSSI/SNR comparison type.

Phase 0 gap: no throughput, utilization, percentiles, or time series; PDR counts retries/hops; most derived metrics still inherit their input source instead of being labelled inferred. The Reports HIL path now validates independent simulated/hardware provenance and labels its output `Inferred`.

### 5. `radwio-hardware`

- `discover_serial_ports`: Linux `/sys/class/tty` and Windows COM enumeration.
- `DeviceAdapter`, `SerialWioE5Adapter`, `MockWioE5Adapter`.
- POSIX and Windows serial transports.
- `HardwareCommand`, `CommandSafety`, `classify_wio_e5_command`.
- `parse_wio_e5_response`, `decode_hex_bytes`, `parse_unsolicited_rx_frames`.
- `HardwareLogEntry`, `HardwareSessionLog`.

Phase 0 gap: no typed capability model; `PortDiscovered` and `Error` states are never assigned; `RFReady` is now backend-derived and enforced; durable session logs are wired; stale RSSI/SNR can leak; hardware TX has no packet lifecycle; self-test/TXCW are missing.

### 6. `radwio-import`

- `PowerSample`, `PPK2Dataset`, `parse_csv_with_metadata`.
- Charge/energy integration, window stats, normalized waveform.

Phase 0 gap: no quote-aware CSV, strict header validation, voltage samples, monotonic-time validation, or row-rejection report. Battery estimation is currently UI-local.

### 7. `radwio-ui`

- `Theme`: engineering dark palette.
- `NavigationSidebar`, `TopToolbar`, `RightInspector`.
- Views: Dashboard, Topology, Simulator, Packet Analyzer, Hardware, Experiments, Power Analysis, Reports, Settings.
- Widgets: `HeroStatTile`, `DeviceStatusWidget`, `LivePacketStreamWidget`, `PerformanceMetricsChart`, `QuickControlsGrid`, `RecentActivityWidget`, `PowerWidget`, `TopologyCanvasWidget`, `draw_sparkline`, `stat_tile`.
- Components: `HexViewer`, `SignalMeter`, `MetricTile`, badges/pills/cards.
- `BottomPanel` with packet/event/diagnostics tabs is wired into `RadwioApp` as a resizable bottom panel and follows the active mode.

Roadmap coverage: Dashboard, Packet Analyzer, Network Simulator, Experiments, Power Profiler, and Reports are implemented; Devices, Radio Configuration, Tests & Diagnostics, and Terminal are partial; Sensors, LoRaWAN, and Help & Documentation are missing.

### 8. `radwio-app`

- Native `eframe::run_native` runner.
- Platform-aware SQLite path resolution with `RADWIO_DB` override.
- Worker channels and background threads.
- App state for simulation, hardware, PPK2 datasets, experiments, selections, and exports.
- CSV/Markdown/JSON export helpers.

Phase 0 gap: export helpers are app-local. CSV now includes explicit provenance columns, and the HIL report path receives valid independent inputs.

---

## 4. Provenance Architecture

### 4.1 Required taxonomy

| Class | Definition | Current code | Target |
|---|---|---|---|
| **Measured** | Observed from real hardware or instrument file | `Hardware`, `ImportedMeasurement` | Preserve as measured with session/file lineage |
| **Simulated** | Generated by the discrete-event engine | `Simulation` | Preserve as simulated with seed/config lineage |
| **Inferred** | Derived by analytics, estimation, or fitting | Missing | Add explicitly; retain source lineage |

Derived analytics must not be labeled measured merely because their input was measured. Predicted RSSI/SNR, battery-life estimate, throughput, utilization, and sim-vs-hardware deltas are inferred outputs.

### 4.2 Current representation

- Experiment-level source is stored as `experiments.source_type`.
- `SimulationEventRecord` has `source_category`.
- `NetworkAnalytics` stores a `DataSource` argument copied from input.
- `Packet` and the `packets` table have no provenance field.

### 4.3 Target boundary

```text
Measured or Simulated input -> explicit derivation step -> Inferred result + source lineage
```

Unknown values remain `None`. Do not synthesize RSSI, SNR, node IDs, ACKs, timestamps, or packet endpoints.

---

## 5. Hardware Safety Architecture

The safety model is command-centric:

1. `classify_wio_e5_command` assigns a `CommandSafety` tier.
2. Prohibited commands are rejected.
3. RF-guarded commands require explicit UI confirmation; RF transmission is additionally rejected by the backend unless the device is `RFReady` (verified antenna + supported/matching band).
4. `DeviceAdapter` performs the actual transport operation.
5. Logs record command, response, and safety decision.

Research-suite target:

- Add a typed runtime capability model; unsupported commands are disabled with a reason.
- Centralize connection transitions so `PortDiscovered` and `Error` are real states.
- Extend the RF gate with validated frequency/power limits and radio profiles.
- Use `HardwareSessionLog` as the durable identity for a hardware measurement session.
- Never perform factory reset, flashing, firmware changes, or automatic RF transmission.

---

## 6. Runtime Data Flows

### 6.1 Simulation

```mermaid
flowchart LR
    UI["SimulatorView / Dashboard"] -->|WorkerCommand| Worker["SimulationWorker"]
    Worker --> Engine["SimulationEngine"]
    Engine -->|Packet + EventRecord| State["App state"]
    State --> Analytics["PacketStats / NetworkAnalytics"]
    State --> Analyzer["Analyzer / Reports"]
    State --> Store["ExperimentRepository"]
```

All values on this path are `Simulated`; derived metrics from these packets are `Inferred`.

### 6.2 Hardware

```mermaid
flowchart LR
    UIH["HardwareView / Terminal"] -->|WorkerCommand| HWThread["Hardware thread"]
    HWThread -->|DeviceAdapter| Adapter["Serial or Mock adapter"]
    Adapter -->|AT response / RX frame| Parser["Response + frame parsers"]
    Parser -->|HardwareRxFrame| Packets["frames_to_packets"]
    Packets --> State["App state"]
    State --> Analytics["PacketStats / NetworkAnalytics"]
    State --> Report["Analyzer / Reports"]
```

Real adapter values are `Measured`. Mock adapter values are test fixtures only. Current blockers: no TX packet record, no TX↔RX correlation, equal synthetic timestamps, and default radio config on RX conversion.

### 6.3 PPK2 power data

```text
PPK2 CSV -> radwio-import -> PPK2Dataset -> PowerView / SavedPowerDataset / Reports
```

Imported samples are `ImportedMeasurement`; battery-life estimates are `Inferred`.

---

## 7. Persistence Boundaries

| Area | Owner | Current state | Required change |
|---|---|---|---|
| Experiments | `ExperimentRepository` | Metadata, source, config JSON, notes | Add archive/status, config diff, comparison model |
| Packets | `ExperimentRepository` | Packet log rows | Add provenance, correlation identity, session identity |
| Simulation events | schema only | Domain record exists, no repository API | Add save/load methods |
| Topologies | `ExperimentRepository` | JSON topology history | Add version/diff metadata |
| Power datasets | `ExperimentRepository` | `samples_json` mirror | Keep storage independent of import; use explicit typed mapping |
| Hardware sessions | worker-managed | JSON archives under `hardware_sessions/` | Add SQLite indexing and session replay/import |

Schema changes must be additive and preserve original experiment data.

---

## 8. UI Composition and Roadmap Modules

Current navigation sections: Dashboard, Topology, Simulator, Packet Analyzer, Hardware, Experiments, Power Analysis, Reports, Settings.

| Research module | Current implementation | Direction |
|---|---|---|
| Dashboard | `views/dashboard.rs` composing shared widgets | Add validated provenance labels |
| Devices | `views/hardware.rs`, `DeviceStatusWidget` | Add device registry/capabilities |
| Packet Analyzer | `views/analyzer.rs` | Add correlation and signal provenance |
| Radio Configuration | inspector, simulator, hardware gate | Extract shared profile widget |
| Network Simulator | `views/simulator.rs`, `views/topology.rs` | Add traffic/metrics depth |
| Tests & Diagnostics | wired `BottomPanel`, hardware terminal | Add guarded diagnostics commands |
| Sensors | missing | Add after typed telemetry model exists |
| Experiments | `views/experiments.rs` | Add event persistence and domain comparison |
| Power Profiler | `views/power.rs` | Harden parser and move estimates to library |
| LoRaWAN | missing | Research-only, separate from P2P |
| Terminal | inside `HardwareView` | Extract reusable component |
| Reports | `views/reports.rs`, app exporters | Provenance exports added; move exporters into a library |
| Help & Docs | docs on disk | Surface via links/view |

---

## 9. Known Phase 0 Gaps and Risks

1. ~~`Inferred` provenance is absent.~~ Addressed in P0-0.
2. ~~HIL RSSI/SNR comparison in Reports uses one active packet slice for both sides; it is not independent.~~ Fixed: independent slices, provenance validation, explicit unavailable state.
3. ~~`BottomPanel` is implemented but dead.~~ Fixed: wired as a resizable bottom panel.
4. ~~`RFReady` is never assigned and no backend RF gate exists.~~ Fixed: `RFReady` is backend-derived and RF TX is blocked until armed.
5. Hardware PDR/RTT are not meaningful until TX/RX correlation and real timestamps exist.
6. ~~Hardware session logs are not used.~~ Fixed: sessions are created, synced, finalized, archived, and summarized in the UI.
7. Radio profiles and region validation are missing or partial.
8. `IN865`/`CN470` UI options have no matching domain variants.
9. Sensor telemetry is an unlabeled formatted string.
10. PPK2 acquisition workflow remains unverified; CSV import is separate from probe support.

These items are tracked in `docs/research-suite/PHASE0_FEATURE_GAP_ANALYSIS.md` and `docs/research-suite/PHASE0_PRIORITIZED_BACKLOG.md`.

---

## 10. Verification Contract

Run from workspace root:

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo build --workspace
cargo build --release --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Automated tests use mocks for hardware. Real-device behaviour, two-device RTT/PDR, TXCW, and PPK2 acquisition require separate manual validation with explicit authorization and must not be inferred from passing unit tests.
