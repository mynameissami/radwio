# LoRaScope — Software Architecture Document (SAD)

## 1. Architectural Approach

LoRaScope employs a decoupled, layered architecture adhering to separation of concerns. Domain entities, simulation algorithms, database persistence, and presentation layers reside in separate crates within a single Cargo workspace.

```mermaid
graph TD
    App["lorascope-app<br/>(Binary & Native Window Runner)"]
    UI["lorascope-ui<br/>(egui / eframe presentation)"]
    Sim["lorascope-simulation<br/>(Discrete-Event Engine)"]
    Store["lorascope-storage<br/>(SQLite Persistence)"]
    Analytics["lorascope-analytics<br/>(Metrics Calculation)"]
    Hw["lorascope-hardware<br/>(Wio-E5 Serial Adapter)"]
    Import["lorascope-import<br/>(PPK2 CSV Importer)"]
    Domain["lorascope-domain<br/>(Pure Entities & Types)"]

    App --> UI
    App --> Sim
    App --> Store
    App --> Analytics
    UI --> Domain
    UI --> Analytics
    Sim --> Domain
    Store --> Domain
    Analytics --> Domain
    Hw --> Domain
    Import --> Domain
```

---

## 2. Concurrency Model

To guarantee a stutter-free 60 FPS user interface, all compute-heavy simulation steps and SQLite database disk I/O are executed on a dedicated background OS worker thread.

- **UI Thread**: Runs the egui frame loop, canvas rendering, and user input handling.
- **Worker Thread**: Owns the `SimulationEngine` and `DatabaseManager`.
- **Channel Communication**: Uses lock-free crossbeam channels (`crossbeam_channel::unbounded`).
  - `WorkerCommand`: UI sends `Step`, `AdvanceTime(ms)`, `BatchRun(n)`, `Reset`, `Reseed`, `SaveExperiment`, etc.
  - `WorkerResponse`: Worker replies with updated virtual time, packet logs, and experiment state.

---

## 3. Crate Breakdown

1. **`lorascope-domain`**: Zero-dependency domain model crate.
   - `Node`, `NodeId`, `NodeRole`, `NodeStatus`
   - `RadioConfiguration` (Spreading Factor, Bandwidth, Coding Rate, TOA calculation)
   - `Packet`, `PacketHeader`, `PacketId`, `PacketStatus`
   - `NetworkTopology`, `NetworkLink`
   - `SimulationEvent`, `SimulationEventRecord`
   - `Experiment`, `DataSource`

2. **`lorascope-simulation`**:
   - `VirtualTime`: Discrete simulation clock.
   - `EventScheduler`: Reverse-ordered priority queue (`BinaryHeap`) of scheduled items.
   - `ChannelModel`: Packet drop decisions, RSSI/SNR signal quality, and collision checking.
   - `SimulationEngine`: Re-seedable, deterministic orchestrator of virtual star networks.

3. **`lorascope-storage`**:
   - `DatabaseManager`: Opens file-based or in-memory SQLite connections with WAL mode enabled.
   - `migrations`: Embedded versioned SQL migrations (`001_initial_schema`).
   - `ExperimentRepository`: CRUD for experiments, topologies, and packet logs.

4. **`lorascope-ui`**:
   - `Theme`: Engineering dark palette (slate dark `#0F1218`, electric cyan `#00E5FF`, LoRa green `#00E676`).
   - `NavigationSidebar`: Multi-section tab navigation.
   - `TopToolbar`: Playback controls, speed multiplier, virtual clock, status pills.
   - `TopologyView`: Interactive 2D canvas with node dragging and active link animations.
   - `RightInspector`: Contextual properties editor.
   - `BottomPanel`: Live packet table and event log.

5. **`lorascope-app`**:
   - Native application runner using `eframe::run_native`.
