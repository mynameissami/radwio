# LoRaScope — Development Roadmap & Phase Status

| Phase | Milestone | Description | Status |
|:---:|:---|:---|:---:|
| **0** | **Technical Research & Spec** | Hardware matrix, packet formats, ADRs | ✅ Completed |
| **1** | **Workspace & Desktop Shell** | Multi-crate Cargo workspace, egui layout, navigation | ✅ Completed |
| **2** | **Domain Models & Persistence**| Pure domain entities, SQLite schema & migrations | ✅ Completed |
| **3** | **Star-Network Simulator** | Discrete-event engine, reproducible seeds, TOA | ✅ Completed |
| **4** | **Advanced Simulation** | Channel collisions, fading models, node failover | 🔲 Next Phase |
| **5** | **Packet Analyzer & Analytics**| Enhanced histograms, airtime distribution charts | 🔲 Scheduled |
| **6** | **Wio-E5 Hardware Integration**| Serial port discovery, read-only AT queries | 🔲 Scheduled |
| **7** | **PPK2 Power Profiling** | CSV waveform import, current/charge statistics | 🔲 Scheduled |
| **8** | **Comparison & Export** | Multi-run comparisons, CSV/JSON report exports | 🔲 Scheduled |
| **9** | **Mesh Networking** | Multi-hop routing abstraction, relay nodes | 🔲 Future |

---

## Milestone 1 Acceptance Verification (Phases 1–3)

- [x] Application compiles cleanly in debug and release modes with zero warnings.
- [x] All 8 workspace crates scaffolded with strict boundaries.
- [x] Launchable desktop shell with dark engineering analyzer layout.
- [x] Functional discrete-event simulator with deterministic seed reproducibility.
- [x] Interactive 2D topology canvas with node dragging and transmission pulse animations.
- [x] Embedded SQLite migrations and experiment persistence working end-to-end.
- [x] Automated unit and integration tests passing (`cargo test --workspace`).
- [x] `cargo fmt --check` and `cargo clippy --workspace -- -D warnings` passing.
