use std::fmt;
use std::ops::{Add, AddAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct VirtualTime(pub u64);

impl VirtualTime {
    pub const ZERO: Self = Self(0);

    pub fn as_ms(&self) -> u64 {
        self.0
    }

    pub fn as_secs_f64(&self) -> f64 {
        self.0 as f64 / 1000.0
    }

    pub fn from_secs_f64(secs: f64) -> Self {
        Self((secs * 1000.0).round() as u64)
    }

    pub fn advance_ms(&mut self, ms: u64) {
        self.0 = self.0.saturating_add(ms);
    }
}

impl Add<u64> for VirtualTime {
    type Output = Self;

    fn add(self, rhs: u64) -> Self::Output {
        Self(self.0.saturating_add(rhs))
    }
}

impl AddAssign<u64> for VirtualTime {
    fn add_assign(&mut self, rhs: u64) {
        self.advance_ms(rhs);
    }
}

impl fmt::Display for VirtualTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let total_secs = self.0 as f64 / 1000.0;
        let mins = (total_secs / 60.0).floor() as u64;
        let secs = total_secs % 60.0;
        write!(f, "{:02}:{:06.3}", mins, secs)
    }
}
