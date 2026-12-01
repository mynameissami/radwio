# Research Suite Phase 0 — Prioritized Backlog

This backlog is the implementation queue derived from the Phase 0 audits. It is ordered by safety and dependency, not by visual impact. Each item is intended to be delivered as a small, tested slice.

## Priority definitions

- **P0 — required guardrails and foundations.** Must land before research claims are made.
- **P1 — research depth.** Adds the missing measurement, telemetry, and analysis capabilities.
- **P2 — completeness and presentation.** Adds standalone modules, LoRaWAN research support, and in-app documentation.

## Recommended implementation order

1. P0-0 provenance/correctness guardrails.
2. P0-1 device management, capabilities, state, reconnect, and session logs.
3. P0-2 packet TX/RX lifecycle, history, sequence, and correlation identity.
4. P0-3 PDR/RTT/RSSI/SNR statistics.
5. P0-4 radio profiles and region/RFReady enforcement.
6. P1/P2 workstreams after those foundations are green.

---

## P0 — Required guardrails and foundations

### P0-0 — Provenance and correctness guardrails

**Why first:** strict `Measured` / `Simulated` / `Inferred` separation is a hard requirement, and two current UI outputs are misleading.

**Scope**
- Add `DataSource::Inferred` (or a separate provenance enum with the same semantics) without renaming existing variants in a breaking way.
- Add provenance to `Packet` and persisted packet rows.
- Mark derived analytics as inferred while retaining source lineage to measured/simulated inputs.
- Add a provenance column to CSV exports and include inferred/duty-cycle/HIL detail in Markdown reports.
- Fix or hide the current Reports HIL block until it compares independent simulated and captured datasets.
- Keep unknown RSSI/SNR/packet metadata as `None`; never fill placeholders.

**Status:** HIL subset ✅ fixed (separate simulated/hardware slices, provenance validation, explicit unavailable state, tests added). CSV provenance and persisted packet provenance ✅ fixed (`003_packet_provenance` + export columns + tests).

**Acceptance criteria**
- A simulated packet cannot be displayed or exported as measured.
- An inferred metric is labeled inferred and names its input class.
- HIL comparison requires an explicitly loaded simulated dataset and an explicitly loaded measured dataset.
- CSV exports include a provenance field for every row.
- Existing SQLite files remain readable; migration is additive.

**Tests**
- Provenance roundtrip through simulation, storage, analytics, and export.
- HIL comparison rejects same-source inputs.
- Wire/packet tests assert unknown metadata stays unknown.

**Reuse:** `DataSource`, `SimulationEventRecord`, `Packet`, `ExperimentRepository`, app export helpers.

---

### P0-1 — Device management, capabilities, state, reconnect, and logs

**Status:** 🚧 Partial — durable `HardwareSessionLog` wiring is complete; device identity, typed capabilities, centralized state transitions, and reconnect remain.

**Modules:** Devices, Terminal, Tests & Diagnostics partial foundation.

**Scope**
- Extend `SerialPortInfo`/`WioE5DeviceInfo` with stable identity fields available from the port and device: VID/PID where the platform exposes it, serial number where reported, firmware, region, mode.
- Add a typed `DeviceCapabilities` record populated only from observed responses or explicit user confirmation.
- Replace ad-hoc state writes with one worker state-transition function.
- Actually assign `PortDiscovered` and `Error`; update `last_response_ms` and `WioE5DeviceInfo.error`. (`RFReady` is now assigned by the backend RF gate.)
- Add bounded manual/auto reconnect with retry budget, backoff, and re-query after reconnect.
- ~~Wire `HardwareSessionLog` into the hardware worker; persist/finalize/export sessions.~~ Done: created per connect, synced, finalized, archived as JSON, and summarized in the UI.
- Parse `+CH` and `+ERROR`; classify `TXLRPKT`, `RXLRPKT`, `TXCW`, and self-test explicitly.

**Acceptance criteria**
- Capability flags are unknown until the device or user provides evidence.
- RF commands require `RFReady`; unsupported commands are shown as unsupported/disabled, not functional.
- Reconnect creates a coherent new session log and does not silently reuse stale device info.
- ~~Session logs can be exported with provenance and device identity.~~ Sessions are archived as JSON with device identity; SQLite indexing/import remains.
- No automatic factory reset, firmware change, or RF transmission.

**Tests**
- State-transition table tests including failed queries and `Error`.
- Reconnect script with mock connect failure, success, and re-query.
- Capability parser tests for `+CH`, `+ERROR`, and supported/unsupported command categories.
- ~~Session-log finalize/export tests.~~ Done for sync/finalize/JSON round-trip; end-to-end disconnect archive remains.
- Mock TXCW/self-test command tests that assert explicit authorization is required.

**Reuse:** `DeviceAdapter`, `MockWioE5Adapter`, `HardwareCommand`, `classify_wio_e5_command`, `HardwareSessionLog`, worker command path.

---

### P0-2 — Packet TX/RX lifecycle, history, sequence, and correlation

**Modules:** Packet Analyzer, Devices.

**Scope**
- Allocate a per-device/session TX sequence number instead of hardcoded `seq = 1`.
- Create a `Packet` record when a TX command is authorized and sent; include profile/radio config, payload bytes, timestamp, and provenance.
- Encode TX payload through `WireFrame` where applicable.
- Give RX frames stable correlation identity: session, device, frame sequence, optional ACK relation, duplicate marker.
- Generate a canonical node-id mapping for `u32` domain IDs and `u16` wire IDs.
- Remove synthetic `NodeId(0) → NodeId(1)` endpoints for non-`WireFrame` frames; leave unknown endpoints unknown.
- Fix stale pending RSSI/SNR in `parse_unsolicited_rx_frames`.
- Persist packet history with provenance and correlation fields.

**Acceptance criteria**
- Every authorized TX has a matching packet record.
- RX can be linked to TX only when a real sequence/ACK relationship exists.
- Unknown source/destination/metadata is never fabricated.
- Hardware and simulation packet histories remain visibly separate.

**Tests**
- TX staging → packet record → export roundtrip.
- Wire sequence wrap and duplicate detection.
- RSSI/SNR isolation across consecutive frames.
- Non-`WireFrame` RX keeps unknown endpoints.
- Storage roundtrip of correlation identity.

**Reuse:** `WireFrame`, `Packet`, `frames_to_packets`, `PacketAnalyzer`, `ExperimentRepository`.

---

### P0-3 — PDR/RTT/RSSI/SNR statistics

**Modules:** Packet Analyzer, Reports, Dashboard.

**Scope**
- Add a hardware-specific link session model that pairs authorized TX records with RX/ACK records.
- Compute PDR from distinct originating packets, not retries/hops.
- Use real send/receive timestamps for RTT; leave RTT unavailable when no ACK correlation exists.
- Keep measured RSSI/SNR separate from simulated or predicted values.
- Add throughput and channel utilization to `PacketStats`/`NetworkAnalytics` as inferred metrics with clear labels.

**Acceptance criteria**
- Hardware PDR/RTT are unavailable until TX↔RX correlation data exists.
- Latency is never derived from equal synthetic timestamps.
- Measured RSSI/SNR and inferred/predicted RSSI/SNR cannot be visually or exported as the same class.
- Throughput/utilization report the time window and assumed radio config.

**Tests**
- PDR with retries and duplicates counted correctly.
- RTT from paired timestamps; `None` when unpaired.
- Signal-quality separation by provenance.
- Throughput/utilization math against known packet/airtime fixtures.

**Reuse:** `PacketStats`, `NetworkAnalytics`, `HilComparison`, `ChannelModel::calculate_signal_quality`.

---

### P0-4 — Radio profiles and region validation

**Status:** 🚧 Partial — `RFReady` backend gate implemented (antenna + supported/matching band + enforced RF TX). Named profiles, frequency/power validation, and `IN865`/`CN470` remain.

**Modules:** Radio Configuration, Devices, Simulator.

**Scope**
- Add a named `RadioProfile` around `RadioConfiguration`: frequency, BW, SF, CR, power, preamble, header/CRC/LDRO.
- Add profile CRUD/persistence and a shared UI widget usable from simulator inspector and hardware view.
- Map profiles to Wio-E5 AT commands only when the device capability model says the command is supported.
- Add a domain validator combining region, device-reported region, frequency, TX power, antenna confirmation, duty cycle, and `RFReady`.
- Extend `RegionalBand` with `IN865`/`CN470` or explicitly remove them from the UI until supported.
- Use the active profile for hardware RX airtime and link-budget calculations.
- Add a standalone airtime calculator view/widget using the existing domain function.

**Acceptance criteria**
- A profile cannot be applied to hardware unless every relevant field is validated and RF-ready.
- Unsupported controls are disabled with a reason, not presented as working.
- Region mismatch blocks RF commands.
- Profile history is preserved and independent of measured data.

**Tests**
- Region/power/frequency validation matrix, including `IN865`/`CN470` and custom bands.
- Profile → command mapping for supported and unsupported capabilities.
- Airtime calculator reference vectors.
- Simulator and hardware views consume the same profile type.

**Reuse:** `RadioConfiguration`, `RegionalBand`, `calculate_time_on_air_ms`, inspector radio grid, hardware safety gate.

---

## P1 — Research depth

### P1-1 — Tests & Diagnostics module

**Scope:** wire the existing `BottomPanel`, add a diagnostics/worker command surface, guarded self-test, TXCW, RSSI scan, and result parsing. Keep real RF tests explicit and non-default.

**Acceptance:** diagnostics results are labeled measured only from a real device; mock results are clearly test-only; diagnostics tab is reachable from navigation.

**Reuse:** `BottomPanel`, hardware terminal, safety classifier, `HardwareSessionLog`.

### P1-2 — Sensors and typed telemetry

**Scope:** add `SensorReading`, units, calibration metadata, versioned telemetry schema, and a telemetry payload codec carried by `WireFrame`. Replace the simulator's formatted temperature string. Add a Sensors view using sparkline/metric/table widgets.

**Acceptance:** sensor data has provenance and unit metadata; no unlabeled scalar is interpreted as a physical quantity.

**Reuse:** `Packet.payload`, `WireFrame`, `HeroStatTile`, `draw_sparkline`, Analyzer table.

### P1-3 — Advanced simulation and metrics

**Scope:** traffic patterns (periodic/CBR/Poisson/burst), configurable payload size, node failure/recovery, explicit congestion/busy-fraction metric, capture/sensitivity/SNR threshold tests, throughput/utilization, percentiles, and metric time series.

**Acceptance:** simulator outputs remain deterministic for a seed; simulated metrics never become measured evidence.

**Reuse:** `SimulationEngine`, `ChannelModel`, `EventScheduler`, `NetworkAnalytics`.

### P1-4 — Experiment lifecycle depth

**Scope:** delete/archive/status, configuration diff, domain `ExperimentComparison`, saved simulation events via the existing table, and library-level JSON/CSV/Markdown export.

**Acceptance:** original experiment records are preserved; exports include provenance and assumptions; comparison distinguishes measured/simulated/inferred inputs.

**Reuse:** `Experiment`, `ExperimentRepository`, `SimulationEventRecord`, UI comparison, app export helpers.

### P1-5 — PPK2 hardening and power estimates

**Scope:** quote-aware CSV parsing, strict header validation, voltage samples, monotonic-time checks, row rejection report, timestamp-based `window_stats`, and move battery estimator into `radwio-import`/`radwio-analytics` as inferred calculations.

**Acceptance:** malformed rows are reported, not silently guessed; PPK2 acquisition protocol/support remains unverified until researched.

**Reuse:** `PPK2Dataset`, `SavedPowerDataset`, `PowerView`, `PowerWidget`.

---

## P2 — Completeness and presentation

### P2-1 — Standalone Terminal module

Extract the AT console from `HardwareView` into a reusable terminal component with command history, per-device sessions, and clear safety tier display.

### P2-2 — LoRaWAN research support

Add clearly labeled LoRaWAN research models: join flow, device classes, frame types, MAC commands, and gateway/network-server roles. Do not mix LoRaWAN frames with LoRa P2P `WireFrame v1` measurements.

### P2-3 — Help & Documentation module

Surface README, architecture, roadmap, PRD, ADRs, hardware checklist, research notes, and screenshots in-app via links or a doc viewer.

### P2-4 — Dashboard and Reports polish

After P0/P1 data is trustworthy, update dashboard tiles and report exports to use validated values and explicit empty states.

---

## Deferred / blocked until hardware is available

- Two-device PDR, RTT, ACK, and range experiments.
- Real TXCW/self-test validation.
- PPK2 probe acquisition workflow and electrical safety validation.
- Windows real serial validation on physical hardware.

These items require validated wiring, firmware documentation, region/antenna confirmation, and explicit authorization. Mock tests must not be counted as evidence for them.
