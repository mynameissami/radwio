use crate::HardwareError;
use std::ffi::CString;
use std::os::unix::io::RawFd;
use std::time::{Duration, Instant};

pub struct UnixSerialPort {
    fd: RawFd,
}

impl UnixSerialPort {
    pub fn open(port_path: &str, baud_rate: u32) -> Result<Self, HardwareError> {
        let c_path = CString::new(port_path)
            .map_err(|_| HardwareError::SerialError("Invalid port path".into()))?;

        // Open non-blocking first so carrier detect doesn't hang, then configure raw mode.
        // Safety: `c_path` is a valid NUL-terminated string.
        let fd = unsafe {
            libc::open(
                c_path.as_ptr(),
                libc::O_RDWR | libc::O_NOCTTY | libc::O_NONBLOCK,
            )
        };
        if fd < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::PermissionDenied {
                return Err(HardwareError::PermissionDenied(format!(
                    "Permission denied opening {} (add user to dialout/uucp group): {}",
                    port_path, err
                )));
            }
            return Err(HardwareError::SerialError(format!(
                "Failed to open {}: {}",
                port_path, err
            )));
        }

        let port = Self { fd };
        port.configure(baud_rate)?;
        Ok(port)
    }

    fn configure(&self, baud_rate: u32) -> Result<(), HardwareError> {
        let speed = match baud_rate {
            9600 => libc::B9600,
            19200 => libc::B19200,
            38400 => libc::B38400,
            57600 => libc::B57600,
            115200 => libc::B115200,
            other => {
                return Err(HardwareError::SerialError(format!(
                    "Unsupported baud rate: {}",
                    other
                )))
            }
        };

        // Safety: `termios` is zero-initialized and populated by `tcgetattr`.
        unsafe {
            let mut tty: libc::termios = std::mem::zeroed();
            if libc::tcgetattr(self.fd, &mut tty) != 0 {
                return Err(HardwareError::SerialError(format!(
                    "tcgetattr failed: {}",
                    std::io::Error::last_os_error()
                )));
            }

            libc::cfmakeraw(&mut tty);
            libc::cfsetispeed(&mut tty, speed);
            libc::cfsetospeed(&mut tty, speed);

            // 8N1, local connection, enable receiver
            tty.c_cflag &= !libc::PARENB;
            tty.c_cflag &= !libc::CSTOPB;
            tty.c_cflag &= !libc::CSIZE;
            tty.c_cflag |= libc::CS8;
            tty.c_cflag |= libc::CLOCAL | libc::CREAD;
            tty.c_cc[libc::VMIN] = 0;
            tty.c_cc[libc::VTIME] = 2; // 200ms inter-char read timeout

            libc::tcflush(self.fd, libc::TCIOFLUSH);
            if libc::tcsetattr(self.fd, libc::TCSANOW, &tty) != 0 {
                return Err(HardwareError::SerialError(format!(
                    "tcsetattr failed: {}",
                    std::io::Error::last_os_error()
                )));
            }
        }
        Ok(())
    }

    pub fn write_all(&self, data: &[u8]) -> Result<(), HardwareError> {
        let mut written = 0;
        let start = Instant::now();
        while written < data.len() {
            if start.elapsed() > Duration::from_secs(2) {
                return Err(HardwareError::Timeout("Serial write timed out".into()));
            }
            // Safety: `data` slice bounds are valid for remaining bytes.
            let n = unsafe {
                libc::write(
                    self.fd,
                    data[written..].as_ptr() as *const libc::c_void,
                    data.len() - written,
                )
            };
            if n < 0 {
                let err = std::io::Error::last_os_error();
                if err.raw_os_error() == Some(libc::EAGAIN)
                    || err.raw_os_error() == Some(libc::EWOULDBLOCK)
                {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                }
                return Err(HardwareError::SerialError(format!(
                    "Serial write failed: {}",
                    err
                )));
            }
            written += n as usize;
        }
        Ok(())
    }

    pub fn read_response(&self, timeout: Duration) -> Result<String, HardwareError> {
        let mut buf = Vec::with_capacity(512);
        let mut chunk = [0u8; 256];
        let start = Instant::now();
        let mut last_rx = None::<Instant>;

        loop {
            let elapsed = start.elapsed();
            if elapsed >= timeout {
                break;
            }
            if let Some(rx_t) = last_rx {
                // Once data started arriving, wait up to 120ms for trailing AT lines.
                if rx_t.elapsed() > Duration::from_millis(120) {
                    break;
                }
            }

            let wait_ms = (timeout - elapsed).as_millis().min(50) as libc::c_int;
            let mut pfd = libc::pollfd {
                fd: self.fd,
                events: libc::POLLIN,
                revents: 0,
            };

            // Safety: valid pointer to single `pollfd` struct.
            let ready = unsafe { libc::poll(&mut pfd, 1, wait_ms) };
            if ready < 0 {
                let err = std::io::Error::last_os_error();
                if err.raw_os_error() == Some(libc::EINTR) {
                    continue;
                }
                return Err(HardwareError::SerialError(format!(
                    "Serial poll failed: {}",
                    err
                )));
            }
            if ready == 0 {
                continue;
            }
            if (pfd.revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL)) != 0 {
                return Err(HardwareError::SerialError(
                    "Serial device disconnected during read".into(),
                ));
            }

            // Safety: reading into initialized stack array `chunk`.
            let n = unsafe {
                libc::read(
                    self.fd,
                    chunk.as_mut_ptr() as *mut libc::c_void,
                    chunk.len(),
                )
            };
            if n < 0 {
                let err = std::io::Error::last_os_error();
                if err.raw_os_error() == Some(libc::EAGAIN)
                    || err.raw_os_error() == Some(libc::EWOULDBLOCK)
                {
                    continue;
                }
                return Err(HardwareError::SerialError(format!(
                    "Serial read failed: {}",
                    err
                )));
            }
            if n > 0 {
                buf.extend_from_slice(&chunk[..n as usize]);
                last_rx = Some(Instant::now());
            }
        }

        if buf.is_empty() {
            return Err(HardwareError::Timeout(
                "No response from device within timeout".into(),
            ));
        }

        Ok(String::from_utf8_lossy(&buf).into_owned())
    }

    /// Non-blocking poll for unsolicited AT / RX frames currently buffered by the kernel UART.
    pub fn try_read_nonblocking(&self) -> Result<Option<String>, HardwareError> {
        let mut pfd = libc::pollfd {
            fd: self.fd,
            events: libc::POLLIN,
            revents: 0,
        };
        // Safety: valid pointer to single `pollfd` struct with 0ms non-blocking poll.
        let ready = unsafe { libc::poll(&mut pfd, 1, 0) };
        if ready < 0 {
            let err = std::io::Error::last_os_error();
            if err.raw_os_error() == Some(libc::EINTR) {
                return Ok(None);
            }
            return Err(HardwareError::SerialError(format!(
                "Serial poll failed: {}",
                err
            )));
        }
        if ready == 0 {
            return Ok(None);
        }
        if (pfd.revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL)) != 0 {
            return Err(HardwareError::SerialError(
                "Serial device disconnected during RX poll".into(),
            ));
        }

        // Give trailing AT characters on the same unsolicited multi-line frame a brief settle window
        std::thread::sleep(Duration::from_millis(15));
        let mut buf = Vec::with_capacity(512);
        let mut chunk = [0u8; 256];
        loop {
            // Safety: reading into initialized stack array `chunk`.
            let n = unsafe {
                libc::read(
                    self.fd,
                    chunk.as_mut_ptr() as *mut libc::c_void,
                    chunk.len(),
                )
            };
            if n < 0 {
                let err = std::io::Error::last_os_error();
                if err.raw_os_error() == Some(libc::EAGAIN)
                    || err.raw_os_error() == Some(libc::EWOULDBLOCK)
                {
                    break;
                }
                return Err(HardwareError::SerialError(format!(
                    "Serial read failed: {}",
                    err
                )));
            }
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n as usize]);
        }

        if buf.is_empty() {
            Ok(None)
        } else {
            Ok(Some(String::from_utf8_lossy(&buf).into_owned()))
        }
    }
}

impl Drop for UnixSerialPort {
    fn drop(&mut self) {
        // Safety: `fd` was opened successfully by `libc::open` and is owned uniquely.
        unsafe {
            libc::close(self.fd);
        }
    }
}
