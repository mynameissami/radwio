# radwio — Quality Audit & Verification Matrix

This document records the comprehensive feature-by-feature verification pass across the `radwio` Rust workspace (`radwio-domain`, `radwio-simulation`, `radwio-analytics`, `radwio-storage`, `radwio-import`, `radwio-hardware`, `radwio-ui`, `radwio-app`).

## Verification Methodology

To avoid conflating simulated or mocked runs with physical hardware behavior, verification is tracked across four separate tiers:

1. **Unit Tests:** Pure logic, math, parsers, WireFrame codec, analytics edge cases, and persistence schemas.
2. **Mock Hardware Tests:** `MockDeviceAdapter` lifecycle, AT safety classification, malformed responses, timeouts, and stream chunking in `radwio-hardware`.
3. **Simulator Tests:** Deterministic ChaCha8 discrete-event LoRa simulation engine (`SimulationEngine`) and star/mesh scenarios in `radwio-simulation` + `radwio-app/tests/simulation_flow.rs`.
4. **Physical Hardware Tests:** Live USB-UART interaction with physical Seeed Studio Wio-E5 / Wio-E5 Mini boards. Items not directly tested end-to-end on physical hardware in the current verification environment remain explicitly marked **No** under Hardware Verified / **Hardware Unverified** where appropriate.

**Allowed Status Classifications:** `Working`, `Partially Working`, `Broken`, `UI Only`, `Mock Only`, `Not Implemented`, `Hardware Unverified`.

---

## Feature Verification Matrix (Post-Fix Audit)

| Feature | UI Exists | Logic Exists | Integration Works | Tests Pass | Hardware Verified | Status |
|---|---|---|---|---|---|---|
| **Dashboard Overview** | Yes | Yes | Yes (Routes Sim vs. HW packets/events cleanly) | Yes (Dark & Light UI render) | No | **Working** |
| **Serial Port Discovery** | Yes | Yes | Yes | Yes (Unit/Mock) | Yes (Linux `/dev/ttyUSB*` observed in session) | **Working** |
| **Hardware Connection State Machine** | Yes | Yes | Yes | Yes (Mock + missing-port check) | Yes (Connect/probe observed in session) | **Working** |
| **Serial UART Transport (`serialport`)** | Yes | Yes | Yes | Yes (Real missing-port error test + Mock) | Yes (Wio-E5 Mini / Dev Kit observed in session) | **Working** |
| **Wio-E5 Dual-Node Communication (TX/RX)** | Yes | Yes | Yes (Dual-port worker bridge & AT TEST/LW routing) | Yes (Mock RX/TX + frame parser) | Partial (Live dual-node bench validation outside current sandbox) | **Hardware Unverified** |
| **Device Information Retrieval (`AT+VER`/`ID`/`MODE`/`DR`)** | Yes | Yes | Yes | Yes (Mock + parser unit tests) | Yes (Observed in session) | **Working** |
| **Radio Configuration & RF Safety Gate** | Yes | Yes | Yes | Yes (Unit `rf_gate_*` tests) | Partial | **Working** |
| **Packet Transmission (Sim & HW)** | Yes | Yes | Yes | Yes (Sim + Mock) | Partial (Confirmed AT TX in HW session; full RF matrix unverified) | **Hardware Unverified** |
| **Packet Reception & Unsolicited Stream** | Yes | Yes | Yes (`RxStreamAccumulator` + background polling) | Yes (Mock split-chunk & `+TEST: RXLRPKT` tests) | Partial (Live RX reported working by user; automated HW test absent) | **Hardware Unverified** |
| **Packet History & Table Filtering** | Yes | Yes | Yes | Yes (UI render + analytics) | N/A | **Working** |
| **WireFrame v1 Decoding & Hex Viewer** | Yes | Yes | Yes | Yes (`test_wire_frame_roundtrip_and_crc_verification`) | N/A | **Working** |
| **Packet Statistics (`PacketStats`)** | Yes | Yes | Yes (Recomputed on mode toggle & guarded per mode) | Yes (Unit tests) | N/A | **Working** |
| **RSSI & SNR Visualization** | Yes | Yes | Yes | Yes (UI render + `HilComparison` tests) | No | **Hardware Unverified** |
| **PDR & Packet-Loss Breakdown** | Yes | Yes | Yes | Yes (`radwio-analytics` 9/9 tests) | N/A | **Working** |
| **RTT & Comm Test / Ping Suite** | Yes | Yes | Yes | Yes (`test_rtt_stats_percentiles_and_timeouts`) | No | **Hardware Unverified** |
| **LoRa Time-on-Air (Airtime) Calculation** | Yes | Yes | Yes | Yes (`test_sf_impacts_toa`, `test_time_on_air_positive_and_realistic`) | N/A | **Working** |
| **Network Discrete-Event Simulator** | Yes | Yes | Yes | Yes (`radwio-simulation` 7/7 + E2E test) | N/A | **Working** |
| **Virtual Nodes & Interactive Topology Canvas** | Yes | Yes | Yes | Yes (UI render + E2E) | N/A | **Working** |
| **Sensor Integration & Telemetry** | No | No | No | N/A | No | **Not Implemented** |
| **Experiment Management (SQLite Save/Load/Compare/Notes)** | Yes | Yes | Yes (Saves Sim or HW packets matching active mode) | Yes (`radwio-storage` + E2E) | N/A | **Working** |
| **Dataset Import (PPK2 CSV)** | Yes | Yes | Yes (Rejects `NaN`/`Inf` & invalid voltage) | Yes (`radwio-import` 4/4) | No (PPK2 USB not connected) | **Working** |
| **Power Analysis View & Battery Estimator** | Yes | Yes | Yes | Yes (UI render + import tests) | N/A | **Working** |
| **Direct Nordic PPK2 USB Acquisition** | No (Explicitly CSV import only) | No | No | N/A | No | **Not Implemented** |
| **LoRaWAN Full Stack (OTAA/ABP Server)** | Partial (Band/capability badges & AT commands) | Partial (AT passthrough only) | Partial (No built-in NS/join server) | Yes (Profile/capability unit tests) | No | **Partially Working** |
| **AT Terminal & Safety Tiers** | Yes | Yes | Yes | Yes (`test_safety_classification_and_parsing`, `test_mock_adapter_safety_tier_rejection`) | Partial | **Working** |
| **Logging, Session Archive & Error Reporting** | Yes | Yes | Yes (`WorkerResponse::Error` surfaced via dismissible UI banner) | Yes (`archive_session` tests) | Partial | **Working** |
| **Export & Reporting (CSV / JSON / Markdown)** | Yes | Yes | Yes | Yes (`csv_tests` in `radwio-app`) | N/A | **Working** |
| **Application Settings (SQLite Path & Updates)** | Yes | Yes | Yes (Async background update check + honest read-only DB path) | Yes (`updates::tests` 6/6 + UI render) | N/A | **Working** |
| **Theme Management (Dark / Light Mode)** | Yes | Yes | Yes (Live Dark/Light switching + JSON persistence across restarts) | Yes (Dark & Light render + persistence tests) | N/A | **Working** |

---

## Detailed Audit Findings & Source References

### 1. Broken / Blocking Update Checker (`radwio-app/src/app.rs`, `radwio-ui/src/views/settings.rs`)
- **Blocking UI-thread HTTP call:** `RadwioApp::ui` (`crates/radwio-app/src/app.rs:1144-1150`) invokes `let _ = check_for_update(env!("CARGO_PKG_VERSION"), REPOSITORY);` synchronously on the UI thread every 5 seconds, stalling the UI for up to 10 seconds when offline or rate-limited and discarding the returned `Result`.
- **Dead Settings Button:** `SettingsView::show` (`crates/radwio-ui/src/views/settings.rs:65-68`) renders `if ui.button("Check for updates").clicked() { /* placeholder */ }` with an empty body and no callback back to `RadwioApp`.
- **No "Up to date" feedback:** `SettingsView` only renders a pill when `update_info.latest_version` is non-empty, leaving the user with zero visual confirmation when the current version matches the latest release.

### 2. Misleading Mutable Database Path (`radwio-ui/src/views/settings.rs`)
- `SettingsView::show` (`crates/radwio-ui/src/views/settings.rs:33-36`) exposes `&mut db_path` inside an editable `egui::TextEdit::singleline`, yet `SimulationWorker` opens SQLite once at startup (`crates/radwio-app/src/main.rs`) and has no command to reload or persist `db_path`. Edits appear accepted in UI state and silently vanish on restart.

### 3. Hardware vs. Simulation Data Bleeding (`radwio-app/src/app.rs`)
- **Dashboard packets/events in Hardware Mode:** `RadwioApp::ui` (`crates/radwio-app/src/app.rs:1400-1406`) passes `&self.packets` and `&self.events` (simulation buffers) to `DashboardView::show` even when `!self.is_simulation_mode`, whereas `BottomPanel` and `AnalyzerView` switch to `&self.hardware_packets` and `&self.hardware_events`.
- **Stale `self.stats` on Mode Toggle:** Switching between Simulation and Hardware in `TopToolbar` does not recompute `self.stats` until a subsequent update arrives, temporarily showing Simulation PDR/latency in Hardware mode (or vice versa).
- **Saving Hardware Experiments:** `WorkerCommand::SaveExperiment` (`crates/radwio-app/src/worker.rs:1028-1057`) unconditionally persists `engine.packet_history` even when `source == DataSource::Hardware`.

### 4. Invisible Worker Errors (`radwio-app/src/app.rs`)
- `RadwioApp::poll_worker_responses` (`crates/radwio-app/src/app.rs:414-416`) handles `WorkerResponse::Error(err)` solely with `tracing::error!`, providing no visible feedback in the GUI when saving/loading experiments or power datasets fails.

### 5. CSV Import Validation Edge Cases (`radwio-import/src/lib.rs`)
- `PPK2Dataset::parse_csv_with_metadata` (`crates/radwio-import/src/lib.rs:45-135`) parses floats via `str::parse::<f64>()`, which in Rust accepts `"NaN"` and `"inf"`. It also accepts `supply_voltage_v <= 0.0` or non-finite values without returning an `ImportError`.

### 6. Missing Light Mode & Hardcoded Dark Colors (`radwio-ui/src/`)
- `Theme::palette()` (`crates/radwio-ui/src/theme.rs:77-79`) always returns `Palette::default_cyber_dark()`.
- Legacy dark constants (`Theme::BG_VOID`, `BG_PANEL`, `BG_CARD`, `TEXT_*`, `BORDER_*`, `ACCENT_*`) are referenced directly in `components/{badge,card,metric,signal}.rs`.
- Additional hardcoded dark fills/white strokes exist in `theme.rs` (`Visuals::dark()`, `Color32::WHITE`), `widgets/{pill,device_status,power_widget,stat_tile,metrics_chart,quick_controls}.rs`, `views/{dashboard,hardware,power,topology}.rs`, and `icons.rs`.
- There is no persisted user theme preference across restarts.

---

## Automated Test Summary (Post-Fix)

Observed from `cargo fmt --check && cargo check --workspace && cargo build --workspace && cargo build --release --workspace && cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings`:

- `radwio-analytics`: 9 passed, 0 failed (unit tests)
- `radwio-app` unit tests: 13 passed, 0 failed (unit, worker session, CSV, update parser, and theme persistence tests)
- `radwio-app` integration (`simulation_flow.rs`): 1 passed, 0 failed (simulator + SQLite E2E)
- `radwio-domain`: 4 passed, 0 failed (radio ToA + WireFrame CRC)
- `radwio-hardware`: 17 passed, 0 failed (unit + `MockDeviceAdapter` + missing serial port error test; 0 live hardware tests)
- `radwio-import`: 4 passed, 0 failed (PPK2 CSV unit + NaN/voltage validation tests)
- `radwio-simulation`: 7 passed, 0 failed (discrete-event simulator tests)
- `radwio-storage`: 2 passed, 0 failed (SQLite migrations & CRUD)
- `radwio-ui`: 4 passed, 0 failed (1280x720 & 1920x1080 headless Dark & Light Mode rendering + theme contrast tests)
- **Total:** 61 passed, 0 failed, 0 ignored.
