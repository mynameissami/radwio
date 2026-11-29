# Phase 10: Physical Wio-E5 Hardware Validation - Implementation Plan

## Audit Summary (Existing Implementation)

### ✅ Already Implemented
- Serial port discovery via `/sys/class/tty` (Linux only)
- POSIX serial UART transport (`SerialWioE5Adapter`)
- AT command safety classification (5 tiers)
- Unsolicited RX polling in background thread
- Basic connection/disconnect lifecycle
- Hardware logs with direction (TX/RX/SYS/ERR)
- Device info parsing from AT responses
- Mock adapter for testing
- UI with port selection, baud rate, regional band, antenna verification
- Safety-gated AT command terminal with confirmation dialogs

### ❌ Missing / Incomplete
1. **Connection State Machine** - No explicit states (Discovered, PortOpened, DeviceResponding, InfoRetrieved, RFReady)
2. **Hardware Diagnostics** - UI doesn't distinguish between open port vs working device
3. **Safe Read-Only Command Tests** - AT+MODE=?, AT+DR=? not in quick buttons
4. **Hardware Session Log** - No persistent session log with timestamps, device model, firmware
5. **Reconnection Logic** - No automatic reconnection on device removal/reinsertion
6. **Device Removal Detection** - No hot-plug detection
7. **Timeout Handling** - No configurable timeouts, no retry logic
8. **Tests for Mock Adapter** - Missing: connection failure, malformed response, timeout, device disconnection, reconnection, safety tier rejection

## Implementation Plan

### 1. Add HardwareConnectionState enum and tracking
- File: `crates/radwio-hardware/src/lib.rs`
- Add enum: `Disconnected`, `PortDiscovered`, `PortOpened`, `DeviceResponding`, `InfoRetrieved`, `RFReady`, `Error`
- Track state in `SerialWioE5Adapter` or app state

### 2. Implement safe read-only commands
- Add AT+MODE=?, AT+DR=?, AT+CH=? to quick buttons in HardwareView
- Ensure they're classified as ReadOnlyConfig

### 3. Add HardwareSessionLog struct
- File: `crates/radwio-hardware/src/lib.rs` or new file
- Record: device model, firmware, serial config, connection timestamps, commands, responses, errors, timeouts

### 4. Improve connection lifecycle
- Add explicit connect steps with state transitions
- Add reconnection logic
- Add device removal detection (poll /sys/class/tty)

### 5. Add comprehensive mock adapter tests
- File: `crates/radwio-hardware/src/lib.rs` tests module
- Test: connection failure, success, AT response, malformed response, timeout, disconnection, reconnection, RX parsing, safety rejection

### 6. Update UI to show connection state
- File: `crates/radwio-ui/src/views/hardware.rs`
- Show state progression: Discovered → Port Opened → Device Responding → Info Retrieved → RF Ready

### 7. Update documentation
- ROADMAP.md - mark Phase 10 status
- ARCHITECTURE.md - add hardware integration section
- Hardware test documentation

### 8. Create physical validation checklist
- Step-by-step manual test plan
- Read-only first test