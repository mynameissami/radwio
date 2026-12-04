//! Nordic PPK2 and measurement import module for radwio.
//! Implements Phase 7 CSV import scaffolding.

use radwio_domain::prelude::*;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ImportError {
    #[error("IO error: {0}")]
    IoError(String),
    #[error("Invalid CSV structure: {0}")]
    InvalidFormat(String),
    #[error("Missing expected columns")]
    MissingColumns,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerSample {
    pub timestamp_sec: f64,
    pub current_ma: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PPK2Dataset {
    pub name: String,
    pub device_name: String,
    pub supply_voltage_v: f64,
    pub notes: String,
    pub source: DataSource,
    pub sample_count: usize,
    pub average_current_ma: f64,
    pub max_current_ma: f64,
    pub min_current_ma: f64,
    pub duration_sec: f64,
    pub total_charge_mah: f64,
    pub samples: Vec<PowerSample>,
}

impl PPK2Dataset {
    pub fn parse_csv_str(name: &str, csv_content: &str) -> Result<Self, ImportError> {
        Self::parse_csv_with_metadata(name, "Unspecified Device", 3.3, "", csv_content)
    }

    pub fn parse_csv_with_metadata(
        name: &str,
        device_name: &str,
        supply_voltage_v: f64,
        notes: &str,
        csv_content: &str,
    ) -> Result<Self, ImportError> {
        if !supply_voltage_v.is_finite() || supply_voltage_v <= 0.0 {
            return Err(ImportError::InvalidFormat(
                "Supply voltage must be a finite positive number".into(),
            ));
        }

        let mut samples: Vec<PowerSample> = Vec::new();
        let mut sum = 0.0;
        let mut max_curr = f64::MIN;
        let mut min_curr = f64::MAX;
        let mut time_scale_to_sec = 1.0_f64;
        let mut curr_scale_to_ma = 1.0_f64;

        for (line_idx, raw_line) in csv_content.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let lower = line.to_lowercase();
            if lower.contains("time") && lower.contains("curr") {
                if lower.contains("(ms)") {
                    time_scale_to_sec = 0.001;
                }
                if lower.contains("(ua)") || lower.contains("(µa)") {
                    curr_scale_to_ma = 0.001;
                }
                continue;
            }
            let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
            if parts.len() < 2 {
                continue;
            }
            let time_val: f64 = parts[0].parse().map_err(|e| {
                ImportError::InvalidFormat(format!("Line {}: time error {:?}", line_idx + 1, e))
            })?;
            let curr_val: f64 = parts[1].parse().map_err(|e| {
                ImportError::InvalidFormat(format!("Line {}: current error {:?}", line_idx + 1, e))
            })?;
            if !time_val.is_finite() || !curr_val.is_finite() {
                return Err(ImportError::InvalidFormat(format!(
                    "Line {}: non-finite numeric value",
                    line_idx + 1
                )));
            }

            let time_sec = time_val * time_scale_to_sec;
            let curr_ma = curr_val * curr_scale_to_ma;

            sum += curr_ma;
            if curr_ma > max_curr {
                max_curr = curr_ma;
            }
            if curr_ma < min_curr {
                min_curr = curr_ma;
            }
            samples.push(PowerSample {
                timestamp_sec: time_sec,
                current_ma: curr_ma,
            });
        }

        let count = samples.len();
        if count == 0 {
            return Err(ImportError::InvalidFormat(
                "No valid sample rows found in CSV".into(),
            ));
        }

        let mut total_charge_mas = 0.0_f64;
        for w in samples.windows(2) {
            let dt = (w[1].timestamp_sec - w[0].timestamp_sec).max(0.0);
            let avg_i = 0.5 * (w[0].current_ma + w[1].current_ma);
            total_charge_mas += avg_i * dt;
        }
        let duration_sec = samples
            .last()
            .zip(samples.first())
            .map(|(l, f)| (l.timestamp_sec - f.timestamp_sec).max(0.0))
            .unwrap_or(0.0);
        let total_charge_mah = total_charge_mas / 3600.0;

        Ok(Self {
            name: name.to_string(),
            device_name: device_name.to_string(),
            supply_voltage_v,
            notes: notes.to_string(),
            source: DataSource::ImportedMeasurement,
            sample_count: count,
            average_current_ma: sum / count as f64,
            max_current_ma: max_curr,
            min_current_ma: min_curr,
            duration_sec,
            total_charge_mah,
            samples,
        })
    }

    pub fn energy_mwh(&self) -> f64 {
        self.total_charge_mah * self.supply_voltage_v
    }

    /// Computes `(duration_sec, avg_ma, peak_ma, charge_mah)` over a normalized `[0.0..1.0]` window.
    pub fn window_stats(&self, start_frac: f32, end_frac: f32) -> (f64, f64, f64, f64) {
        if self.samples.is_empty() {
            return (0.0, 0.0, 0.0, 0.0);
        }
        let lo = start_frac.min(end_frac).clamp(0.0, 1.0) as f64;
        let hi = start_frac.max(end_frac).clamp(0.0, 1.0) as f64;
        let n = self.samples.len();
        let idx_start = ((lo * (n.saturating_sub(1)) as f64).floor() as usize).min(n - 1);
        let idx_end = ((hi * (n.saturating_sub(1)) as f64).ceil() as usize).min(n - 1);
        let slice = &self.samples[idx_start..=idx_end];
        if slice.is_empty() {
            return (0.0, 0.0, 0.0, 0.0);
        }

        let mut sum = 0.0_f64;
        let mut peak = f64::MIN;
        for s in slice {
            sum += s.current_ma;
            if s.current_ma > peak {
                peak = s.current_ma;
            }
        }
        let mut charge_mas = 0.0_f64;
        for w in slice.windows(2) {
            let dt = (w[1].timestamp_sec - w[0].timestamp_sec).max(0.0);
            charge_mas += 0.5 * (w[0].current_ma + w[1].current_ma) * dt;
        }
        let dur = slice
            .last()
            .zip(slice.first())
            .map(|(l, f)| (l.timestamp_sec - f.timestamp_sec).max(0.0))
            .unwrap_or(0.0);
        (dur, sum / slice.len() as f64, peak, charge_mas / 3600.0)
    }

    /// Downsample current values into `[0.0, 1.0]` normalized waveform points.
    pub fn normalized_waveform(&self, max_points: usize) -> Vec<f32> {
        if self.samples.is_empty() || max_points == 0 {
            return Vec::new();
        }
        let range = (self.max_current_ma - self.min_current_ma).max(1e-6);
        let step = (self.samples.len() as f64 / max_points as f64).max(1.0);
        let mut out = Vec::with_capacity(max_points.min(self.samples.len()));
        let mut idx = 0.0;
        while (idx as usize) < self.samples.len() {
            let s = &self.samples[idx as usize];
            out.push(((s.current_ma - self.min_current_ma) / range) as f32);
            idx += step;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_csv_import() {
        let csv = "Time(s),Current(mA)\n0.001,15.2\n0.002,15.4\n0.003,24.8\n";
        let dataset = PPK2Dataset::parse_csv_str("TestRun", csv).expect("CSV should parse");
        assert_eq!(dataset.sample_count, 3);
        assert!(dataset.average_current_ma > 15.0);
        assert_eq!(dataset.max_current_ma, 24.8);
        assert_eq!(dataset.source, DataSource::ImportedMeasurement);
    }

    #[test]
    fn test_invalid_csv_handling() {
        let empty_csv = "";
        let result = PPK2Dataset::parse_csv_str("Empty", empty_csv);
        assert!(result.is_err());
    }

    #[test]
    fn test_ppk2_charge_energy_and_ms_ua_scaling() {
        let csv = "# Nordic PPK2\nTimestamp(ms),Current(uA)\n0,10000\n1000,10000\n";
        let ds = PPK2Dataset::parse_csv_with_metadata("run1", "Wio-E5", 3.3, "idle", csv)
            .expect("Should scale ms and uA properly");
        assert!((ds.average_current_ma - 10.0).abs() < 1e-6);
        assert!((ds.duration_sec - 1.0).abs() < 1e-6);
        assert!(ds.total_charge_mah > 0.0);
        assert!(ds.energy_mwh() > 0.0);
        assert_eq!(ds.normalized_waveform(8).len(), 2);

        let (wdur, wavg, wpeak, wcharge) = ds.window_stats(0.0, 1.0);
        assert!((wdur - 1.0).abs() < 1e-6);
        assert!((wavg - 10.0).abs() < 1e-6);
        assert!((wpeak - 10.0).abs() < 1e-6);
        assert!(wcharge > 0.0);
    }

    #[test]
    fn test_rejects_nan_and_invalid_voltage() {
        let nan_csv = "Time(s),Current(mA)\n0.001,NaN\n";
        assert!(PPK2Dataset::parse_csv_str("BadFloat", nan_csv).is_err());

        let valid_csv = "Time(s),Current(mA)\n0.001,10.0\n0.002,12.0\n";
        assert!(PPK2Dataset::parse_csv_with_metadata("ZeroV", "Node", 0.0, "", valid_csv).is_err());
        assert!(PPK2Dataset::parse_csv_with_metadata("NegV", "Node", -3.3, "", valid_csv).is_err());
    }
}
