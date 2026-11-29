//! Hardware abstraction layer for radwio.
//! Implements serial discovery, safety classification, Wio-E5 response parsing,
//! and real POSIX serial UART transport alongside mock test adapters.

#[cfg(unix)]
mod serial_unix;

#[cfg(target_os = "windows")]
mod serial_windows;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
#[cfg(target_os = "linux")]
use std::path::Path;
use std::time::Duration;
use thiserror::Error;

#[cfg(unix)]
type PlatformSerialPort = serial_unix::UnixSerialPort;
#[cfg(target_os = "windows")]
type PlatformSerialPort = serial_windows::WindowsSerialPort;

#[derive(Error, Debug)]
pub enum HardwareError {
    #[error("Device not connected")]
    NotConnected,
    #[error("Serial port error: {0}")]
    SerialError(String),
    #[error("Command timed out: {0}")]
    Timeout(String),
    #[error("Unsupported or unsafe command: {0}")]
    UnsafeCommand(String),
    #[error("Confirmation required for guarded command: {0}")]
    ConfirmationRequired(String),
    #[error("Hardware parsing error: {0}")]
    ParseError(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandSafety {
    ReadOnlyInfo,
    ReadOnlyConfig,
    ConfigChange,
    RfTransmission,
    Dangerous,
}

impl CommandSafety {
    pub fn label(&self) -> &'static str {
        match self {
            Self::ReadOnlyInfo => "Allowed (Info)",
            Self::ReadOnlyConfig => "Allowed (Query)",
            Self::ConfigChange => "Guarded (Config)",
            Self::RfTransmission => "Guarded (RF TX)",
            Self::Dangerous => "Prohibited",
        }
    }

    pub fn requires_confirmation(&self) -> bool {
        matches!(self, Self::ConfigChange | Self::RfTransmission)
    }

    pub fn is_prohibited(&self) -> bool {
        matches!(self, Self::Dangerous)
    }
}

#[derive(Debug, Clone)]
pub struct HardwareCommand {
    pub raw: String,
    pub safety: CommandSafety,
    pub description: String,
    pub confirmed: bool,
}

impl HardwareCommand {
    pub fn new(raw: impl Into<String>, confirmed: bool) -> Self {
        let raw_str = raw.into();
        let (safety, desc) = classify_wio_e5_command(&raw_str);
        Self {
            raw: raw_str,
            safety,
            description: desc.to_string(),
            confirmed,
        }
    }
}

#[derive(Debug, Clone)]
pub struct HardwareResponse {
    pub raw: String,
    pub parsed: Option<String>,
    pub timestamp_ms: u64,
}

/// Connection state machine for hardware validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HardwareConnectionState {
    #[default]
    Disconnected,
    PortDiscovered,
    PortOpened,
    DeviceResponding,
    InfoRetrieved,
    RFReady,
    Error,
}

impl HardwareConnectionState {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Disconnected => "Disconnected",
            Self::PortDiscovered => "Port Discovered",
            Self::PortOpened => "Port Opened",
            Self::DeviceResponding => "Device Responding",
            Self::InfoRetrieved => "Info Retrieved",
            Self::RFReady => "RF Ready (Antenna + Band Verified)",
            Self::Error => "Error",
        }
    }

    pub fn is_healthy(&self) -> bool {
        matches!(
            self,
            Self::DeviceResponding | Self::InfoRetrieved | Self::RFReady
        )
    }
}

/// Real device metadata populated exclusively from parsed Wio-E5 responses.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WioE5DeviceInfo {
    pub port: Option<String>,
    pub baud_rate: u32,
    pub firmware: Option<String>,
    pub dev_addr: Option<String>,
    pub dev_eui: Option<String>,
    pub app_eui: Option<String>,
    pub mode: Option<String>,
    pub region: Option<String>,
    pub data_rate: Option<String>,
    pub tx_power: Option<String>,
    /// Connection state for diagnostics
    pub connection_state: HardwareConnectionState,
    /// Last successful command timestamp
    pub last_response_ms: Option<u64>,
    /// Error message if in error state
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerialPortInfo {
    pub path: String,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareLogEntry {
    pub timestamp: DateTime<Utc>,
    pub direction: String, // "TX" | "RX" | "SYS" | "ERR"
    pub text: String,
    pub safety: Option<CommandSafety>,
}

/// Persistent session log for hardware validation sessions.
/// Records connection metadata, commands, responses, and diagnostics.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HardwareSessionLog {
    pub session_id: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub device_info: Option<WioE5DeviceInfo>,
    pub port_path: Option<String>,
    pub baud_rate: Option<u32>,
    pub entries: Vec<HardwareLogEntry>,
    pub error_count: u32,
    pub timeout_count: u32,
    pub rx_frame_count: u32,
}

impl HardwareSessionLog {
    pub fn new(session_id: String) -> Self {
        Self {
            session_id,
            started_at: Utc::now(),
            ended_at: None,
            device_info: None,
            port_path: None,
            baud_rate: None,
            entries: Vec::new(),
            error_count: 0,
            timeout_count: 0,
            rx_frame_count: 0,
        }
    }

    pub fn add_entry(&mut self, entry: HardwareLogEntry) {
        match entry.direction.as_str() {
            "ERR" => self.error_count += 1,
            "SYS" if entry.text.contains("timeout") => self.timeout_count += 1,
            "RX" if entry.text.contains("RXLRPKT") => self.rx_frame_count += 1,
            _ => {}
        }
        self.entries.push(entry);
    }

    pub fn finalize(&mut self) {
        self.ended_at = Some(Utc::now());
    }

    pub fn duration_ms(&self) -> Option<i64> {
        self.ended_at
            .map(|end| (end - self.started_at).num_milliseconds())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HardwareRxFrame {
    pub payload_hex: String,
    pub payload_bytes: Vec<u8>,
    pub rssi_dbm: Option<f32>,
    pub snr_db: Option<f32>,
    pub raw: String,
}

pub fn decode_hex_bytes(hex_str: &str) -> Option<Vec<u8>> {
    let cleaned: String = hex_str
        .chars()
        .filter(|c| !c.is_whitespace() && *c != ':' && *c != '"')
        .collect();
    if cleaned.is_empty() || !cleaned.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(cleaned.len() / 2);
    for pair in cleaned.as_bytes().as_chunks::<2>().0 {
        let s = std::str::from_utf8(pair).ok()?;
        let val = u8::from_str_radix(s, 16).ok()?;
        out.push(val);
    }
    Some(out)
}

/// Extract received LoRa frames and accompanying RSSI/SNR telemetry from Wio-E5 output lines.
pub fn parse_unsolicited_rx_frames(raw: &str) -> Vec<HardwareRxFrame> {
    let mut frames = Vec::new();
    let mut pending_rssi: Option<f32> = None;
    let mut pending_snr: Option<f32> = None;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let upper = trimmed.to_ascii_uppercase();

        // Capture RSSI / SNR metadata printed right before +TEST: RXLRPKT or on +MSG lines
        if upper.contains("RSSI") || upper.contains("SNR") {
            for token in trimmed.split([',', ';']) {
                let t = token.trim();
                let tu = t.to_ascii_uppercase();
                if let Some(pos) = tu.find("RSSI") {
                    let after = &t[pos + 4..];
                    let num_str: String = after
                        .chars()
                        .skip_while(|c| !c.is_ascii_digit() && *c != '-')
                        .take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '.')
                        .collect();
                    if let Ok(v) = num_str.parse::<f32>() {
                        pending_rssi = Some(v);
                    }
                }
                if let Some(pos) = tu.find("SNR") {
                    let after = &t[pos + 3..];
                    let num_str: String = after
                        .chars()
                        .skip_while(|c| !c.is_ascii_digit() && *c != '-')
                        .take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '.')
                        .collect();
                    if let Ok(v) = num_str.parse::<f32>() {
                        pending_snr = Some(v);
                    }
                }
            }
        }

        // +TEST: RXLRPKT,"4C0100..."
        if let Some(idx) = upper.find("RXLRPKT") {
            let after = trimmed[idx + "RXLRPKT".len()..].trim();
            let hex_candidate = after.trim_start_matches([',', ':', ' ']).trim_matches('"');
            if let Some(bytes) = decode_hex_bytes(hex_candidate) {
                frames.push(HardwareRxFrame {
                    payload_hex: hex_candidate.to_ascii_uppercase(),
                    payload_bytes: bytes,
                    rssi_dbm: pending_rssi.take(),
                    snr_db: pending_snr.take(),
                    raw: trimmed.to_string(),
                });
            }
            continue;
        }

        // +MSG: PORT: 1; RX: "48656C6C6F" or +MSG: RX: "48656C6C6F"
        if (upper.starts_with("+MSG:") || upper.starts_with("+CMSG:")) && upper.contains("RX:") {
            if let Some(idx) = upper.find("RX:") {
                let after = trimmed[idx + 3..].trim();
                let hex_candidate = after
                    .split([';', ','])
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_matches('"');
                if let Some(bytes) = decode_hex_bytes(hex_candidate) {
                    frames.push(HardwareRxFrame {
                        payload_hex: hex_candidate.to_ascii_uppercase(),
                        payload_bytes: bytes,
                        rssi_dbm: pending_rssi.take(),
                        snr_db: pending_snr.take(),
                        raw: trimmed.to_string(),
                    });
                }
            }
        }
    }

    frames
}

pub trait DeviceAdapter: Send + Sync {
    fn connect(&mut self, port: &str, baud_rate: u32) -> Result<(), HardwareError>;
    fn disconnect(&mut self) -> Result<(), HardwareError>;
    fn is_connected(&self) -> bool;
    fn send_command(
        &mut self,
        command: &HardwareCommand,
    ) -> Result<HardwareResponse, HardwareError>;
    fn poll_unsolicited(&mut self) -> Result<Option<HardwareResponse>, HardwareError> {
        Ok(None)
    }
}

/// Classify a Wio-E5 AT command into its engineering safety tier per PRD FR-07.
pub fn classify_wio_e5_command(raw: &str) -> (CommandSafety, &'static str) {
    let upper = raw.trim().to_ascii_uppercase();
    if upper.is_empty() {
        return (CommandSafety::Dangerous, "Empty command");
    }

    // Category 5: Destructive / Firmware commands — permanently disabled
    for forbidden in [
        "AT+DFU",
        "AT+FDEFAULT",
        "AT+RESET",
        "AT+EEPROM",
        "AT+SLEEP=MCU",
    ] {
        if upper.starts_with(forbidden) {
            return (
                CommandSafety::Dangerous,
                "Prohibited firmware/reset/factory operation",
            );
        }
    }

    // Category 4: RF transmission commands — require explicit confirmation
    for rf in [
        "AT+MSG",
        "AT+CMSG",
        "AT+PMSG",
        "AT+SEND",
        "AT+JOIN",
        "AT+TEST=TX",
    ] {
        if upper.starts_with(rf) {
            return (
                CommandSafety::RfTransmission,
                "RF transmission requires local frequency and antenna verification",
            );
        }
    }

    // Category 1: Read-only identification commands
    if upper == "AT" || upper == "AT+VER" || upper == "AT+ID" || upper == "AT+ID=?" {
        return (
            CommandSafety::ReadOnlyInfo,
            "Read-only device identification query",
        );
    }

    // Category 2: Read-only configuration queries
    if !upper.contains('=') || upper.ends_with("=?") || upper == "AT+TEST=STOP" {
        if upper.starts_with("AT+") {
            return (
                CommandSafety::ReadOnlyConfig,
                "Read-only configuration query",
            );
        }
        return (CommandSafety::Dangerous, "Unrecognized AT syntax");
    }

    // Category 3: Configuration mutation
    if upper.starts_with("AT+") {
        return (
            CommandSafety::ConfigChange,
            "Configuration mutation requires explicit confirmation",
        );
    }

    (CommandSafety::Dangerous, "Non-AT command blocked")
}

/// Update `WioE5DeviceInfo` from raw AT response lines returned by a physical board.
pub fn parse_wio_e5_response(raw: &str, info: &mut WioE5DeviceInfo) -> Option<String> {
    let mut summary_parts = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("+VER:") {
            let ver = rest.trim().to_string();
            info.firmware = Some(ver.clone());
            summary_parts.push(format!("Firmware {}", ver));
        } else if let Some(rest) = trimmed.strip_prefix("+ID:") {
            let parts: Vec<&str> = rest.splitn(2, ',').collect();
            if parts.len() == 2 {
                let kind = parts[0].trim();
                let val = parts[1].trim().to_string();
                match kind {
                    "DevAddr" => {
                        info.dev_addr = Some(val.clone());
                        summary_parts.push(format!("DevAddr {}", val));
                    }
                    "DevEui" => {
                        info.dev_eui = Some(val.clone());
                        summary_parts.push(format!("DevEui {}", val));
                    }
                    "AppEui" => {
                        info.app_eui = Some(val.clone());
                        summary_parts.push(format!("AppEui {}", val));
                    }
                    _ => summary_parts.push(trimmed.to_string()),
                }
            }
        } else if let Some(rest) = trimmed.strip_prefix("+MODE:") {
            let mode = rest.trim().to_string();
            info.mode = Some(mode.clone());
            summary_parts.push(format!("Mode {}", mode));
        } else if let Some(rest) = trimmed.strip_prefix("+DR:") {
            let dr = rest.trim().to_string();
            // Wio-E5 prints "+DR: DR0" and/or "+DR: EU868" across two lines
            if dr.starts_with("DR") {
                info.data_rate = Some(dr.clone());
            } else {
                info.region = Some(dr.clone());
            }
            summary_parts.push(format!("DR {}", dr));
        } else if let Some(rest) = trimmed.strip_prefix("+POWER:") {
            let pwr = rest.trim().to_string();
            info.tx_power = Some(pwr.clone());
            summary_parts.push(format!("Power {}", pwr));
        } else {
            summary_parts.push(trimmed.to_string());
        }
    }
    if summary_parts.is_empty() {
        None
    } else {
        Some(summary_parts.join(" | "))
    }
}

/// Enumerate physical serial ports on the host OS without fabricating placeholders.
pub fn discover_serial_ports() -> Vec<SerialPortInfo> {
    let mut ports = Vec::new();

    #[cfg(target_os = "linux")]
    {
        if let Ok(entries) = std::fs::read_dir("/sys/class/tty") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let dev_link = entry.path().join("device");
                // Only expose tty devices backed by a real kernel hardware device (USB/ACM/PCI/etc.)
                if !dev_link.exists() {
                    continue;
                }
                if !(name.starts_with("ttyUSB")
                    || name.starts_with("ttyACM")
                    || name.starts_with("ttyAMA"))
                {
                    continue;
                }
                let path = format!("/dev/{}", name);
                if Path::new(&path).exists() {
                    let subsystem = std::fs::read_link(dev_link.join("subsystem"))
                        .ok()
                        .and_then(|p| p.file_name().map(|s| s.to_string_lossy().into_owned()))
                        .unwrap_or_else(|| "serial".to_string());
                    ports.push(SerialPortInfo {
                        path,
                        name: name.clone(),
                        description: format!("{} ({})", name, subsystem),
                    });
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        match serialport::available_ports() {
            Ok(discovered) => {
                for port in discovered {
                    let description = match &port.port_type {
                        serialport::SerialPortType::UsbPort(info) => format!(
                            "{} {}",
                            info.manufacturer.as_deref().unwrap_or("USB"),
                            info.product.as_deref().unwrap_or("Serial Port")
                        ),
                        serialport::SerialPortType::BluetoothPort => "Bluetooth Serial".into(),
                        serialport::SerialPortType::PciPort => "PCI Serial Port".into(),
                        serialport::SerialPortType::Unknown => "Serial Port".into(),
                    };
                    ports.push(SerialPortInfo {
                        path: port.port_name.clone(),
                        name: port.port_name,
                        description,
                    });
                }
            }
            Err(e) => {
                tracing::warn!("Serial port discovery failed: {}", e);
            }
        }
    }

    ports.sort_by(|a, b| a.path.cmp(&b.path));
    ports
}

/// Real serial hardware adapter for the Wio-E5 Development Kit.
/// Uses POSIX termios on Unix and the `serialport` backend on Windows.
#[derive(Default)]
pub struct SerialWioE5Adapter {
    #[cfg(any(unix, target_os = "windows"))]
    port: Option<PlatformSerialPort>,
    port_path: Option<String>,
}

impl DeviceAdapter for SerialWioE5Adapter {
    fn connect(&mut self, port: &str, baud_rate: u32) -> Result<(), HardwareError> {
        let trimmed = port.trim();
        if trimmed.is_empty() {
            return Err(HardwareError::SerialError(
                "Serial port path cannot be empty".into(),
            ));
        }

        #[cfg(any(unix, target_os = "windows"))]
        {
            let opened = PlatformSerialPort::open(trimmed, baud_rate)?;
            self.port = Some(opened);
            self.port_path = Some(trimmed.to_string());
            Ok(())
        }

        #[cfg(not(any(unix, target_os = "windows")))]
        {
            let _ = baud_rate;
            Err(HardwareError::SerialError(
                "Serial UART adapter supports Linux/Unix and Windows hosts".into(),
            ))
        }
    }

    fn disconnect(&mut self) -> Result<(), HardwareError> {
        #[cfg(any(unix, target_os = "windows"))]
        {
            self.port = None;
        }
        self.port_path = None;
        Ok(())
    }

    fn is_connected(&self) -> bool {
        #[cfg(any(unix, target_os = "windows"))]
        {
            self.port.is_some()
        }
        #[cfg(not(any(unix, target_os = "windows")))]
        {
            false
        }
    }

    fn send_command(
        &mut self,
        command: &HardwareCommand,
    ) -> Result<HardwareResponse, HardwareError> {
        if command.safety.is_prohibited() {
            return Err(HardwareError::UnsafeCommand(format!(
                "'{}' blocked by safety policy: {}",
                command.raw.trim(),
                command.description
            )));
        }
        if command.safety.requires_confirmation() && !command.confirmed {
            return Err(HardwareError::ConfirmationRequired(
                command.raw.trim().to_string(),
            ));
        }

        #[cfg(any(unix, target_os = "windows"))]
        {
            let port = self.port.as_mut().ok_or(HardwareError::NotConnected)?;
            let wire = format!("{}\r\n", command.raw.trim());
            port.write_all(wire.as_bytes())?;
            let raw_resp = port.read_response(Duration::from_millis(1000))?;
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
            Ok(HardwareResponse {
                parsed: Some(raw_resp.trim().to_string()),
                raw: raw_resp,
                timestamp_ms: now,
            })
        }

        #[cfg(not(any(unix, target_os = "windows")))]
        {
            Err(HardwareError::NotConnected)
        }
    }

    fn poll_unsolicited(&mut self) -> Result<Option<HardwareResponse>, HardwareError> {
        #[cfg(any(unix, target_os = "windows"))]
        {
            let Some(port) = self.port.as_mut() else {
                return Ok(None);
            };
            let Some(raw) = port.try_read_nonblocking()? else {
                return Ok(None);
            };
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
            Ok(Some(HardwareResponse {
                parsed: Some(raw.trim().to_string()),
                raw,
                timestamp_ms: now,
            }))
        }

        #[cfg(not(any(unix, target_os = "windows")))]
        {
            Ok(None)
        }
    }
}

/// Mock adapter strictly for automated unit/integration tests without physical hardware attached.
#[derive(Default)]
pub struct MockWioE5Adapter {
    connected: bool,
}

impl DeviceAdapter for MockWioE5Adapter {
    fn connect(&mut self, _port: &str, _baud_rate: u32) -> Result<(), HardwareError> {
        self.connected = true;
        Ok(())
    }

    fn disconnect(&mut self) -> Result<(), HardwareError> {
        self.connected = false;
        Ok(())
    }

    fn is_connected(&self) -> bool {
        self.connected
    }

    fn send_command(
        &mut self,
        command: &HardwareCommand,
    ) -> Result<HardwareResponse, HardwareError> {
        if !self.connected {
            return Err(HardwareError::NotConnected);
        }
        if command.safety.is_prohibited() {
            return Err(HardwareError::UnsafeCommand(command.raw.clone()));
        }
        if command.safety.requires_confirmation() && !command.confirmed {
            return Err(HardwareError::ConfirmationRequired(command.raw.clone()));
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        let response = match command.raw.trim() {
            "AT" => "+AT: OK\r\n",
            "AT+VER" => "+VER: 4.0.11\r\n",
            "AT+ID" => "+ID: DevAddr, 26:01:27:85\r\n+ID: DevEui, 2C:F7:F1:20:32:30:A5:68\r\n",
            "AT+TEST=RXLRPKT" => "+OK\r\n",
            _ => "+OK\r\n",
        };

        Ok(HardwareResponse {
            raw: response.to_string(),
            parsed: Some(response.trim().to_string()),
            timestamp_ms: now,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_adapter_lifecycle() {
        let mut adapter = MockWioE5Adapter::default();
        assert!(!adapter.is_connected());

        let cmd = HardwareCommand::new("AT", false);
        assert!(adapter.send_command(&cmd).is_err());

        adapter
            .connect("/dev/ttyACM0", 9600)
            .expect("Connect must succeed");
        assert!(adapter.is_connected());

        let resp = adapter.send_command(&cmd).expect("Command must succeed");
        assert!(resp.raw.contains("OK"));

        adapter.disconnect().expect("Disconnect must succeed");
        assert!(!adapter.is_connected());
    }

    #[test]
    fn test_safety_classification_and_parsing() {
        assert_eq!(classify_wio_e5_command("AT").0, CommandSafety::ReadOnlyInfo);
        assert_eq!(
            classify_wio_e5_command("AT+VER").0,
            CommandSafety::ReadOnlyInfo
        );
        assert_eq!(
            classify_wio_e5_command("AT+MODE").0,
            CommandSafety::ReadOnlyConfig
        );
        assert_eq!(
            classify_wio_e5_command("AT+DR=DR3").0,
            CommandSafety::ConfigChange
        );
        assert_eq!(
            classify_wio_e5_command("AT+TEST=TXLRPKT,\"AA\"").0,
            CommandSafety::RfTransmission
        );
        assert_eq!(
            classify_wio_e5_command("AT+DFU").0,
            CommandSafety::Dangerous
        );

        let mut info = WioE5DeviceInfo::default();
        parse_wio_e5_response(
            "+VER: 4.0.11\n+ID: DevAddr, 26:01:27:85\n+MODE: TEST\n+DR: DR5\n+DR: EU868\n",
            &mut info,
        );
        assert_eq!(info.firmware.as_deref(), Some("4.0.11"));
        assert_eq!(info.dev_addr.as_deref(), Some("26:01:27:85"));
        assert_eq!(info.mode.as_deref(), Some("TEST"));
        assert_eq!(info.data_rate.as_deref(), Some("DR5"));
        assert_eq!(info.region.as_deref(), Some("EU868"));
    }

    #[test]
    fn test_real_serial_missing_port_returns_honest_error() {
        let mut serial = SerialWioE5Adapter::default();
        #[cfg(target_os = "windows")]
        let missing_port = "COM9999";
        #[cfg(not(target_os = "windows"))]
        let missing_port = "/dev/radwio_nonexistent_port_999";
        let res = serial.connect(missing_port, 9600);
        assert!(res.is_err());
        assert!(!serial.is_connected());
    }

    #[test]
    fn test_parse_unsolicited_rx_frames_wio_e5() {
        let sample = "+TEST: LEN:17, RSSI:-68, SNR:11\r\n+TEST: RXLRPKT,\"4C01010000020001000A0450494E47AABB\"\r\n+MSG: PORT: 2; RX: \"DEADBEEF\"\r\n";
        let frames = parse_unsolicited_rx_frames(sample);
        assert_eq!(frames.len(), 2);

        assert_eq!(frames[0].rssi_dbm, Some(-68.0));
        assert_eq!(frames[0].snr_db, Some(11.0));
        assert_eq!(frames[0].payload_hex, "4C01010000020001000A0450494E47AABB");
        assert_eq!(frames[0].payload_bytes.len(), 17);

        assert_eq!(frames[1].payload_bytes, vec![0xDE, 0xAD, 0xBE, 0xEF]);
        assert_eq!(frames[1].rssi_dbm, None);
    }

    #[cfg(test)]
    mod mock_adapter_tests {
        use super::*;

        #[test]
        fn test_mock_adapter_connection_failure() {
            let mut adapter = MockWioE5Adapter::default();
            // Not connected yet - commands should fail
            let cmd = HardwareCommand::new("AT", false);
            assert!(adapter.send_command(&cmd).is_err());
            assert!(!adapter.is_connected());

            // Connect succeeds
            adapter
                .connect("/dev/ttyACM0", 9600)
                .expect("Connect must succeed");
            assert!(adapter.is_connected());
            let resp = adapter.send_command(&cmd).expect("Command must succeed");
            assert!(resp.raw.contains("OK"));
        }

        #[test]
        fn test_mock_adapter_malformed_response() {
            let mut adapter = MockWioE5Adapter::default();
            adapter
                .connect("/dev/ttyACM0", 9600)
                .expect("Connect must succeed");

            // Test malformed responses - some are classified as Dangerous/Unsafe, others as ReadOnlyConfig
            let malformed = [
                "",                                       // empty -> Dangerous (rejected)
                "AT+ERROR",                               // unknown command -> ReadOnlyConfig
                "+VER: ",                                 // incomplete -> ReadOnlyConfig
                "GARBAGE\r\n",                            // no prefix -> Dangerous (rejected)
                "+VER: 4.0.11\r\n+INVALID: BAD DATA\r\n", // mixed valid/invalid
            ];

            for cmd in malformed {
                let result = adapter.send_command(&HardwareCommand::new(cmd, false));
                if cmd.is_empty() || cmd == "GARBAGE\r\n" || cmd == "+VER: " {
                    // Empty, non-AT, and response-only commands are Dangerous and rejected
                    assert!(result.is_err());
                    assert!(matches!(result, Err(HardwareError::UnsafeCommand(_))));
                } else if cmd == "+VER: 4.0.11\r\n+INVALID: BAD DATA\r\n" {
                    // This is not a command - it's a response payload. Mock adapter
                    // rejects non-AT commands as Dangerous. This is expected behavior.
                    assert!(result.is_err());
                    assert!(matches!(result, Err(HardwareError::UnsafeCommand(_))));
                } else {
                    // Other malformed responses still return responses (echoed by mock)
                    let resp = result.expect("Should return response even for malformed");
                    // Mock adapter echoes back with +OK for unrecognized commands
                    assert!(resp.raw.contains("OK"));
                    // Mock adapter just echoes, real parsing happens in parse_wio_e5_response
                }
            }
        }

        #[test]
        fn test_mock_adapter_timeout_simulation() {
            // Mock adapter doesn't simulate timeouts natively - it's instantaneous
            // But we can verify the timeout handling logic in the worker
            let mut adapter = MockWioE5Adapter::default();
            adapter
                .connect("/dev/ttyACM0", 9600)
                .expect("Connect must succeed");

            // Read-only commands work fast
            let cmd = HardwareCommand::new("AT+VER", false);
            let resp = adapter.send_command(&cmd).expect("Command must succeed");
            assert!(resp.raw.contains("4.0.11"));
        }

        #[test]
        fn test_mock_adapter_device_disconnection() {
            let mut adapter = MockWioE5Adapter::default();
            adapter
                .connect("/dev/ttyACM0", 9600)
                .expect("Connect must succeed");
            assert!(adapter.is_connected());

            let cmd = HardwareCommand::new("AT", false);
            let resp = adapter.send_command(&cmd).expect("Command must succeed");
            assert!(resp.raw.contains("OK"));

            // Disconnect
            adapter.disconnect().expect("Disconnect must succeed");
            assert!(!adapter.is_connected());

            // Commands should fail now
            let err = adapter
                .send_command(&cmd)
                .expect_err("Should fail when disconnected");
            assert!(matches!(err, HardwareError::NotConnected));
        }

        #[test]
        fn test_mock_adapter_reconnection() {
            let mut adapter = MockWioE5Adapter::default();

            // Connect -> disconnect -> reconnect cycle
            adapter
                .connect("/dev/ttyACM0", 9600)
                .expect("Connect must succeed");
            assert!(adapter.is_connected());

            adapter.disconnect().expect("Disconnect must succeed");
            assert!(!adapter.is_connected());

            // Reconnect
            adapter
                .connect("/dev/ttyACM1", 115200)
                .expect("Reconnect must succeed");
            assert!(adapter.is_connected());

            let cmd = HardwareCommand::new("AT+ID", false);
            let resp = adapter.send_command(&cmd).expect("Command must succeed");
            assert!(resp.raw.contains("DevAddr"));
            assert!(resp.raw.contains("DevEui"));
        }

        #[test]
        fn test_mock_adapter_rx_parsing_integration() {
            // Mock adapter + response parser integration
            let mut adapter = MockWioE5Adapter::default();
            adapter
                .connect("/dev/ttyACM0", 9600)
                .expect("Connect must succeed");

            // Simulate RX frame response - RXLRPKT is RfTransmission (category 4) - needs confirmation
            let rx_response = "+TEST: LEN:17, RSSI:-68, SNR:11\r\n+TEST: RXLRPKT,\"4C01010000020001000A0450494E47AABB\"\r\n";
            let cmd = HardwareCommand::new("AT+TEST=RXLRPKT", false);
            let err = adapter
                .send_command(&cmd)
                .expect_err("RXLRPKT is RfTransmission - requires confirmation");
            assert!(matches!(err, HardwareError::ConfirmationRequired(_)));

            // With confirmation - should work
            let cmd = HardwareCommand::new("AT+TEST=RXLRPKT", true);
            let resp = adapter.send_command(&cmd).expect("Command must succeed");
            assert!(resp.raw.contains("OK"));

            // Parse the response as if it came from hardware
            let mut info = WioE5DeviceInfo::default();
            parse_wio_e5_response(rx_response, &mut info);
            // Parser extracts RSSI/SNR from unsolicited lines
            let frames = parse_unsolicited_rx_frames(rx_response);
            assert_eq!(frames.len(), 1);
            assert_eq!(frames[0].rssi_dbm, Some(-68.0));
            assert_eq!(frames[0].snr_db, Some(11.0));
        }

        #[test]
        fn test_mock_adapter_safety_tier_rejection() {
            let mut adapter = MockWioE5Adapter::default();
            adapter
                .connect("/dev/ttyACM0", 9600)
                .expect("Connect must succeed");

            // ReadOnlyInfo - should work without confirmation
            let cmd = HardwareCommand::new("AT+VER", false);
            let resp = adapter.send_command(&cmd).expect("ReadOnlyInfo must work");
            assert!(resp.raw.contains("4.0.11"));

            // ReadOnlyConfig - should work without confirmation (read queries)
            let cmd = HardwareCommand::new("AT+MODE=?", false);
            let resp = adapter
                .send_command(&cmd)
                .expect("ReadOnlyConfig query must work");
            assert!(resp.raw.contains("OK"));

            // With confirmation - should work
            let cmd = HardwareCommand::new("AT+DR=DR5", true);
            let resp = adapter
                .send_command(&cmd)
                .expect("ConfigChange with confirmation must work");
            assert!(resp.raw.contains("OK"));

            // RfTransmission - should require confirmation (not rejected)
            let cmd = HardwareCommand::new("AT+TEST=TXLRPKT,\"AA\"", false);
            let err = adapter
                .send_command(&cmd)
                .expect_err("RfTransmission must require confirmation");
            assert!(matches!(err, HardwareError::ConfirmationRequired(_)));

            // With confirmation - RF commands would be sent to hardware (but mock just returns OK)
            let cmd = HardwareCommand::new("AT+TEST=TXLRPKT,\"AA\"", true);
            let resp = adapter
                .send_command(&cmd)
                .expect("RF command with confirmation must work");
            assert!(resp.raw.contains("OK"));

            // Dangerous - should be rejected (prohibited)
            let cmd = HardwareCommand::new("AT+DFU", false);
            let err = adapter
                .send_command(&cmd)
                .expect_err("Dangerous must be rejected");
            assert!(matches!(err, HardwareError::UnsafeCommand(_)));
        }
    }
}
