# LoRaScope 📡

**LoRaScope** is an advanced, engineering-focused native desktop application for simulating, monitoring, analyzing, and experimenting with LoRa-based communication networks.

Developed in **Rust** with **egui / eframe**, it combines a configurable discrete-event software-defined network simulator with SQLite persistence, deep network analytics, real Linux POSIX serial integration with the **Seeed Studio Wio-E5 Development Kit**, and power measurement workflows for the **Nordic Power Profiler Kit II (PPK2)**.

---

## 🌟 Key Features

- **Discrete-Event Simulation Engine (Star & Mesh)**:
  - Millisecond-accurate virtual time advancement with reproducible priority queue scheduling (`BinaryHeap`).
  - Strict determinism given an RNG seed, plus configurable co-SF collision & Capture Effect thresholds, receiver sensitivity curves, ACK timeouts/retransmissions, duplicate detection, and BFS multi-hop relay routing.
  - Realistic LoRa time-on-air calculation based on Semtech SX1262 formulas (Spreading Factor, Bandwidth, Coding Rate, CRC, Preamble).
- **Interactive 2D Topology Canvas**:
  - Live visual Star & Mesh topologies supporting Gateway (`GW`), Relay (`RL`), and End Nodes (`EN`).
  - Dynamic bidirectional links, live mesh rebuild on drag, animated packet transmission pulses, click-to-select, and offline failover inspection.
- **Packet Analyzer, Analytics & Reports**:
  - `NetworkAnalytics` with loss cause breakdowns (collisions, sensitivity/SNR, route/hop drops, timeouts), per-node duty cycles, Source node filter, Event Timeline tab, and automatic `WireFrame v1` (CRC-16/CCITT) decoding in `HexViewer`.
  - Side-by-side experiment comparison, persistent experiment notes, and provenance-tagged CSV / JSON / Markdown report exports.
- **Real Wio-E5 Hardware Bridge & PPK2 Power Profiling**:
  - Host OS `/sys/class/tty` discovery, non-blocking POSIX termios UART (`SerialWioE5Adapter`), unsolicited RX capture (`+TEST: RXLRPKT` / `+MSG`), and safety-gated AT commands (explicit regional band + 50-ohm antenna verification before guarded RF TX).
  - Nordic PPK2 CSV import (`ms`/`uA` auto-scaling), interactive time-window drag selection, battery life estimator, and SQLite archive (`002_power_datasets`).
- **OLED Dark-Black Desktop UI & Strict Data Provenance**:
  - Breathable top bar, pure dark-black theme with monochrome vector icons and color-coded telemetry charts.
  - Explicit provenance separation (`Simulation`, `Hardware`, `ImportedMeasurement`) — zero fabricated hardware or placeholder metrics.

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
- [ADR 0002: Lightweight P2P Wire Packet Format (`WireFrame v1`)](file:///mnt/data/Projects/LoRaScope/docs/decisions/0002-wire-packet-format.md)
- [Research: Wio-E5 AT Firmware & Packet Formats](file:///mnt/data/Projects/LoRaScope/docs/research/wio_e5_and_packet_formats.md)

---

## 📄 License

Dual-licensed under MIT or Apache 2.0.
