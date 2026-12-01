# radwio — Development Roadmap & Phase Status

| Phase | Milestone | Description | Status |
|:---:|:---|:---|:---:|
| **0** | **Technical Research & Spec** | Hardware matrix, packet formats (`WireFrame v1`), ADRs | ✅ Completed (baseline) |
| **1** | **Workspace & Desktop Shell** | Multi-crate Cargo workspace, OLED dark black theme, monochrome UI, navigation | ✅ Completed |
| **2** | **Domain Models & Persistence** | Pure domain entities, SQLite migrations (`001` + `002_power_datasets`) | ✅ Completed |
| **3** | **Star-Network Simulator** | Discrete-event engine, reproducible seeds, SX1262 TOA | ✅ Completed |
| **4** | **Advanced Simulation** | Co-SF collisions, capture effect, SNR/sensitivity thresholds, ACK/retries, duplicate filter | ✅ Completed |
| **5** | **Packet Analyzer & Analytics** | `NetworkAnalytics` loss breakdowns, Source filter, Event Timeline, per-node duty cycle | ✅ Completed |
| **6** | **Wio-E5 Hardware Integration** | Linux `/sys/class/tty` discovery, POSIX UART I/O, unsolicited RX polling, band/antenna safety gate | ✅ Completed |
| **7** | **PPK2 Power Profiling** | CSV import (`ms`/`uA` scaling), interactive window drag integration, battery estimator, SQLite archive | ✅ Completed |
| **8** | **Comparison & Export** | Saved experiment notes, side-by-side comparison, CSV/JSON/Markdown reports | ✅ Completed |
| **9** | **Mesh Networking** | `NodeRole::Relay`, BFS multi-hop routing, partition loss, live mesh canvas links | ✅ Completed |
| **10** | **Compliance, Dual-Node & CI** | Regional bands (`EU868`/`US915`/`AS923`/`AU915`), duty-cycle enforcement, dual Wio-E5 node detection, HIL & PPK2 quick reload, CI | ✅ Completed |
| **10** | **Compliance, HIL Replay & Polish** | Regional band/duty-cycle enforcement, sim-vs-hardware RSSI/SNR comparison in Reports, UI/ergonomics fixes | ⚠️ Completed with known issues |

---

## Phase 10 Notes

- Regional bands: `EU868` (1% duty cycle), `US915` (none), `AS923` (1%), `AU915` (none); enforced via a sliding window in `SimulationConfig` and reported as `loss_breakdown.duty_cycle_exceeded`. `IN865` and `CN470` appear in the hardware UI but have no `RegionalBand` variants yet.
- `HilComparison` is now wired to independent simulated and hardware packet slices, validates provenance, and returns an explicit unavailable state when the data cannot support a real comparison (see the Research Suite Phase 0 follow-up).
- UI verified at 1280×720 and 1920×1080; toolbar wrapping and card grids equalized; pill positioning fix.
- Cross-platform build support and a Windows/Linux CI matrix are tracked in `docs/BUILDING.md`.

---

## Research Suite Addendum — Phase 0 Audit

The new LoRa research suite starts with its own Phase 0 audit. This is separate from the baseline Phase 0–10 table above.

| Item | Status |
|:---|:---|
| Feature gap analysis | ✅ Completed — `docs/research-suite/PHASE0_FEATURE_GAP_ANALYSIS.md` |
| Dependency map | ✅ Completed — `docs/research-suite/PHASE0_DEPENDENCY_MAP.md` |
| Updated architecture | ✅ Completed — `docs/ARCHITECTURE.md` |
| Prioritized backlog | ✅ Completed — `docs/research-suite/PHASE0_PRIORITIZED_BACKLOG.md` |
| Baseline verification | ✅ Green at audit snapshot |
| P0 implementation | 🚧 In progress (P0-0 guardrails, HIL fix, CSV provenance, BottomPanel, RFReady gate done) |

### Phase 0 findings

- Reuse-first foundations are strong: `WireFrame`, `DeviceAdapter`, AT safety classifier, `RadioConfiguration`, simulation engine, SQLite repository, analytics, PPK2 importer, and shared UI widgets.
- Hard gaps: device capabilities, `PortDiscovered`/`Error` state assignment, TX/RX correlation, real PDR/RTT, radio profiles, typed telemetry, and library-level exports.
- Known correctness issues: stale RSSI/SNR risk, default radio config on hardware RX, and hardcoded TX sequence. The invalid HIL comparison path, dead `BottomPanel`, CSV provenance, missing backend RF gate, and unused hardware session logs have been fixed.
- No hardware support is claimed from mock tests. Two-device RTT/PDR, TXCW/self-test, and PPK2 acquisition remain unverified.

### Next implementation slice

1. P0-0 provenance and correctness guardrails.
2. P0-1 device management, capabilities, state, and reconnect; durable session logs are done.
3. P0-2 packet TX/RX lifecycle and correlation identity.
4. P0-3 PDR/RTT/RSSI/SNR statistics.
5. P0-4 radio profiles and region/frequency validation; the `RFReady` gate is already enforced.

Detailed acceptance criteria and tests are in `docs/research-suite/PHASE0_PRIORITIZED_BACKLOG.md`.

---

## Verification Summary

### Baseline workspace (Phases 0–10)

- [x] Application compiles cleanly in debug and release modes (`cargo build --workspace`, `cargo build --release --workspace`).
- [x] `cargo check --workspace`, `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets -- -D warnings` pass.
- [x] Automated unit and integration tests pass (`cargo test --workspace`).
- [x] Linux and Windows native builds are covered by CI and tagged release workflows.
- [x] Launchable desktop shell with OLED dark black scheme, breathable top toolbar, monochrome icons, and explicit button states.
- [x] Discrete-event simulator supporting co-SF collisions, capture effect, ACKs/retransmissions, duplicate detection, and BFS mesh routing.
- [x] Real Linux POSIX serial transport (`SerialWioE5Adapter`) with Category 1–5 AT safety tiers and unsolicited Wio-E5 RX capture.
- [x] PPK2 CSV analysis with trapezoidal mAh/mWh integration, drag windowing, battery life estimation, and SQLite persistence.

### Research-suite scope

- [x] Phase 0 audit artifacts produced.
- [x] Packet provenance persisted and exported: `Packet.source`, additive `003_packet_provenance` migration, and `source` columns in CSV exports.
- [ ] `Measured` / `Simulated` / `Inferred` provenance fully enforced for all derived analytics and remaining event/telemetry paths.
- [ ] Hardware TX/RX lifecycle, PDR/RTT, capabilities, radio profiles, and session replay implemented.
- [x] HIL comparison corrected: independent simulated/hardware inputs, provenance validated, explicit unavailable state.
- [ ] Real-device validation completed for two-device communication, RTT/PDR, TXCW/self-test, and PPK2 acquisition.
