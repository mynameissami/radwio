# radwio — Network Topology Hardware Validation Report

This document strictly separates software verification, mock-adapter validation, and physical hardware status.

---

## 1. Mock-Tested Hardware Functionality (`radwio-hardware`, `radwio-app`, `radwio-ui`)

- **Serial Port & Node Detection (`detect_wio_nodes`, `discover_serial_ports`):** Verified in unit tests (`test_detect_two_wio_nodes_from_serial_ports`) and missing-port handling (`test_real_serial_missing_port_returns_honest_error`).
- **Safety Classification & RF Pre-Flight Gate (`CommandSafety`, `enforce_rf_gate`):** Verified via `test_safety_classification_and_parsing`, `test_mock_adapter_safety_tier_rejection`, `rf_gate_rejects_transmission_until_armed`, `rf_gate_requires_device_antenna_and_matching_band`.
- **AT Response Parsing & Unsolicited RX Framing (`RxStreamAccumulator`, `+TEST: RXLRPKT`):** Verified via `test_parse_unsolicited_rx_frames_wio_e5`, `test_parse_wio_e5_test_rx_quoted_frame`, `test_rx_stream_accumulator_handles_split_chunks`, `test_mock_adapter_rx_parsing_integration`.
- **Hardware Topology Separation & Registry:** Verified via `hardware_topology_rebuild_preserves_simulation_and_custom_positions` (serial connection does not fabricate observed RF link or overwrite simulation topology) and `test_hardware_vs_sim_inspector_link_relay_and_bottom_tabs` (Hardware Mode hides simulated traffic profiles and renders `Not measured` instead of zeros).

---

## 2. Software & Simulator Validation (`radwio-domain`, `radwio-analytics`, `radwio-simulation`, `radwio-storage`, `radwio-ui`)

- **Viewport Transform & Canvas Interaction (`topology_canvas::tests`):** World-to-screen, screen-to-world roundtrip, cursor-centered zoom, gateway/node relative pan invariance, multi-zoom circle/link hit-testing, combined pan+zoom+drag, and fit-to-topology verified by unit tests.
- **Auto Layouts & Physical Deployment (`radwio-domain::topology::tests`):** Star/Circular/Force-Directed layout, manual position restore, and physical-coordinate Euclidean distance (isolated from canvas pixels) verified.
- **Directional Link Metrics (`radwio-analytics::tests`):** Forward/reverse asymmetry (`A->B` vs `B->A`), source provenance filtering (Simulation packets excluded from Hardware snapshot), missing RSSI/SNR `None` handling, sequence gaps, and stale-link detection verified.
- **SQLite Persistence (`radwio-storage::tests`):** Migration `004_topology_layouts_and_devices`, `SavedTopologyLayout` CRUD, `RegisteredHardwareDevice` CRUD, and experiment topology comparison queries verified.

---

## 3. Physical Hardware Validation Status

| Capability | Current Environment Status | Notes / Limitations |
|---|---|---|
| Single Wio-E5 USB UART connection & read-only probe (`AT`, `AT+VER`, `AT+ID`, `AT+MODE`, `AT+DR`, `AT+TEST=?`) | Previously observed in user hardware session; **not re-executed** inside current automated sandbox | No physical USB serial board attached inside verification sandbox. |
| Dual-node physical TX/RX, RSSI/SNR capture, bidirectional RF link metrics, RTT ping | **Hardware Unverified** (automated bench absent) | Requires two physical Wio-E5 / compatible LoRa transceivers tuned to identical frequency, SF, and bandwidth with 50-ohm antennas attached. |
| Physical multi-hop `Relay` packet forwarding on stock Wio-E5 AT firmware | **Unsupported on stock AT+TEST firmware** | Wio-E5 AT firmware does not provide an autonomous multi-hop mesh router; Relay inspector discloses this explicitly in Hardware Mode. |
| Nordic PPK2 direct USB acquisition | **Not Implemented** | PPK2 support in radwio is intentionally CSV dataset import/analysis (`radwio-import`). |
