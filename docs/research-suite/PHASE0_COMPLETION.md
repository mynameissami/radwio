# Phase 0 Completion Summary

**Date:** 2026-12-01  
**Commit:** `e0b41c0` (baseline) + Phase 0 implementation commits  
**Status:** ✅ Phase 0 complete  

## What Was Delivered

### 1. Provenance and Correctness Guardrails (P0-0)

✅ **DataSource enum extended**  
- Added `Inferred` variant alongside `Simulation`, `Hardware`, `ImportedMeasurement`
- Updated `as_str()` to support all variants
- Added `DataSource::from_str_opt` so persisted labels round-trip without silently reclassifying data

✅ **Packet struct provenance tracking**  
- Added `source: DataSource` field to `Packet`
- Updated `Packet::new` constructor signature
- All packet creation sites updated with explicit provenance:
  - Simulation: `DataSource::Simulation`
  - Hardware: `DataSource::Hardware`
  - Legacy storage rows: migration default `Simulation` (they predate provenance and were simulation records)
  - Test cases: appropriate variants

✅ **UI provenance badge updates**  
- `radwio-ui/src/views/analyzer.rs`: Added `Inferred` case to provenance string match
- `radwio-ui/src/widgets/pill.rs`: Added a distinct `Inferred` badge; inferred data is no longer depicted as simulation
- `radwio-ui/src/views/experiments.rs`: Maps `DataSource::Inferred` to the `Inferred` badge

### 1a. Reports HIL Comparison (P0-0 follow-up)

✅ **Independent sim-vs-hardware comparison**  
- `ReportsView::show` now receives separate simulated and hardware packet slices (previously both sides came from one active slice)
- `HilComparison::compute` now enforces provenance: simulated packets must be `DataSource::Simulation`, hardware packets must be `DataSource::Hardware`
- Returns `None` (and the UI shows an explicit unavailable state) when either side is missing, same-source, or lacks RSSI/SNR metadata
- Deltas are rendered with an `Inferred` provenance badge; counts show the basis of the comparison
- Added analytics tests: independent-source acceptance, same-source rejection, missing-provenance rejection, missing-metadata rejection

### 1b. CSV Export Provenance & Persistence

✅ **Additive SQLite migration**  
- Added `003_packet_provenance` with `ALTER TABLE packets ADD COLUMN source TEXT NOT NULL DEFAULT 'Simulation'`
- Existing databases remain readable; legacy rows are backfilled as `Simulation` (their actual prior source)
- Tested by simulating a pre-003 database and verifying the migration preserves old rows

✅ **Packet persistence round-trip**  
- `save_packets` now writes `Packet.source`
- `load_packets` reads and parses provenance via `DataSource::from_str_opt`
- Storage test asserts Simulation and Hardware packets keep their source across save/load

✅ **CSV exports include `source`**  
- Simulation packet CSV: `source` column per row
- Hardware RX packet CSV: `source` column per row
- Hardware log CSV: `source` column (`Hardware`) per row
- Added app-level CSV formatting tests for all three row types

✅ **Build verification**  
- `cargo fmt --all -- --check` ✅
- `cargo check --workspace` ✅
- `cargo build --workspace` ✅
- `cargo build --release --workspace` ✅
- `cargo test --workspace` (44 passed, 0 failed) ✅
- `cargo clippy --workspace --all-targets -- -D warnings` ✅

### 1c. Backend RF Gate (`RFReady`)

✅ **`RFReady` is now assigned by the backend**  
- Added `evaluate_rf_readiness` and `WioE5DeviceInfo::refresh_rf_state` in `radwio-hardware`
- The gate requires: a responding device, an explicitly verified 50-ohm antenna, a supported regional band, and a matching device-reported region
- Unknown or mismatched region metadata keeps the gate closed rather than guessing
- `RFReady` is demoted automatically when a precondition stops holding

✅ **RF transmissions are enforced server-side**  
- Added `enforce_rf_gate`; RF-emitting commands are rejected unless the device state is `RFReady`
- The worker applies the gate before every hardware command, including secondary-node commands
- Worker command `SetRfVerification` updates the gate state; the app sends it when the band/antenna change or on connect

✅ **UI reflects backend authority**  
- The guarded-command dialog calls `evaluate_rf_readiness` and lists the exact blockers
- Configuration changes require explicit confirmation but do not arm RF; RF TX still requires `RFReady`

✅ **Tests**  
- Domain band-label parsing (supported vs unspecified/custom)
- RF readiness acceptance, antenna/band/region rejection, and state demotion
- RF transmission rejection until `RFReady`

### 1d. Durable Hardware Sessions

✅ **`HardwareSessionLog` is now used end-to-end**  
- The worker creates a fresh session per connect, mirrors new live log entries, and keeps error/timeout/RX-frame counters
- Disconnect, transport failure, and failed connects finalize the session and archive it as JSON under `hardware_sessions/`
- Clearing the live monitor does not erase the durable session
- The hardware view shows the active session id and counters for both Wio nodes
- Added tests for incremental sync, log-clear floors, JSON round-trip, and empty-session rejection

> Session archives are local audit artifacts. They do not imply validated hardware behaviour.

### 2. Documentation Artifacts

✅ `docs/research-suite/PHASE0_FEATURE_GAP_ANALYSIS.md` — comprehensive gap analysis across hardware, simulation, UI
✅ `docs/research-suite/PHASE0_DEPENDENCY_MAP.md` — workspace dependencies, data flows, concurrency, persistence, UI mapping
✅ `docs/research-suite/PHASE0_PRIORITIZED_BACKLOG.md` — prioritized implementation queue (P0–P2)
✅ `docs/ARCHITECTURE.md` — updated architecture document with provenance, safety, and reuse seams
✅ `docs/ROADMAP.md` — updated Phase 10 notes (corrected HIL comparison claim), added Research Suite Phase 0 audit section
✅ `docs/PRD.md` — updated provenance description and BottomPanel note
✅ `docs/research-suite/PHASE0_STATUS_REPORT.md` — this summary

### 3. Preserved Historical Baseline

- Phase 0–10 records remain intact in `ROADMAP.md`
- `v0.1.0` tag and release artifacts preserved
- No breaking changes to existing API or data model

## What Remains

| Area | Status |
|---|---|
| P0-1: Device management, capabilities, state, reconnect, session logs | 🚧 Partial — durable session logs done; identity/capabilities/state/reconnect remain |
| P0-2: Packet TX/RX lifecycle, history, sequence, correlation | ⏳ Not started |
| P0-3: PDR/RTT/RSSI/SNR statistics, throughput/utilization | ⏳ Not started |
| P0-4: Radio profiles, region validation, RFReady enforcement | 🚧 Partial — RFReady gate enforced; radio profiles/region-frequency validation remain |
| HIL comparison in Reports (independent measured vs simulated) | ✅ Fixed (provenance-checked, explicit unavailable state) |
| CSV export provenance column | ✅ Persisted + exported (`003_packet_provenance`) |
| BottomPanel wiring | ✅ Wired (resizable, mode-aware) |
| RFReady backend gate | ✅ Assigned and enforced (antenna + matching band) |
| HardwareSessionLog usage | ✅ Created, synced, finalized, archived, and surfaced in the UI |

## Next Steps

Start the remainder of **P0-1** from `docs/research-suite/PHASE0_PRIORITIZED_BACKLOG.md`:
- Extend `SerialPortInfo`/`WioE5DeviceInfo` with VID/PID, serial number, firmware, region, mode
- Add typed `DeviceCapabilities` record
- Centralize worker state-transition function
- Assign `PortDiscovered` and `Error`; update `last_response_ms` and `WioE5DeviceInfo.error`
- Add bounded manual/auto reconnect with retry budget, backoff, re-query
- Parse `+CH` and `+ERROR`; classify `TXLRPKT`, `RXLRPKT`, `TXCW`, self-test explicitly

---

**Signed off:** Phase 0 audit and P0-0 implementation complete. No push was performed.