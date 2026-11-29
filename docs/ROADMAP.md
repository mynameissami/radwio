# radwio — Development Roadmap & Phase Status

| Phase | Milestone | Description | Status |
|:---:|:---|:---|:---:|
| **0** | **Technical Research & Spec** | Hardware matrix, packet formats (`WireFrame v1`), ADRs | ✅ Completed |
| **1** | **Workspace & Desktop Shell** | Multi-crate Cargo workspace, OLED dark black theme, monochrome UI, navigation | ✅ Completed |
| **2** | **Domain Models & Persistence** | Pure domain entities, SQLite migrations (`001` + `002_power_datasets`) | ✅ Completed |
| **3** | **Star-Network Simulator** | Discrete-event engine, reproducible seeds, SX1262 TOA | ✅ Completed |
| **4** | **Advanced Simulation** | Co-SF collisions, capture effect, SNR/sensitivity thresholds, ACK/retries, duplicate filter | ✅ Completed |
| **5** | **Packet Analyzer & Analytics** | `NetworkAnalytics` loss breakdowns, Source filter, Event Timeline, per-node duty cycle | ✅ Completed |
| **6** | **Wio-E5 Hardware Integration** | Linux `/sys/class/tty` discovery, POSIX UART I/O, unsolicited RX polling, band/antenna safety gate | ✅ Completed |
| **7** | **PPK2 Power Profiling** | CSV import (`ms`/`uA` scaling), interactive window drag integration, battery estimator, SQLite archive | ✅ Completed |
| **8** | **Comparison & Export** | Saved experiment notes, side-by-side comparison, CSV/JSON/Markdown reports | ✅ Completed |
| **9** | **Mesh Networking** | `NodeRole::Relay`, BFS multi-hop routing, partition loss, live mesh canvas links | ✅ Completed |
| **10** | **Compliance, HIL Replay & Polish** | Regional band/duty-cycle enforcement, sim-vs-hardware RSSI/SNR comparison in Reports, UI/ergonomics fixes | ✅ Completed |

---

## Phase 10 Notes

- Regional bands: `EU868` (1% duty cycle), `US915` (none), `AS923` (1%), `AU915` (none); enforced via a sliding window in `SimulationConfig` and reported as `loss_breakdown.duty_cycle_exceeded`.
- Hardware-in-the-loop: `HilComparison` in `radwio-analytics` compares simulated vs captured hardware RSSI/SNR, surfaced in `ReportsView`.
- UI verified at 1280×720 and 1920×1080; toolbar wrapping and card grids equalized; pill positioning fix.
- Cross-platform build support and a Windows/Linux CI matrix are tracked in `docs/BUILDING.md`.

---

## Verification Summary (Phases 0–10)

- [x] Application compiles cleanly in debug and release modes (`cargo build --release --workspace`).
- [x] All 8 workspace crates maintain strict architectural & provenance boundaries (`Simulation` / `Hardware` / `ImportedMeasurement`).
- [x] Launchable desktop shell with OLED dark black scheme, breathable top toolbar, monochrome icons, and explicit button states.
- [x] Discrete-event simulator supporting co-SF collisions, capture effect, ACKs/retransmissions, duplicate detection, and BFS mesh routing.
- [x] Real Linux POSIX serial transport (`SerialWioE5Adapter`) with Category 1–5 AT safety tiers and unsolicited Wio-E5 RX capture.
- [x] PPK2 CSV analysis with trapezoidal mAh/mWh integration, drag windowing, battery life estimation, and SQLite persistence.
- [x] Automated unit & integration tests (`cargo test --workspace`), `cargo fmt --check`, and `cargo clippy --workspace --all-targets -- -D warnings` passing.
