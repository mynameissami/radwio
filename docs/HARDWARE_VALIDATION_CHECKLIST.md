# Physical Wio-E5 Hardware Validation Checklist

## Prerequisites
- [ ] Seeed Studio Wio-E5 Development Kit (Wio-E5-HF module, firmware 4.0.11)
- [ ] USB-C cable for UART + power
- [ ] Linux host with `/sys/class/tty` access (ttyUSB/ttyACM)
- [ ] 50-ohm antenna (mandatory for RF transmission tests)
- [ ] Local spectrum allocation verified (EU868/US915/AS923/etc.)

## Safety Notes
- **No RF transmissions without antenna attached** — AT+TEST=TXLRPKT requires external 50-ohm antenna
- **No configuration changes by default** — all commands are read-only unless explicitly confirmed
- **No firmware operations** — AT+DFU, AT+FDEFAULT, AT+RESET are permanently disabled
- **No destructive writes** — EEPROM, flash, sleep commands blocked

---

## Phase 1: Read-Only Discovery (Category 1 & 2)

### 1. Serial Port Discovery
- [ ] Application detects `/dev/ttyUSB0` (or ttyACM*) in port dropdown
- [ ] Port description shows subsystem (usb/acm/pci)
- [ ] Auto-selects first port if none selected

### 2. Connection Establishment
- [ ] "Connect Hardware" button enabled only when port selected
- [ ] Baud rate 9600 (Wio-E5 default) configured
- [ ] Connection state progresses: `Disconnected` → `PortOpened` → `DeviceResponding` → `InfoRetrieved`
- [ ] State pill turns green when `DeviceResponding` or higher
- [ ] Log shows: `Connected to /dev/ttyUSB0 (9600 8N1)`

### 3. Safe Read-Only Queries
- [ ] Quick buttons: `AT`, `AT+VER`, `AT+ID`, `AT+MODE=?`, `AT+DR=?`, `AT+CH=?`
- [ ] All return valid responses (no `+ERROR`, no timeout)
- [ ] Device info panel populated with:
  - Firmware: `4.0.11`
  - DevAddr: `26:01:27:85` (example)
  - DevEui: `2C:F7:F1:20:32:30:A5:68` (example)
  - Mode: `TEST` or `NORMAL`
  - Region: `EU868` / `US915` / `AS923` / `AU915` / `CN470` / `IN865`
  - Data Rate: `DR0` - `DR5`
- [ ] Log shows TX/RX pairs for each command
- [ ] `last_response_ms` updates on successful responses

### 4. Manual AT Terminal
- [ ] Input box accepts AT commands
- [ ] Live safety classification pill (green/yellow/red)
- [ ] Category 1-2 (ReadOnlyInfo/ReadOnlyConfig) send immediately
- [ ] Category 3-4 (ConfigChange/RfTransmission) trigger confirmation dialog
- [ ] Category 5 (Dangerous) blocked with "Prohibited" error

---

## Phase 2: Antenna & Regional Band Verification (RF Ready)

### 5. Pre-Flight Safety Gate
- [ ] Regional Band dropdown must be set to specific allocation (not "Unspecified")
- [ ] "50-ohm antenna attached" checkbox must be checked
- [ ] Connection state shows `RF Ready (Antenna + Band Verified)` only when both satisfied
- [ ] RF Transmission commands (AT+TEST=TXLRPKT) only allowed in `RFReady` state

### 6. WireFrame TX Staging
- [ ] "Stage WireFrame TX" button generates valid AT+TEST=TXLRPKT,"HEX" command
- [ ] Command appears in manual input box
- [ ] Safety classification shows "RfTransmission" (yellow)
- [ ] "Confirm & Send" button enabled only when gate ready
- [ ] On confirm: `+OK` response received, log shows TX

---

## Phase 3: Unsolicited RX Capture

### 7. Live Air Capture
- [ ] With another LoRa transmitter nearby on same channel/SF
- [ ] Unsolicited RX frames appear in log with `[RX] +TEST: LEN:xx, RSSI:xx, SNR:xx`
- [ ] Parsed into `HardwareRxFrame` with payload, RSSI, SNR
- [ ] `hardware_packets` count increments in ReportsView
- [ ] HIL Comparison in ReportsView shows Sim vs HW RSSI/SNR deltas

---

## Phase 4: Connection Resilience

### 8. Device Removal Detection
- [ ] Unplug Wio-E5 while connected
- [ ] Worker thread detects `POLLERR`/`POLLHUP`/`POLLNVAL`
- [ ] Log shows: "Serial device disconnected during read"
- [ ] Connection state reverts to `Disconnected`
- [ ] `hardware_connected` flag in app set to `false`
- [ ] Port path cleared from device info

### 9. Device Reinsertion
- [ ] Plug Wio-E5 back in (may get new ttyUSB1)
- [ ] "Scan Ports" refreshes port list
- [ ] Select new port, click "Connect Hardware"
- [ ] Connection re-established, state machine restarts
- [ ] Previous session logs retained in `HardwareSessionLog`

### 10. Timeout Handling
- [ ] `AT` command timeout: 1000ms (non-blocking poll every 80ms)
- [ ] Read response timeout: 1000ms per AT command
- [ ] RX polling timeout: 120ms idle after first byte
- [ ] On timeout: Log shows ERR entry, device_info.error populated
- [ ] Connection remains open but error state shown
- [ ] Retry logic: manual reconnect required (no auto-retry to avoid spamming)

---

## Phase 5: Session Logging

### 11. Persistent Session Log
- [ ] On connect: `HardwareSessionLog` created with session_id
- [ ] Records:
  - Session ID (UUID)
  - Started/Ended timestamps
  - Device info (firmware, DevAddr, DevEui, Mode, Region, DR)
  - Port path, baud rate
  - All log entries (TX/RX/SYS/ERR)
  - Error count, timeout count, RX frame count
- [ ] On disconnect/cleanup: `finalize()` called, `ended_at` set
- [ ] Duration calculation available via `duration_ms()`
- [ ] Serialized to SQLite via `Experiment` table (source=Hardware)

---

## Phase 6: Validation Criteria

### 12. Success Metrics
- [ ] `cargo test --workspace` passes (11 hardware tests + all others)
- [ ] `cargo fmt --check` passes
- [ ] `cargo clippy --workspace --all-targets -- -D warnings` passes
- [ ] `cargo build --release --workspace` passes
- [ ] No `unwrap()` panics in hardware flow
- [ ] No memory leaks in worker threads
- [ ] Crossbeam channels properly closed on shutdown

### 13. Provenance Integrity
- [ ] Hardware packets tagged `DataSource::Hardware`
- [ ] Sim packets tagged `DataSource::Simulation`
- [ ] PPK2 datasets tagged `DataSource::ImportedMeasurement`
- [ ] Export CSV/JSON/Markdown includes provenance column
- [ ] ReportsView shows correct provenance badge

---

## Phase 7: Regression Tests

### 14. Mock Adapter Tests (11 tests)
- [ ] Connection failure (NotConnected)
- [ ] Malformed response handling (empty, non-AT, response-only)
- [ ] Device disconnection (NotConnected error)
- [ ] Reconnection cycle (connect/disconnect/connect)
- [ ] RX parsing integration (RSSI/SNR extraction)
- [ ] Safety tier rejection (ReadOnlyInfo OK, ConfigChange requires confirmation, RfTransmission requires confirmation, Dangerous rejected)

### 15. Real Hardware Tests (Manual)
- [ ] All quick buttons return valid responses
- [ ] Safety confirmation dialogs appear for guarded commands
- [ ] RF commands blocked until antenna + band verified
- [ ] Hot-plug removal/insertion handled gracefully
- [ ] Timeout errors logged and recoverable
- [ ] Session log persisted and queryable

---

## Sign-off

**Engineer:** _________________________  
**Date:** _________________________  
**Hardware Serial:** _________________________  
**Firmware Verified:** 4.0.11  
**Regional Band:** _________________________  
**Antenna Attached:** Yes / No  
**All Tests Pass:** Yes / No  

---
*Generated by radwio development process. Phase 10: Physical Wio-E5 Hardware Validation*