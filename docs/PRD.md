# radwio — Product Requirements Document (PRD)

**Status:** Approved Baseline Specification  
**Version:** 1.0  
**Target Environment:** Linux / Cross-platform Desktop  
**Primary Framework:** Rust, egui / eframe  

---

## 1. Product Overview

radwio is an advanced, engineering-focused desktop application designed for simulating, monitoring, analyzing, and experimenting with LoRa-based communication networks.

It provides a unified, highly responsive environment for:
1. Configuring and deploying virtual LoRa star topologies.
2. Simulating packet transmission, airtime, and packet loss using a discrete-event scheduler.
3. Inspecting chronological packet streams and raw payloads (hexadecimal and string views).
4. Persisting reproducible experiment runs in SQLite.
5. Safely interfacing with physical Seeed Studio Wio-E5 Development Kit hardware over serial.
6. Importing and analyzing power consumption datasets from the Nordic Power Profiler Kit II (PPK2).

---

## 2. Core Principles

1. **Working Software First:** Every development phase delivers a testable, functional release.
2. **Simulation vs. Physical Separation:** Simulated metrics are never misrepresented as physical measurements; provenance must distinguish `Measured`, `Simulated`, and `Inferred`. The current implementation has `Simulation`, `Hardware`, and `ImportedMeasurement` but lacks `Inferred` and packet-level provenance; this gap is tracked in `docs/research-suite/PHASE0_FEATURE_GAP_ANALYSIS.md`.
3. **Hardware Safety:** No destructive commands, flashing, or unauthorized RF transmissions.
4. **Reproducible Experiments:** Identical random seed and topology produces identical packet trajectories.
5. **Decoupled Architecture:** Domain models, simulation engine, storage, and UI are independently testable without UI dependencies.

---

## 3. Implemented Capabilities (Milestone 1)

### FR-01: Application Shell and Layout
- Top Toolbar: Mode indicator, hardware connection status, simulation playback (Play/Pause/Step/Reset), speed control (1x to 10x), and virtual time display.
- Left Navigation: Direct access to Dashboard, Topology, Simulator, Packet Analyzer, Hardware, Experiments, Power Analysis, Reports, and Settings.
- Central Workspace: Contextual workspace switching.
- Right Inspector: Deep property inspection for selected nodes and packets.
- Bottom Panel: Live packet stream, discrete-event log, and diagnostics tabs are wired into `RadwioApp` as a resizable bottom panel and follow the active simulation/hardware mode.

### FR-02: Operating Modes
- Pure Software Simulation mode active with independent data model.
- Provenance tagging on all events and persisted records.

### FR-03: Star Network Topology
- Central coordinator (Gateway) with configurable radio parameters.
- Orbiting end nodes with independent transmission intervals, jitter, and channel loss rates.
- Dynamic 2D canvas visualization with node dragging and active transmission pulses.

### FR-04: Discrete-Event Simulator
- Priority queue event scheduler (`BinaryHeap`) with millisecond virtual time advancement.
- Deterministic random seed support via `ChaCha8Rng`.
- LoRa Time-on-Air (TOA) formula implementation matching Semtech SX1276/SX1262 specifications.
- Log-distance path loss, channel fading, RSSI (dBm), and SNR (dB) estimation.

### FR-05: Packet Analyzer
- Chronological packet event stream table.
- Filtering by packet status (Delivered, Lost, In Flight, Collided) and search query.
- Full payload inspection (ASCII text and raw hex dump).

### FR-06: Analytics
- Real-time computation of packets sent, packets received, delivery ratio (PDR), loss ratio, average latency, and total airtime consumed.

### FR-11: SQLite Persistence
- Versioned SQLite migrations via `rusqlite`.
- Persistent storage for experiment metadata, topologies, and captured packet logs.
