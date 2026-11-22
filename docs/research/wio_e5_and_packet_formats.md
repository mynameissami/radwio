# Research: Wio-E5 AT Firmware and Packet Format Considerations

## 1. Seeed Studio Wio-E5 Overview
The Seeed Studio Wio-E5 Development Kit features an integrated STM32WLE5JC SoC combining an ARM Cortex-M4 microcontroller and a Semtech SX126X LoRa transceiver.

### Default Factory Firmware Capabilities
- Factory firmware exposes a serial AT command interface at 9600 baud (8N1).
- Documented read queries:
  - `AT` -> `+AT: OK`
  - `AT+VER` -> returns firmware version (e.g. `+VER: 4.0.11`)
  - `AT+ID` -> returns DevAddr, DevEui, AppEui
- Safety policy in LoRaScope:
  - Category 1 (Read-only identification): Always safe.
  - Category 2 (Configuration query): Safe.
  - Category 3 (Configuration mutation): Requires user confirmation.
  - Category 4 (RF transmission): Requires verification of local frequency plan and antenna setup.
  - Category 5 (Firmware flashing): Explicitly prohibited on lab equipment.

---

## 2. LoRa vs. LoRaWAN Framing Analysis

| Characteristic | LoRa (Point-to-Point / Star) | LoRaWAN |
|---|---|---|
| Protocol Complexity | Minimal, lightweight | High (requires join servers, MAC commands) |
| Header Overhead | 4–8 bytes | 13+ bytes minimum |
| Hardware Requirement | 1 transmitter + 1 receiver | Requires multi-channel gateway & network server |
| Educational Utility | High for physical layer & link study | High for IoT standards study |

### Recommendation
For the initial phases of LoRaScope:
1. The simulator operates on an abstract internal packet format (`PacketHeader` + flexible payload) unconstrained by physical framing overhead.
2. When physical transmission is verified on Wio-E5 in Phase 6, a lightweight point-to-point frame format (Source ID, Destination ID, Sequence, Payload) will be used over `AT+TEST=TXLRPKT`.
