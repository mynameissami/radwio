# ADR 0002: Lightweight P2P Wire Packet Format (`WireFrame v1`)

- **Status:** Accepted
- **Date:** 2026-11-28
- **Related Requirements:** FR-08, Wio-E5 `AT+TEST=TXLRPKT` / `RXLRPKT` P2P mode

## Context

In raw LoRa P2P test mode (`AT+TEST=TXLRPKT` / `AT+TEST=RXLRPKT`), Wio-E5 transceivers transmit and receive unstructured PHY byte payloads with no built-in addressing, hop tracking, sequence numbering, or application-level frame integrity beyond optional PHY CRC. To correlate frames across simulation, real Wio-E5 RX captures, and multi-hop relay tests, LoRaScope needs a compact, deterministic binary wire codec.

## Decision

Define `lorascope_domain::wire::WireFrame` (version `0x01`) with an 11-byte header, variable payload (up to 242 bytes), and trailing 2-byte **CRC-16/CCITT-FALSE** (`poly = 0x1021`, `init = 0xFFFF`, big-endian):

| Offset | Size | Field | Notes |
| --- | --- | --- | --- |
| `0` | 1 B | `magic` | Fixed `0x4C` (`'L'`) |
| `1` | 1 B | `version` | Protocol version `0x01` |
| `2` | 1 B | `flags` | Bit 0: `ack_requested`, Bit 1: `is_ack`, Bit 2: `is_forwarded` |
| `3` | 1 B | `hop_count` | Number of relay hops traversed (`0` on originator TX) |
| `4..6` | 2 B | `src_id` | Big-endian `u16` source node ID |
| `6..8` | 2 B | `dst_id` | Big-endian `u16` destination node ID |
| `8..10` | 2 B | `seq` | Big-endian `u16` packet sequence counter |
| `10` | 1 B | `payload_len` | Payload byte length (`0..=242`) |
| `11..11+N` | `N` B | `payload` | Application payload bytes |
| `11+N..13+N` | 2 B | `crc16` | Big-endian CRC-16/CCITT-FALSE over bytes `0..11+N` |

## Consequences

- `HexViewer` automatically identifies valid `WireFrame v1` payloads and displays decoded addressing/flags alongside raw hex & ASCII.
- Unsolicited Wio-E5 RX frames received via `SerialWioE5Adapter::poll_unsolicited()` are parsed into `HardwareRxFrame` and enriched with real decoded `WireFrame` metadata when present, while non-`WireFrame` third-party LoRa payloads fall back gracefully to raw hex/UTF-8 display.
- Overhead is 13 bytes per frame, leaving up to 242 bytes of payload inside standard 255-byte LoRa PHY frames.
