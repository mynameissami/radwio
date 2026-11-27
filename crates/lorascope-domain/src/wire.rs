use serde::{Deserialize, Serialize};

pub const WIRE_MAGIC: u8 = 0x4C; // 'L'
pub const WIRE_VERSION: u8 = 0x01;
pub const WIRE_HEADER_LEN: usize = 11;
pub const WIRE_CRC_LEN: usize = 2;
pub const WIRE_MAX_PAYLOAD_LEN: usize = 242;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireFlags {
    pub ack_requested: bool,
    pub is_ack: bool,
    pub is_forwarded: bool,
}

impl WireFlags {
    pub fn to_byte(self) -> u8 {
        let mut b = 0u8;
        if self.ack_requested {
            b |= 0x01;
        }
        if self.is_ack {
            b |= 0x02;
        }
        if self.is_forwarded {
            b |= 0x04;
        }
        b
    }

    pub fn from_byte(byte: u8) -> Self {
        Self {
            ack_requested: (byte & 0x01) != 0,
            is_ack: (byte & 0x02) != 0,
            is_forwarded: (byte & 0x04) != 0,
        }
    }
}

/// Lightweight deterministic P2P LoRa wire frame with CRC-16/CCITT-FALSE integrity check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WireFrame {
    pub version: u8,
    pub flags: WireFlags,
    pub hop_count: u8,
    pub src_id: u16,
    pub dst_id: u16,
    pub seq: u16,
    pub payload: Vec<u8>,
}

impl WireFrame {
    pub fn new(src_id: u16, dst_id: u16, seq: u16, payload: Vec<u8>) -> Self {
        Self {
            version: WIRE_VERSION,
            flags: WireFlags::default(),
            hop_count: 0,
            src_id,
            dst_id,
            seq,
            payload,
        }
    }

    pub fn encode(&self) -> Result<Vec<u8>, String> {
        if self.payload.len() > WIRE_MAX_PAYLOAD_LEN {
            return Err(format!(
                "Payload length {} exceeds max LoRa wire limit ({} bytes)",
                self.payload.len(),
                WIRE_MAX_PAYLOAD_LEN
            ));
        }

        let mut out = Vec::with_capacity(WIRE_HEADER_LEN + self.payload.len() + WIRE_CRC_LEN);
        out.push(WIRE_MAGIC);
        out.push(self.version);
        out.push(self.flags.to_byte());
        out.push(self.hop_count);
        out.extend_from_slice(&self.src_id.to_be_bytes());
        out.extend_from_slice(&self.dst_id.to_be_bytes());
        out.extend_from_slice(&self.seq.to_be_bytes());
        out.push(self.payload.len() as u8);
        out.extend_from_slice(&self.payload);

        let crc = crc16_ccitt(&out);
        out.extend_from_slice(&crc.to_be_bytes());
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() < WIRE_HEADER_LEN + WIRE_CRC_LEN {
            return Err(format!(
                "Frame too short ({} bytes < min {})",
                bytes.len(),
                WIRE_HEADER_LEN + WIRE_CRC_LEN
            ));
        }
        if bytes[0] != WIRE_MAGIC {
            return Err(format!("Invalid magic byte 0x{:02X}", bytes[0]));
        }
        if bytes[1] != WIRE_VERSION {
            return Err(format!("Unsupported wire version {}", bytes[1]));
        }

        let payload_len = bytes[10] as usize;
        let expected_total = WIRE_HEADER_LEN + payload_len + WIRE_CRC_LEN;
        if bytes.len() != expected_total {
            return Err(format!(
                "Length mismatch: declared payload {}B requires {}B frame, got {}B",
                payload_len,
                expected_total,
                bytes.len()
            ));
        }

        let body = &bytes[..WIRE_HEADER_LEN + payload_len];
        let expected_crc = crc16_ccitt(body);
        let actual_crc = u16::from_be_bytes([bytes[expected_total - 2], bytes[expected_total - 1]]);
        if expected_crc != actual_crc {
            return Err(format!(
                "CRC-16 mismatch: expected 0x{:04X}, got 0x{:04X}",
                expected_crc, actual_crc
            ));
        }

        Ok(Self {
            version: bytes[1],
            flags: WireFlags::from_byte(bytes[2]),
            hop_count: bytes[3],
            src_id: u16::from_be_bytes([bytes[4], bytes[5]]),
            dst_id: u16::from_be_bytes([bytes[6], bytes[7]]),
            seq: u16::from_be_bytes([bytes[8], bytes[9]]),
            payload: bytes[WIRE_HEADER_LEN..WIRE_HEADER_LEN + payload_len].to_vec(),
        })
    }

    pub fn to_hex(&self) -> Result<String, String> {
        let bytes = self.encode()?;
        Ok(bytes
            .iter()
            .map(|b| format!("{:02X}", b))
            .collect::<String>())
    }

    pub fn from_hex(hex_str: &str) -> Result<Self, String> {
        let cleaned: String = hex_str
            .chars()
            .filter(|c| !c.is_whitespace() && *c != ':')
            .collect();
        if !cleaned.len().is_multiple_of(2) || cleaned.is_empty() {
            return Err("Hex frame string must contain an even non-zero number of nibbles".into());
        }
        let mut bytes = Vec::with_capacity(cleaned.len() / 2);
        for chunk in cleaned.as_bytes().as_chunks::<2>().0 {
            let s = std::str::from_utf8(chunk).map_err(|_| "Invalid UTF-8 in hex")?;
            let val = u8::from_str_radix(s, 16).map_err(|_| format!("Invalid hex byte '{}'", s))?;
            bytes.push(val);
        }
        Self::decode(&bytes)
    }
}

/// Computes CRC-16/CCITT-FALSE (polynomial 0x1021, initial value 0xFFFF).
pub fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &byte in data {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wire_frame_roundtrip_and_crc_verification() {
        let mut frame = WireFrame::new(2, 1, 42, b"TEMP=24.5C".to_vec());
        frame.flags.ack_requested = true;
        frame.hop_count = 1;

        let encoded = frame.encode().expect("Encode must succeed");
        let decoded = WireFrame::decode(&encoded).expect("Decode must succeed");
        assert_eq!(decoded, frame);

        let hex = frame.to_hex().expect("Hex encoding must succeed");
        let from_hex = WireFrame::from_hex(&hex).expect("Hex decoding must succeed");
        assert_eq!(from_hex, frame);

        // Corrupt a single payload bit -> CRC check must reject frame
        let mut corrupted = encoded;
        corrupted[12] ^= 0x01;
        assert!(WireFrame::decode(&corrupted).is_err());
    }
}
