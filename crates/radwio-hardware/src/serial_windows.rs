//! Windows COM-port transport for Wio-E5 boards.
//!
//! Mirrors the behaviour of the POSIX implementation in `serial_unix.rs`:
//! a bounded response read with a short trailing settle window, plus a
//! non-blocking poll for unsolicited RX frames. The port is behind a mutex
//! so `SerialWioE5Adapter` keeps the `Send + Sync` contract of `DeviceAdapter`.

use crate::HardwareError;
use serialport::{DataBits, FlowControl, Parity, SerialPort, StopBits};
use std::io::{Read, Write};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const READ_CHUNK: usize = 256;
const RESPONSE_SETTLE: Duration = Duration::from_millis(120);
const CHUNK_READ_TIMEOUT: Duration = Duration::from_millis(20);

pub struct WindowsSerialPort {
    port: Mutex<Box<dyn SerialPort>>,
}

impl WindowsSerialPort {
    pub fn open(port_path: &str, baud_rate: u32) -> Result<Self, HardwareError> {
        let port = serialport::new(port_path, baud_rate)
            .timeout(CHUNK_READ_TIMEOUT)
            .data_bits(DataBits::Eight)
            .parity(Parity::None)
            .stop_bits(StopBits::One)
            .flow_control(FlowControl::None)
            .open()
            .map_err(|e| {
                HardwareError::SerialError(format!("Failed to open {}: {}", port_path, e))
            })?;
        Ok(Self {
            port: Mutex::new(port),
        })
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Box<dyn SerialPort>>, HardwareError> {
        self.port.lock().map_err(|_| {
            HardwareError::SerialError("Serial port lock poisoned after a panic".into())
        })
    }

    pub fn write_all(&self, data: &[u8]) -> Result<(), HardwareError> {
        self.lock()?
            .write_all(data)
            .map_err(|e| HardwareError::SerialError(format!("Serial write failed: {}", e)))
    }

    pub fn read_response(&self, timeout: Duration) -> Result<String, HardwareError> {
        let mut port = self.lock()?;
        let mut buf = Vec::with_capacity(512);
        let mut chunk = [0u8; READ_CHUNK];
        let start = Instant::now();
        let mut last_rx: Option<Instant> = None;

        loop {
            if start.elapsed() >= timeout {
                break;
            }
            if last_rx.is_some_and(|rx| rx.elapsed() >= RESPONSE_SETTLE) {
                break;
            }

            match port.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    last_rx = Some(Instant::now());
                }
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                    ) =>
                {
                    continue;
                }
                Err(e) => {
                    return Err(HardwareError::SerialError(format!(
                        "Serial read failed: {}",
                        e
                    )))
                }
            }
        }

        if buf.is_empty() {
            return Err(HardwareError::Timeout(
                "No response from device within timeout".into(),
            ));
        }
        Ok(String::from_utf8_lossy(&buf).into_owned())
    }

    /// Non-blocking poll for unsolicited AT / RX frames buffered by the COM port.
    pub fn try_read_nonblocking(&self) -> Result<Option<String>, HardwareError> {
        let mut port = self.lock()?;
        let available = port
            .bytes_to_read()
            .map_err(|e| HardwareError::SerialError(format!("Serial RX check failed: {}", e)))?;
        if available == 0 {
            return Ok(None);
        }

        // Let trailing lines of the same multi-line frame arrive together.
        std::thread::sleep(Duration::from_millis(15));
        let mut buf = Vec::with_capacity(512);
        let mut chunk = [0u8; READ_CHUNK];
        loop {
            match port.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                    ) =>
                {
                    break;
                }
                Err(e) => {
                    return Err(HardwareError::SerialError(format!(
                        "Serial read failed: {}",
                        e
                    )))
                }
            }
        }

        if buf.is_empty() {
            Ok(None)
        } else {
            Ok(Some(String::from_utf8_lossy(&buf).into_owned()))
        }
    }
}
