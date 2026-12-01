# Research Suite Phase 0 — Dependency Map

Audit snapshot: commit `e0b41c0`. This map describes the current workspace and the dependency boundaries the research suite must preserve.

## 1. Workspace members

`cargo metadata --no-deps` reports 8 workspace members:

```text
radwio-domain      -> (no radwio-* dependencies)
radwio-analytics   -> radwio-domain
radwio-hardware    -> radwio-domain
radwio-import      -> radwio-domain
radwio-simulation  -> radwio-domain
radwio-storage     -> radwio-domain
radwio-ui          -> radwio-analytics, radwio-domain, radwio-hardware,
                      radwio-import, radwio-simulation, radwio-storage
radwio-app         -> radwio-analytics, radwio-domain, radwio-hardware,
                      radwio-import, radwio-simulation, radwio-storage, radwio-ui
```

```mermaid
graph TD
    Domain[radwio-domain<br/>pure entities and rules]
    Analytics[radwio-analytics<br/>metrics]
    Hardware[radwio-hardware<br/>serial and safety]
    Import[radwio-import<br/>PPK2 CSV]
    Sim[radwio-simulation<br/>discrete-event engine]
    Store[radwio-storage<br/>SQLite]
    UI[radwio-ui<br/>egui views and widgets]
    App[radwio-app<br/>binary and worker wiring]

    Analytics --> Domain
    Hardware --> Domain
    Import --> Domain
    Sim --> Domain
    Store --> Domain
    UI --> Domain
    UI --> Analytics
    UI --> Hardware
    UI --> Import
    UI --> Sim
    UI --> Store
    App --> Domain
    App --> Analytics
    App --> Hardware
    App --> Import
    App --> Sim
    App --> Store
    App --> UI
```

Boundary intent:

- `radwio-domain` remains pure and hardware-free.
- Core libraries depend only on `radwio-domain`; they do not depend on each other.
- `radwio-ui` is presentation-oriented but currently imports all libraries, so it must not become a place for new domain logic.
- `radwio-app` is the composition root and owns worker/channel wiring, DB path resolution, and report export helpers.

## 2. External dependency inventory

### 2.1 Shared workspace dependencies

| Dependency | Used for | Notes |
|---|---|---|
| `serde`, `serde_json` | Serializable domain/analytics/config/report data | `derive` enabled |
| `chrono` | Timestamps and report metadata | `serde` enabled |
| `uuid` | Experiment/dataset identity | `v4`, `serde` |
| `thiserror` | Typed errors across crates | |
| `tracing`, `tracing-subscriber` | Diagnostics/logging | subscriber initialized in app |
| `crossbeam-channel` | UI/worker command and response channels | unbounded channels today |
| `rand`, `rand_chacha` | Deterministic simulation randomness | seed is user-controlled |
| `rusqlite` | SQLite persistence | `bundled` feature |
| `eframe`, `egui`, `egui_extras` | Desktop UI, tables, canvas rendering | Linux backends scoped per target |

### 2.2 Target-specific dependencies

| Target | Dependency | Purpose |
|---|---|---|
| Unix/Linux | `libc` in `radwio-hardware` | POSIX serial configuration and raw I/O |
| Windows | `serialport` in `radwio-hardware` | COM port enumeration/transport |
| Linux | `eframe` features `wayland`, `x11` in `radwio-app` | Native windowing backend |

No new dependency should be introduced if an existing crate already solves the problem. Capability discovery, radio profiles, provenance, and telemetry should be domain/hardware types, not new framework layers.

## 3. Runtime data flows

### 3.1 Simulation flow

```mermaid
flowchart LR
    UI[RadwioApp / SimulatorView] -->|WorkerCommand| Worker[SimulationWorker simulation thread]
    Worker -->|SimulationEngine| Engine[VirtualTime + EventScheduler + ChannelModel]
    Engine -->|Packet / SimulationEventRecord| State[App state]
    State --> Analytics[PacketStats / NetworkAnalytics]
    State --> Analyzer[Packet Analyzer / Dashboard / Reports]
    State --> Store[ExperimentRepository / SQLite]
```

Provenance: all values on this path are **Simulated**. If analytics derives new values from simulated inputs, those derived outputs are **Inferred** and must still state their simulated origin.

### 3.2 Hardware flow

```mermaid
flowchart LR
    UIH[HardwareView / Terminal] -->|WorkerCommand| HWThread[SimulationWorker hardware thread]
    HWThread -->|DeviceAdapter| Adapter[SerialWioE5Adapter or MockWioE5Adapter]
    Adapter -->|AT response / unsolicited RX| Parser[parse_wio_e5_response / parse_unsolicited_rx_frames]
    Parser -->|HardwareRxFrame| Frames[frames_to_packets]
    Frames -->|Packet| State[App state]
    State --> Analytics[PacketStats / NetworkAnalytics]
    State --> Analyzer[Packet Analyzer / Reports]
```

Provenance: values from a real adapter are **Measured / Hardware**. Values from `MockWioE5Adapter` are test fixtures and must never be presented as measured.

Current blockers on this path: no TX `Packet`, no TX↔RX correlation, default radio config on RX conversion, equal start/completion timestamps, and unused `HardwareSessionLog`. The `RFReady` gate is now enforced.

### 3.3 PPK2 flow

```mermaid
flowchart LR
    CSV[PPK2 CSV file] --> Import[radwio-import<br/>parse_csv_with_metadata]
    Import --> Dataset[PPK2Dataset]
    Dataset --> UI[PowerView waveform]
    Dataset --> Store[SavedPowerDataset / SQLite]
    Dataset --> Reports[ReportsView power card]
```

Provenance: imported instrument data is **Measured / ImportedMeasurement**. Battery-life estimates derived from it are **Inferred** and must be labeled as estimates.

### 3.4 Planned inferred flow

Derived analytics, model fitting, predicted RSSI/SNR, estimated battery life, and sim-vs-hardware deltas must pass through an explicit inferred-value boundary:

```text
Measured or Simulated input -> derivation -> Inferred result + source lineage
```

The current `NetworkAnalytics` stores a `DataSource` copied from input; this is not sufficient. `Inferred` and provenance lineage belong in the data model before advanced research metrics are trusted.

## 4. Concurrency and messaging

- UI thread: egui frame loop, widgets, input handling.
- Worker: `SimulationWorker::spawn` creates command/response channels and owns a simulation thread plus a hardware thread.
- Simulation commands: `Step`, `AdvanceTime`, `BatchRun`, `Reset`, `Reseed`, `InjectPacket`, `UpdateTopology`, `UpdateSimConfig`.
- Hardware commands: discovery, connect/disconnect, send AT command, clear logs, region/antenna confirmation.
- Storage commands: save/load experiments, update notes, refresh experiments, import/save/delete power datasets.
- Responses: updated simulation state, port list/connection state, device info, logs, errors, experiment lists, datasets.

Research-suite implication: new device management, packet lifecycle, diagnostics, and session-log commands should extend the existing `WorkerCommand`/`WorkerResponse` enums rather than adding a second concurrency model.

## 5. Persistence dependencies

Current SQLite schema areas:

| Table/area | Owner | Current use | Gap |
|---|---|---|---|
| `experiments` | `ExperimentRepository` | Metadata, source type, configuration JSON, notes | No archive/delete/status or config diff |
| `packets` | `ExperimentRepository` | Packet logs from simulation/hardware flow | No provenance column, no TX/RX correlation identity |
| `simulation_events` | schema exists | Event record type exists in domain | No repository save/load methods |
| `topologies` | `ExperimentRepository` | JSON topology history | No version/diff metadata |
| `power_datasets` | `ExperimentRepository` | `samples_json` mirror of `PPK2Dataset` | Storage crate cannot depend on import crate by design; typed mapping should be explicit |

Any schema migration must preserve existing files and original data. Additive columns/tables are preferred; do not rewrite historical measurements.

## 6. UI composition dependencies

Current navigation sections: Dashboard, Topology, Simulator, Packet Analyzer, Hardware, Experiments, Power Analysis, Reports, Settings.

Roadmap modules map to current code as follows:

| Roadmap module | Current home | Dependency note |
|---|---|---|
| Dashboard | `views/dashboard.rs` | Composes shared widgets; must label provenance |
| Devices | `views/hardware.rs`, `widgets/device_status.rs` | Needs device registry/capability model from hardware/domain |
| Packet Analyzer | `views/analyzer.rs` | Already consumes packet/analytics/domain types |
| Radio Configuration | `inspector.rs`, `views/simulator.rs`, `views/hardware.rs` | Needs shared profile type from domain |
| Network Simulator | `views/simulator.rs`, `views/topology.rs` | Owns simulation/worker controls |
| Tests & Diagnostics | `bottom_panel.rs` (wired), hardware terminal | Needs worker diagnostics commands |
| Sensors | none | Needs domain telemetry model first |
| Experiments | `views/experiments.rs` | Needs comparison/event persistence to deepen |
| Power Profiler | `views/power.rs` | Depends on import + storage |
| LoRaWAN | none | Research-only; must not be mixed with LoRa P2P measurements |
| Terminal | `views/hardware.rs` | Needs extraction into reusable component |
| Reports | `views/reports.rs`, app export helpers | Needs library exporter and valid HIL inputs |
| Help & Documentation | docs on disk | Needs in-app links/view only |

## 7. Test dependency map

| Test level | Location | Proves | Does not prove |
|---|---|---|---|
| Domain unit tests | `radwio-domain` wire/radio tests | Codec and radio math invariants | Hardware support |
| Hardware unit tests | `radwio-hardware/src/lib.rs` | Parser, safety classifier, mock lifecycle | Real serial/RF behaviour |
| Simulation tests | `radwio-simulation/src/lib.rs` | Determinism, loss/collision/retry/mesh logic | Physical propagation |
| Storage tests | `radwio-storage/src/lib.rs` | Migrations and CRUD | Event persistence or export correctness |
| Analytics tests | `radwio-analytics/src/lib.rs` | Stats and loss breakdown | HIL validity or throughput/utilization |
| Import tests | `radwio-import/src/lib.rs` | CSV scaling/integration | Electrical/probe acquisition |
| UI render tests | `radwio-ui/src/lib.rs` | Views/widgets render without panic | Visual correctness or user workflow |
| E2E test | `crates/radwio-app/tests/simulation_flow.rs` | Sim → analytics → SQLite → reload | Hardware or PPK2 flows |

Automated tests must use mocks/fakes for hardware. Real-device evidence requires a separate manual validation record with setup, firmware, region, antenna, and authorization details.

## 8. Build and release dependencies

- CI: `.github/workflows/ci.yml`, Ubuntu + Windows matrix; fmt, clippy `-D warnings`, tests, debug release build artifacts.
- Release: `.github/workflows/release.yml`, tag `v*`; Linux `.tar.gz`, Windows `.zip`, SHA256 manifest.
- Local release binary production requires native runners; cross-linking Windows binaries is not available in this environment.

Phase 0 artifact set:
- `docs/research-suite/PHASE0_FEATURE_GAP_ANALYSIS.md`
- `docs/research-suite/PHASE0_DEPENDENCY_MAP.md`
- `docs/research-suite/PHASE0_PRIORITIZED_BACKLOG.md`
- `docs/ARCHITECTURE.md`
- `docs/ROADMAP.md`
- `docs/PRD.md`
