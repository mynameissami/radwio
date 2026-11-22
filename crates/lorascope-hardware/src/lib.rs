//! Hardware abstraction layer for LoRaScope.
//! Phase 6 will implement physical Seeed Studio Wio-E5 serial AT communications.

use thiserror::Error;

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
    #[error("Hardware parsing error: {0}")]
    ParseError(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandSafety {
    ReadOnlyInfo,
    ReadOnlyConfig,
    ConfigChange,
    RfTransmission,
    Dangerous,
}

#[derive(Debug, Clone)]
pub struct HardwareCommand {
    pub raw: String,
    pub safety: CommandSafety,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct HardwareResponse {
    pub raw: String,
    pub parsed: Option<String>,
    pub timestamp_ms: u64,
}

pub trait DeviceAdapter: Send + Sync {
    fn connect(&mut self, port: &str, baud_rate: u32) -> Result<(), HardwareError>;
    fn disconnect(&mut self) -> Result<(), HardwareError>;
    fn is_connected(&self) -> bool;
    fn send_command(
        &mut self,
        command: &HardwareCommand,
    ) -> Result<HardwareResponse, HardwareError>;
}

/// Mock adapter for development and testing without physical hardware connected.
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
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        let response = match command.raw.trim() {
            "AT" => "+AT: OK\r\n",
            "AT+VER" => "+VER: 4.0.11\r\n",
            "AT+ID" => "+ID: DevAddr, 26:01:27:85\r\n+ID: DevEui, 2C:F7:F1:20:32:30:A5:68\r\n",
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

        let cmd = HardwareCommand {
            raw: "AT".to_string(),
            safety: CommandSafety::ReadOnlyInfo,
            description: "Ping".to_string(),
        };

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
}
