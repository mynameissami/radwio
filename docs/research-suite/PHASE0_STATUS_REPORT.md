# Research Suite Phase 0 — Status Report

## Implemented

- Produced the four required Phase 0 artifacts:
  - `docs/research-suite/PHASE0_FEATURE_GAP_ANALYSIS.md`
  - `docs/research-suite/PHASE0_DEPENDENCY_MAP.md`
  - `docs/research-suite/PHASE0_PRIORITIZED_BACKLOG.md`
  - `docs/ARCHITECTURE.md` (updated from the baseline architecture)
- Updated `docs/ROADMAP.md` with a separate Research Suite Phase 0 audit section and corrected the Phase 10 HIL claim.
- Updated `docs/PRD.md` so provenance and `BottomPanel` statements match current implementation status.
- Preserved historical Phase 0–10 records and the existing `v0.1.0` release baseline.
- **Implemented P0-0 provenance and correctness guardrails:**
  - Added `DataSource::Inferred` variant
  - Added `source: DataSource` field to `Packet` struct and constructor
  - Updated all packet creation calls to include provenance:
    - Simulation: `DataSource::Simulation`
    - Hardware: `DataSource::Hardware`
    - Legacy storage rows: additive migration defaults to `Simulation`
    - Test cases: appropriate provenance variants
  - Added `Inferred` handling to UI provenance badges (analyzer and experiments views)
  - Added a distinct `Inferred` badge so inferred data is not labelled as simulation
  - Added `DataSource::from_str_opt` for honest persistence parsing
  - Fixed fmt formatting issues
- **Fixed the Reports HIL comparison:**
  - `ReportsView` now receives independent simulated and hardware packet slices
  - `HilComparison::compute` rejects same-source input and requires both sources to carry RSSI/SNR
  - The UI shows an explicit unavailable state instead of a misleading delta
  - Added analytics tests for acceptance, same-source rejection, missing provenance, and missing metadata
- **Added CSV provenance and persistence:**
  - Added additive migration `003_packet_provenance` (`packets.source`, default `Simulation`)
  - `save_packets`/`load_packets` round-trip `Packet.source`
  - All packet and hardware-log CSV exports now include a `source` column
  - Added storage round-trip, legacy migration, and CSV row tests
- **Made hardware sessions durable:**
  - The worker now creates a `HardwareSessionLog` per connect and mirrors new log entries with error/timeout/RX-frame counters
  - Disconnect, transport failure, and failed connects finalize and archive the session as JSON under `hardware_sessions/`
  - Clearing the live monitor no longer erases the durable session
  - The hardware view shows the active session id and counters for both nodes
  - Added incremental-sync, log-clear, JSON round-trip, and empty-session tests
- **Enforced the backend RF gate:**
  - Added `evaluate_rf_readiness`, `WioE5DeviceInfo::refresh_rf_state`, and `enforce_rf_gate`
  - `RFReady` now requires a responding device, verified antenna, supported band, and matching device-reported region
  - RF TX commands are rejected unless the backend state is `RFReady`
  - Added `SetRfVerification` worker command and UI blockers sourced from the backend gate
  - Added domain band-parsing, readiness, state-demotion, and enforcement tests

## Tested / Verified

Full verification contract passed after the documentation and code changes:

```text
cargo fmt --all -- --check                         PASS
cargo check --workspace                            PASS
cargo build --workspace                            PASS
cargo build --release --workspace                  PASS
cargo test --workspace                             PASS
cargo clippy --workspace --all-targets -- -D warnings PASS
```

Workspace tests: 44 passed, 0 failed across the test binaries.

## Not Implemented in Phase 0

- P0-1 is partially implemented: durable hardware session logs are wired. Device identity, typed capabilities, centralized state transitions, and reconnect remain.
- No P0-2 code changes were made (packet TX/RX lifecycle, history, sequence, correlation)
- No P0-3 code changes were made (PDR/RTT/RSSI/SNR statistics, throughput/utilization)
- P0-4 is partially implemented: the `RFReady` backend gate is enforced; radio profiles and full region/frequency validation remain.

## Unverified / Blocked

- Real two-Wio-E5 communication, RTT, ACK behaviour, and PDR.
- Real TXCW/self-test workflows.
- PPK2 electrical setup, acquisition protocol, and probe support.
- Windows real serial behaviour on physical hardware.
- Mock adapter tests prove software paths only and are not evidence of hardware support.

## Known Issues Recorded

1. ~~Reports HIL comparison is not independent~~ — **fixed**: provenance-checked, explicit unavailable state, tests added
2. ~~`BottomPanel` is unwired~~ — **fixed**: wired as a resizable, mode-aware bottom panel
3. ~~`RFReady` is never assigned and backend RF gating is absent~~ — **fixed**: `RFReady` is backend-derived and RF TX is rejected until armed
4. Hardware PDR/RTT use equal synthetic timestamps and cannot be trusted
5. ~~`HardwareSessionLog` is unused~~ — **fixed**: created per connect, synced, finalized, archived, and surfaced in the UI
6. Hardware RX uses default radio configuration
7. RSSI/SNR metadata can leak between frames
8. `IN865`/`CN470` UI options lack domain variants
9. Sensor telemetry is an unlabeled formatted string
10. ~~CSV reports lack provenance columns~~ — **fixed**: added `003_packet_provenance`, persistence round-trip, and `source` columns/tests
11. PPK2 parsing lacks strict validation

## Next Step

Start the remainder of P0-1 from `docs/research-suite/PHASE0_PRIORITIZED_BACKLOG.md`: device identity, typed capabilities, centralized state transitions, and reconnect. Session logging is already wired. This slice must land before hardware measurement claims are made.

No push was performed.
