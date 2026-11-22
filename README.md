# LoRaScope 📡

**LoRaScope** is an advanced, engineering-focused native desktop application for simulating, monitoring, analyzing, and experimenting with LoRa-based communication networks.

Developed in **Rust** with **egui / eframe**, it combines a configurable discrete-event software-defined network simulator with SQLite persistence, modular architecture, and prepared hardware integration with the **Seeed Studio Wio-E5 Development Kit** and **Nordic Power Profiler Kit II (PPK2)**.

---

## 🌟 Key Features

- **Discrete-Event Simulation Engine**:
  - Millisecond-accurate virtual time advancement with reproducible priority queue scheduling (`BinaryHeap`).
  - Strict byte-for-byte reproducibility given a deterministic random seed.
  - Realistic LoRa time-on-air calculation based on standard Semtech SX1276/SX1262 formulas (Spreading Factor, Bandwidth, Coding Rate, CRC, Preamble).
  - Channel loss modeling, log-distance path loss, signal fading, RSSI (dBm), and SNR (dB) estimations.
- **Interactive 2D Topology Canvas**:
  - Live visual star network topology: central coordinator / gateway surrounded by orbiting end nodes.
  - Dynamic link lines and animated radio wave pulse propagation during active packet transmissions.
  - Interactive click-to-select, node dragging, and visual status indicators (Active, Sleeping, Offline).
- **Dual Playback Modes**:
  - **Interactive Playback**: Real-time or scaled (1x, 2x, 5x, 10x) playback with Play, Pause, Step, and Reset.
  - **Batch Run**: Instantaneous execution of 100, 500, or 1000 simulation events in a dedicated background worker thread without blocking the 60fps UI.
- **Packet Stream & Inspector**:
  - Streaming chronological packet table with search, status filtering (Delivered, Lost, Transmitting, Collided), and sequence tracking.
  - Contextual inspector panel displaying packet headers, timing, radio parameters, ASCII payload, and hexadecimal dump.
- **SQLite Local Persistence**:
  - Embedded SQLite database (`lorascope.db`) with automatic versioned schema migrations.
  - Save, inspect, and reload complete experiment runs, topologies, and packet logs.
- **Data Provenance & Safety**:
  - Explicit provenance tagging: `Simulation`, `Hardware`, and `ImportedMeasurement`.
  - Wio-E5 serial abstraction with safety classification tiers to prevent accidental transmissions or unauthorized hardware modifications.

---

## 🏗️ Architecture & Crates

The project uses a clean multi-crate Rust workspace:

```text
crates/
├── lorascope-domain      # Pure domain entities (Node, Packet, Radio, Topology, Event, Experiment)
├── lorascope-simulation  # Discrete-event engine, scheduler, channel model, virtual clock
├── lorascope-storage     # SQLite persistence via rusqlite, schema migrations, repositories
├── lorascope-ui          # Dark engineering theme, 2D topology painter, views, and inspector
├── lorascope-app         # Native desktop binary entry point, worker thread coordination
├── lorascope-analytics   # Packet and network statistics calculators (delivery ratio, latency)
├── lorascope-hardware    # Hardware abstraction layer and mock Wio-E5 adapter
└── lorascope-import      # Nordic PPK2 CSV measurement importer
```

---

## 🚀 Getting Started

### Prerequisites

- **Rust 1.80+** (tested on Rust 1.99)
- Standard development tools (`cargo`, `pkg-config`)
- Linux display libraries (`libx11`, `libwayland`, `libudev`, `libasound2` on Debian/Ubuntu or Arch)

### Building and Testing

```bash
# Run all unit and integration tests across the workspace
cargo test --workspace

# Check formatting and lints
cargo fmt --check
cargo clippy --workspace -- -D warnings

# Build the release binary
cargo build --release --workspace

# Launch LoRaScope
cargo run --release -p lorascope-app
```

---

## 🧪 Experiments and Verification

Run the end-to-end integration test demonstrating the complete simulation and persistence pipeline:

```bash
cargo test -p lorascope-app --test simulation_flow
```

---

## 📜 Documentation

- [PRD (Product Requirements Document)](file:///mnt/data/Projects/LoRaScope/docs/PRD.md)
- [Software Architecture Document](file:///mnt/data/Projects/LoRaScope/docs/ARCHITECTURE.md)
- [Development Roadmap](file:///mnt/data/Projects/LoRaScope/docs/ROADMAP.md)
- [ADR 0001: Workspace & Concurrency Architecture](file:///mnt/data/Projects/LoRaScope/docs/decisions/0001-workspace-and-concurrency.md)
- [Research: Wio-E5 AT Firmware & Packet Formats](file:///mnt/data/Projects/LoRaScope/docs/research/wio_e5_and_packet_formats.md)

---

## 📄 License

Dual-licensed under MIT or Apache 2.0.
