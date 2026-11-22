# ADR 0001: Multi-Crate Workspace and Threaded Message-Passing Concurrency

## Status
Accepted

## Context
LoRaScope requires a high degree of modularity to allow its simulation engine, database persistence layer, and future physical hardware adapters to be developed and tested in isolation without coupling to the egui desktop UI. Furthermore, simulation runs and database writes must never stutter or block the native 60 FPS egui rendering loop.

## Decisions

1. **Multi-Crate Workspace**:
   The project is organized into 8 focused crates:
   - `lorascope-domain`: Pure domain models with zero GUI/DB dependencies.
   - `lorascope-simulation`: Discrete-event engine and virtual clock.
   - `lorascope-storage`: SQLite persistence via `rusqlite`.
   - `lorascope-ui`: Presentation components and 2D topology painter.
   - `lorascope-app`: Application binary and concurrency runner.
   - `lorascope-hardware`: Wio-E5 serial hardware abstraction.
   - `lorascope-analytics`: Network and packet metrics calculators.
   - `lorascope-import`: Nordic PPK2 CSV parser.

2. **Threaded Message-Passing Concurrency**:
   Instead of introducing an asynchronous runtime (Tokio) for synchronous simulation algorithms, LoRaScope utilizes dedicated OS worker threads communicating with the UI thread via lock-free crossbeam channels (`crossbeam-channel`). This provides:
   - Zero async runtime overhead.
   - Guaranteed UI responsiveness during long simulation runs.
   - Predictable stepping and discrete virtual time control.

3. **Deterministic Star Network Topologies**:
   `NetworkTopology` stores nodes in a `BTreeMap<NodeId, Node>` rather than a `HashMap` to ensure deterministic iteration order across all platforms, guaranteeing identical random jitter and packet delivery sequence for a given seed.
