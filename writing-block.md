# LoRaScope — Product Requirements, Software Architecture & Development Roadmap

**Document version:** 1.0  
**Status:** Refined baseline specification  
**Project type:** Rust desktop application  
**Primary framework:** egui / eframe  
**Primary hardware target:** Seeed Studio Wio-E5 Development Kit  
**Additional measurement hardware:** Nordic Power Profiler Kit II (PPK2)

---

# 1. Product Requirements Document (PRD)

## 1.1 Product overview

LoRaScope is an advanced, engineering-focused desktop application for simulating, monitoring, analyzing, and experimenting with LoRa-based communication networks.

The application will combine a configurable software-defined network simulator with real hardware interaction through the Wio-E5 Development Kit.

It will provide a unified environment for:

- Creating and configuring virtual LoRa nodes.
- Simulating packet transmission and reception.
- Studying network behavior under different conditions.
- Monitoring packet-level events and communication statistics.
- Connecting to and interacting with physical Wio-E5 hardware.
- Importing and analyzing power-consumption measurements from the Nordic PPK2.
- Organizing experiments and exporting results.

LoRaScope will be developed primarily in Rust, with egui/eframe providing the native desktop interface.

## 1.2 Product vision

Build a practical LoRa engineering laboratory in software, where users can understand, experiment with, and analyze LoRa communication systems without requiring a complete physical network for every experiment.

The software should be useful independently of the hardware. Hardware integration should extend the application rather than define its entire functionality.

## 1.3 Target users

- Computer and electrical engineering students.
- Embedded systems developers.
- LoRa and LoRaWAN researchers.
- IoT developers.
- Network communication researchers.

## 1.4 Core product principles

1. **Working software first:** Every development phase must result in a functional, testable deliverable.
2. **Simulation and reality remain separate:** Simulated results must never be presented as physical measurements.
3. **Hardware safety:** No firmware flashing, destructive commands, configuration changes, or RF transmissions without explicit authorization and appropriate verification.
4. **Modular architecture:** The simulator, hardware interface, analytics, storage, and UI must remain independently testable.
5. **Reproducible experiments:** Simulation runs must support deterministic seeds and saved configurations.
6. **Incremental complexity:** Start with star topology and add mesh networking only after the foundational simulator is stable.

---

# 2. Functional Requirements

## FR-01: Application shell and navigation

The application will use an advanced network-analyzer interface.

The main layout should include:

- Navigation sidebar.
- Top toolbar with project and connection status.
- Central workspace.
- Context-sensitive configuration panels.
- Bottom event log or status panel.
- Dockable or resizable analysis panels where practical.

Suggested primary navigation:

1. Dashboard
2. Network Topology
3. Simulator
4. Packet Analyzer
5. Hardware
6. Experiments
7. Power Analysis
8. Reports and Export
9. Settings

The interface should prioritize information density and engineering usability over a minimal consumer-app appearance.

Use a consistent dark engineering theme initially, with a light theme considered later.

## FR-02: Application operating modes

LoRaScope will be one application with switchable operating modes.

### Simulation Mode

Works entirely in software.

Users can create virtual nodes, configure a network, transmit virtual packets, and analyze simulated network behavior without connecting hardware.

### Hardware Mode

Provides controlled interaction with physical hardware.

Initial support:

- Detect serial devices.
- Connect to the Wio-E5 Development Kit.
- Send supported, documented AT commands.
- Display raw serial responses.
- Parse recognized responses into structured events.
- Record command history and connection logs.
- Display hardware identity and supported configuration information where available.

### Separation requirements

The application must maintain separate data models and event classifications for simulation and hardware.

Every event and measurement must have a source classification:

- `Simulation`
- `Hardware`
- `ImportedMeasurement`

Never merge these sources into a single unqualified statistic.

A future comparison view may compare them, but it must preserve their original provenance.

## FR-03: Network topology management

### Initial topology: Star

Support a configurable star network containing:

- One central coordinator or gateway-like node.
- Multiple end nodes.
- Configurable node identifiers.
- Individual node radio parameters.
- Node online/offline states.
- Link relationships.
- Packet transmission and reception events.

The simulator should not imply that the physical Wio-E5 is automatically a LoRaWAN gateway. The topology is initially a simulation abstraction.

### Future topology: Mesh

Mesh support is deferred until the star simulator is complete and tested.

Future capabilities may include:

- Multi-hop forwarding.
- Routing tables.
- Hop counts.
- Route discovery.
- Relay nodes.
- Route failures.
- Network partitioning.
- Forwarding overhead and latency.

Mesh routing must be implemented as an explicit network-layer behavior, not assumed to be provided automatically by LoRa.

## FR-04: Advanced packet simulation

The simulator is a major component of LoRaScope.

It should eventually support:

### Packet properties

- Source node.
- Destination node.
- Sequence number.
- Payload.
- Packet length.
- Transmission timestamp.
- Reception timestamp.
- Data rate.
- Spreading factor.
- Bandwidth.
- Coding rate.
- Transmission power.
- Time-on-air.
- Packet status.

### Communication behavior

- Packet transmission.
- Packet reception.
- Acknowledgements.
- Acknowledgement timeouts.
- Retransmissions.
- Duplicate packets.
- Sequence-number validation.
- Packet loss.
- Variable latency.
- Configurable transmission intervals.
- Node failures and recovery.

### Channel and network conditions

- Configurable packet-loss probability.
- Randomized latency.
- Interference abstractions.
- Collision scenarios.
- Node availability.
- Link quality abstractions.
- Congestion and competing transmissions.
- Configurable propagation assumptions.

The simulation engine should use a discrete-event architecture rather than depending on real-time sleeping for every simulated event.

This will allow faster-than-real-time experiments, controlled time advancement, and reproducible results.

### Simulation reproducibility

Each simulation run should record:

- Simulation configuration.
- Random seed.
- Initial topology.
- Node parameters.
- Channel assumptions.
- Start and end times.
- Simulator version.
- Generated events.

The same configuration and random seed should produce reproducible results, subject to documented implementation guarantees.

## FR-05: Packet analyzer

Provide a packet-focused analysis interface.

Features:

- Chronological packet/event table.
- Search and filtering.
- Filter by source and destination.
- Filter by node.
- Filter by packet status.
- Filter by event type.
- Packet detail inspection.
- Raw payload inspection.
- Hexadecimal and textual payload views where applicable.
- Sequence-number tracking.
- Duplicate detection.
- Transmission and reception timestamps.
- Packet-loss analysis.

The packet analyzer should work with simulation data first and support hardware-derived records as hardware capabilities are established.

## FR-06: Network analytics

Provide useful network statistics, including:

- Total packets transmitted.
- Total packets received.
- Packet delivery ratio.
- Packet loss ratio.
- Average latency.
- Minimum and maximum latency.
- Retransmission count.
- Duplicate packet count.
- Per-node statistics.
- Per-link statistics.
- Data throughput.
- Transmission airtime.
- Time-on-air distribution.

All statistics must identify whether they originate from simulation or hardware.

Only calculate a metric when the required source data exists. For example, physical packet delivery ratio requires evidence of reception, not merely a successful local transmit command.

## FR-07: Wio-E5 hardware integration

The first hardware target is the existing Wio-E5 Development Kit.

### Initial functionality

- Serial port discovery.
- Manual device selection.
- Connection and disconnection.
- Configurable serial parameters.
- Initial default baud rate of 9600, subject to device documentation and detected configuration.
- AT command terminal.
- Command history.
- Raw response logging.
- Timeout handling.
- Error handling.
- Structured parsing of supported responses.

### Command handling

Commands should be divided into categories:

1. Read-only identification and information commands.
2. Read-only configuration queries.
3. Configuration-changing commands.
4. Radio transmission or test commands.
5. Destructive or firmware-related commands.

The first two categories may be supported in the initial hardware phase after documentation verification.

Configuration-changing and transmission commands must require explicit user confirmation and display their potential effects.

Firmware-related or destructive commands must not be implemented as ordinary application actions.

### Hardware limitations

The initial setup includes one physical Wio-E5 Development Kit.

This is sufficient for:

- Serial communication.
- AT command experimentation.
- Hardware identification.
- Documented configuration inspection.
- Developing and testing the serial integration layer.

It is not sufficient to independently verify successful end-to-end LoRa packet delivery between two physical nodes.

The application must communicate this limitation clearly.

Do not assume that the Wio-E5's existing firmware exposes every desired radio operation through its AT interface. Verify command availability and behavior against the exact firmware version.

## FR-08: Packet format research

The packet format is intentionally undecided.

Before implementing a physical packet protocol, research and compare:

- LoRaWAN framing and application payload behavior.
- LoRa point-to-point communication.
- Custom application-level packet formats.
- Existing lightweight IoT packet formats.
- Header overhead.
- Addressing.
- Sequence numbers.
- Integrity checks.
- Acknowledgement mechanisms.
- Retransmission behavior.
- Compatibility with the Wio-E5 AT firmware.
- Practical payload-size limitations.

The research should recommend an approach based on the actual project requirements.

The simulator should initially use an abstract internal packet model. It should not depend on the final physical wire format.

A physical encoding layer can be added once the recommendation is approved.

## FR-09: Experiment management

Users should be able to:

- Create experiments.
- Name and describe experiments.
- Save configurations.
- Run simulations.
- Store hardware logs.
- Attach imported measurements.
- Add experiment notes.
- Reopen previous experiments.
- Compare experiment results.

Each experiment should preserve its source type and configuration.

## FR-10: PPK2 power analysis

Initial implementation should focus on importing PPK2 measurement exports rather than building a direct hardware driver.

Features:

- CSV import.
- File validation.
- Timestamp and current-value parsing.
- Waveform visualization.
- Average current.
- Minimum current.
- Maximum current.
- Total charge where the required time-series data is available.
- Energy estimation where voltage information is available.
- Measurement annotations.
- Export of processed results.

Future functionality may include direct PPK2 integration after reviewing Nordic's communication interface and measurement workflow.

The application must not assume that imported PPK2 data was measured from the Wio-E5. Users must identify the device and measurement setup associated with each recording.

## FR-11: Data storage and export

Use SQLite for local experiment and project storage.

Support:

- CSV export.
- JSON export.
- Experiment configuration export.
- Packet event export.
- Analytics export.
- Imported measurement metadata.

The data model should support future schema migrations.

---

# 3. Nonfunctional Requirements

| Area | Requirement |
|---|---|
| Reliability | Handle serial disconnections, timeouts, invalid responses, and malformed imports safely |
| Performance | Support large simulation runs without blocking the UI |
| Maintainability | Keep domain logic independent of egui |
| Reproducibility | Record simulation seeds and configurations |
| Portability | Prioritize Linux; maintain cross-platform compatibility where practical |
| Safety | Protect physical hardware from unintended operations |
| Data integrity | Preserve original experiment and measurement data |
| Usability | Present complex engineering information in a structured interface |
| Testability | Every major subsystem must have independent tests |

---

# 4. Software Architecture Document (SAD)

## 4.1 Architectural approach

Use a modular, layered architecture with clear boundaries between the application interface, domain logic, simulation engine, physical hardware, persistence, and analytics.

The desktop application must not contain the simulator's core logic directly inside egui UI code.

Likewise, the hardware adapter must not depend on the simulator.

## 4.2 Proposed project structure

```text
lorascope/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── docs/
│   ├── PRD.md
│   ├── ARCHITECTURE.md
│   ├── ROADMAP.md
│   ├── research/
│   └── decisions/
│
├── assets/
│
├── crates/
│   ├── lorascope-app/
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── app.rs
│   │   │   ├── navigation.rs
│   │   │   └── state.rs
│   │
│   ├── lorascope-ui/
│   │   └── src/
│   │       ├── dashboard/
│   │       ├── topology/
│   │       ├── simulator/
│   │       ├── analyzer/
│   │       ├── hardware/
│   │       ├── experiments/
│   │       ├── power/
│   │       └── components/
│   │
│   ├── lorascope-domain/
│   │   └── src/
│   │       ├── node.rs
│   │       ├── packet.rs
│   │       ├── topology.rs
│   │       ├── radio.rs
│   │       ├── event.rs
│   │       └── experiment.rs
│   │
│   ├── lorascope-simulation/
│   │   └── src/
│   │       ├── engine.rs
│   │       ├── scheduler.rs
│   │       ├── channel.rs
│   │       ├── collision.rs
│   │       ├── transmission.rs
│   │       ├── statistics.rs
│   │       └── topology/
│   │
│   ├── lorascope-hardware/
│   │   └── src/
│   │       ├── device.rs
│   │       ├── serial.rs
│   │       ├── connection.rs
│   │       ├── command.rs
│   │       ├── response.rs
│   │       └── adapters/
│   │           └── wio_e5/
│   │
│   ├── lorascope-storage/
│   │   └── src/
│   │       ├── database.rs
│   │       ├── migrations/
│   │       ├── experiments.rs
│   │       └── repository.rs
│   │
│   ├── lorascope-analytics/
│   │   └── src/
│   │       ├── packet_stats.rs
│   │       ├── network_stats.rs
│   │       └── power_stats.rs
│   │
│   └── lorascope-import/
│       └── src/
│           ├── csv.rs
│           └── ppk2.rs
│
└── tests/
    ├── integration/
    └── fixtures/
```

This is a proposed structure, not a requirement to create every crate immediately. Add modules and crates when their responsibilities become real.

## 4.3 Technology stack

| Component | Proposed technology | Purpose |
|---|---|---|
| Language | Rust | Core application and systems logic |
| Desktop framework | egui / eframe | Native desktop UI |
| Async runtime | Tokio, if justified | Background serial and long-running tasks |
| Serial communication | serialport or a suitable maintained alternative | Wio-E5 communication |
| Serialization | Serde | Structured data |
| Database | SQLite | Local persistence |
| Database access | rusqlite or SQLx | Database operations |
| Logging | tracing | Structured application logs |
| CSV | csv crate | PPK2 imports and exports |
| Random simulation | Seedable RNG | Reproducible experiments |
| Plotting | egui_plot or a suitable maintained plotting solution | Waveforms and network charts |
| Testing | cargo test | Unit and integration testing |

Dependency versions must be selected at implementation time after checking compatibility, maintenance, and platform requirements.

Avoid introducing an asynchronous runtime unless it solves a concrete problem. The UI must remain responsive while serial operations, imports, and simulations run.

## 4.4 Layer responsibilities

### Presentation layer

Owns:

- Navigation.
- Panels and windows.
- Tables.
- Charts.
- Forms.
- User interaction.
- Visual status indicators.

Must not contain domain or simulation rules.

### Application layer

Coordinates user actions and domain operations.

Examples:

- Start a simulation.
- Stop a simulation.
- Connect to hardware.
- Execute an approved command.
- Save an experiment.
- Import a PPK2 file.

### Domain layer

Contains independent engineering concepts:

- Nodes.
- Packets.
- Radio configurations.
- Topologies.
- Events.
- Experiments.
- Measurement records.

It should not depend on egui, a database, or physical hardware.

### Simulation layer

Owns:

- Discrete-event scheduling.
- Virtual time.
- Transmission and reception.
- Channel behavior.
- Collision models.
- Packet delivery.
- Retransmission logic.
- Simulation statistics.

The simulation engine must be independently testable.

### Hardware layer

Owns:

- Serial port communication.
- Device lifecycle.
- AT command transport.
- Response parsing.
- Device-specific adapters.
- Hardware event recording.

Use a device abstraction so future hardware can be added without changing the UI or simulator.

### Storage layer

Owns:

- Database initialization.
- Migrations.
- Experiment repositories.
- Persistence.
- Loading and saving.

### Analytics layer

Calculates statistics from explicitly identified data sources.

It should not silently mix simulation records, hardware logs, and imported measurements.

## 4.5 Core domain model

Initial domain types should include:

```rust
Node
Packet
PacketHeader
RadioConfiguration
NetworkTopology
NetworkLink
SimulationConfiguration
SimulationEvent
SimulationResult
HardwareDevice
HardwareCommand
HardwareResponse
Experiment
MeasurementDataset
PowerSample
DataSource
```

These are conceptual types. The implementation agent should refine their fields and relationships after reviewing the packet-format research.

## 4.6 Simulation architecture

Use a discrete-event simulation engine.

The engine should maintain:

- Current virtual time.
- An event priority queue.
- Node states.
- Transmission states.
- Channel state.
- Random number generator state or reproducible seed.
- Generated event history.

Example event types:

```rust
enum SimulationEvent {
    PacketCreated,
    TransmissionStarted,
    TransmissionCompleted,
    PacketReceived,
    PacketLost,
    CollisionDetected,
    AckScheduled,
    AckReceived,
    TimeoutTriggered,
    RetransmissionScheduled,
    NodeWentOffline,
    NodeRecovered,
}
```

The final event model should contain timestamps and enough metadata to reproduce and explain what happened.

Do not implement advanced RF propagation as if it were a scientifically validated radio simulator. Model assumptions must be explicit and configurable.

## 4.7 Hardware architecture

Define a hardware abstraction around device operations.

Conceptual interface:

```rust
trait DeviceAdapter {
    fn connect(&mut self) -> Result<(), HardwareError>;
    fn disconnect(&mut self) -> Result<(), HardwareError>;
    fn send_command(
        &mut self,
        command: &HardwareCommand,
    ) -> Result<HardwareResponse, HardwareError>;
}
```

The actual implementation may use asynchronous methods or channels if required.

The Wio-E5 adapter should:

- Handle serial communication.
- Implement documented command support.
- Parse known response formats.
- Preserve raw responses.
- Apply timeouts.
- Report errors without crashing the application.

Command execution should pass through a safety policy before reaching the device.

## 4.8 Application state and concurrency

Keep UI state separate from long-running operations.

Use background workers or tasks for:

- Serial reads and writes.
- Long simulations.
- Large file imports.
- Database operations when needed.

Communicate results back to the UI through channels or another well-defined message-passing mechanism.

Do not block the egui rendering loop.

## 4.9 Data provenance

Every persisted event and measurement must retain:

- Source category.
- Experiment ID.
- Timestamp.
- Relevant configuration.
- Original input or raw response when appropriate.
- Processing or simulator version where applicable.

This is essential for distinguishing modeled behavior from physical measurements.

---

# 5. Development Roadmap

The development process must follow a phase-by-phase workflow.

**Rule:** Do not start the next phase until the current phase has a working deliverable, automated tests where applicable, and documented acceptance results.

## Phase 0 — Requirements and technical research

**Goal:** Resolve foundational uncertainties without prematurely implementing the radio protocol.

Tasks:

- Review the Wio-E5 documentation.
- Review the exact AT firmware capabilities.
- Research LoRa and LoRaWAN distinctions.
- Compare possible packet formats.
- Research applicable regional frequency and transmission requirements.
- Review PPK2 measurement workflow.
- Select initial dependency versions.
- Record important architecture decisions.

Deliverables:

- Confirmed technical assumptions.
- Packet-format recommendation.
- Hardware capability matrix.
- Initial architecture decision records.

Acceptance criteria:

- No unsupported hardware capabilities are assumed.
- Packet-format recommendation includes trade-offs.
- Unresolved questions are documented.

## Phase 1 — Rust workspace and application foundation

**Goal:** Produce a working native desktop application.

Tasks:

- Create Cargo workspace.
- Configure egui/eframe.
- Implement application entry point.
- Implement navigation.
- Create the main dashboard.
- Add application logging.
- Establish module boundaries.
- Configure formatting, linting, and testing.

Deliverables:

- Launchable desktop application.
- Basic advanced-analyzer UI shell.
- Navigation between placeholder sections.

Acceptance criteria:

- Application launches successfully.
- Navigation works.
- UI remains responsive.
- `cargo fmt`, `cargo check`, and `cargo test` pass.

## Phase 2 — Domain models and persistence

**Goal:** Establish the application's data foundation.

Tasks:

- Implement node, packet, topology, event, and experiment models.
- Define source classifications.
- Implement serialization.
- Set up SQLite.
- Implement experiment creation and loading.
- Add initial database migrations.

Deliverables:

- Working domain model.
- Persistent experiment records.
- Basic experiment management UI.

Acceptance criteria:

- Data can be saved and reopened.
- Invalid data is handled safely.
- Domain tests pass.

## Phase 3 — Basic star-network simulator

**Goal:** Deliver the first functional simulator.

Tasks:

- Implement virtual nodes.
- Implement star topology.
- Implement packet creation.
- Implement transmission and reception events.
- Add packet delivery and packet loss.
- Implement basic event scheduling.
- Add deterministic random seeds.

Deliverables:

- Working star-network simulator.
- Packet event history.
- Basic simulation results.

Acceptance criteria:

- A user can create a network and run a simulation.
- Packets generate expected events.
- Repeated runs with the same seed are reproducible.
- Simulator tests pass.

## Phase 4 — Advanced simulation engine

**Goal:** Develop realistic and configurable network behavior within an explicitly documented simulation model.

Tasks:

- Complete discrete-event scheduler.
- Add configurable latency.
- Add packet-loss models.
- Add acknowledgement handling.
- Add timeout and retransmission logic.
- Add duplicate detection.
- Add collision and interference abstractions.
- Add radio parameter modeling.
- Add airtime calculations after verifying their formulas.
- Add node failures and recovery.
- Add simulation performance testing.

Deliverables:

- Advanced star-network simulator.
- Configurable network conditions.
- Reproducible experiment results.

Acceptance criteria:

- Core simulation scenarios have automated tests.
- Event ordering is deterministic under a fixed seed.
- Large runs do not freeze the UI.
- Assumptions and limitations are documented.

## Phase 5 — Packet analyzer and network analytics

**Goal:** Make simulation data useful and understandable.

Tasks:

- Implement packet table.
- Add filtering and search.
- Add packet inspection.
- Add network statistics.
- Add per-node statistics.
- Add packet-loss and retransmission analysis.
- Add latency and throughput charts.
- Add simulation event timeline.

Deliverables:

- Functional packet analyzer.
- Network analytics dashboard.

Acceptance criteria:

- Statistics match independently calculated test cases.
- Filters return correct results.
- Data source is always visible.

## Phase 6 — Wio-E5 serial integration

**Goal:** Connect the application to the physical development kit safely.

Tasks:

- Implement serial device discovery.
- Implement connection management.
- Implement serial communication.
- Implement AT command terminal.
- Implement raw response logging.
- Implement response parsing.
- Add read-only identification and configuration queries.
- Add timeout and disconnection handling.
- Add command safety classifications.

Deliverables:

- Functional Wio-E5 connection interface.
- Documented command history.
- Hardware event logging.

Acceptance criteria:

- Application can connect and disconnect reliably.
- Supported read-only commands return recorded responses.
- Unexpected responses and timeouts do not crash the app.
- No unauthorized configuration changes or RF transmission occur.

## Phase 7 — PPK2 import and power analysis

**Goal:** Analyze actual power measurements.

Tasks:

- Define supported CSV format.
- Build import and validation.
- Implement waveform visualization.
- Calculate current statistics.
- Calculate charge and energy where supported by the data.
- Add measurement metadata.
- Associate datasets with experiments.

Deliverables:

- PPK2 measurement import.
- Power analysis interface.

Acceptance criteria:

- Valid files import correctly.
- Invalid files produce understandable errors.
- Calculated metrics are verified against test datasets.

## Phase 8 — Experiment comparison and export

**Goal:** Make LoRaScope useful for organized engineering research.

Tasks:

- Compare simulation runs.
- Compare experiment configurations.
- Export packet events.
- Export statistics.
- Export measurement results.
- Add experiment notes.
- Add report generation.

Deliverables:

- Experiment comparison.
- CSV and JSON export.
- Research-ready experiment records.

Acceptance criteria:

- Exported data can be reopened or independently analyzed.
- Source provenance is preserved.

## Phase 9 — Mesh networking

**Goal:** Extend the simulator beyond star topology.

Tasks:

- Define routing abstraction.
- Implement relay nodes.
- Implement multi-hop forwarding.
- Add hop limits.
- Add route failures.
- Add network partitioning.
- Add mesh-specific analytics.

Deliverables:

- Mesh simulation mode.
- Star-versus-mesh comparison.

Acceptance criteria:

- Multi-hop delivery works in controlled test scenarios.
- Routing behavior is reproducible.
- Mesh results are clearly distinguished from star results.

---

# 6. Initial UI Design Specification

The UI should resemble a professional network-analysis and engineering tool.

## Main application layout

### Top toolbar

- Project selector.
- Current mode indicator.
- Hardware connection indicator.
- Simulation controls.
- Save experiment.
- Settings.

### Left navigation

- Dashboard.
- Topology.
- Simulator.
- Packet Analyzer.
- Hardware.
- Experiments.
- Power Analysis.
- Reports.

### Central workspace

Changes based on the selected section.

### Right inspector panel

Contextual details for:

- Selected node.
- Selected packet.
- Radio configuration.
- Simulation settings.
- Hardware device information.

### Bottom panel

- Event log.
- Command log.
- Simulation status.
- Errors and warnings.

## Dashboard

The dashboard should display:

- Current operating mode.
- Hardware connection state.
- Active experiment.
- Node count.
- Packet count.
- Delivery ratio when meaningful.
- Recent events.
- Recent experiments.
- Quick actions.

Avoid displaying fabricated statistics when no experiment has been run.

---

# 7. Testing Strategy

Testing must be part of every development phase.

## Unit testing

Test:

- Domain models.
- Packet serialization.
- Event scheduling.
- Simulation calculations.
- Collision logic.
- Statistics.
- CSV parsing.
- Command parsing.

## Integration testing

Test:

- Simulator workflows.
- Database persistence.
- Hardware communication using mocked serial interfaces.
- Import-to-analysis workflows.
- Export correctness.

## Hardware testing

Use the actual Wio-E5 only for authorized, documented operations.

Use mock devices for development and automated tests.

## Regression testing

Maintain a set of known simulation scenarios and measurement fixtures.

Changes to the simulation engine must not silently change previously validated behavior.

---

# 8. Project Constraints and Safety

1. The initial physical LoRa hardware target is one Wio-E5 Development Kit.
2. The ESP32 and Arduino Uno are optional and must not become dependencies of the initial implementation.
3. The application must not require a second physical LoRa node to function.
4. Simulation must remain useful without any connected hardware.
5. No firmware flashing or modification of the teacher-provided board.
6. No RF transmission without explicit user authorization and verification of applicable local requirements, frequency plan, antenna, and device configuration.
7. Do not assume EU868 is appropriate for operation in Pakistan.
8. Do not change device identifiers, keys, band plans, or other configuration automatically.
9. Do not connect the PPK2 power output to the Wio-E5 until the electrical setup is verified against the board documentation and Nordic instructions.
10. Imported measurements must retain their original source and metadata.

---

# 9. Definition of Done

A phase is complete only when:

- Its functionality works.
- Tests pass.
- Known limitations are documented.
- Errors are handled.
- The UI remains responsive.
- The code is formatted and checked.
- The README or relevant technical documentation is updated.
- The result is demonstrated through a reproducible test or workflow.

The project should favor a sequence of small, complete, working releases over a large unfinished implementation.

---

# 10. Immediate Development Priorities

The first implementation milestone should be deliberately small:

1. Establish the Rust workspace.
2. Build the egui/eframe desktop shell.
3. Implement the advanced-analyzer layout.
4. Add navigation and mode switching.
5. Create the initial domain models.
6. Add a simple star-network simulation.
7. Display generated packet events in a table.

Do not begin by implementing every advanced simulation feature or the complete hardware interface.

**The first meaningful release should be a working desktop application that can create virtual nodes, run a star-network simulation, and inspect its generated packets.**

This gives LoRaScope a real foundation before hardware integration begins.