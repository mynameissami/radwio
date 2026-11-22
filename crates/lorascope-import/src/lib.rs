//! Nordic PPK2 and measurement import module for LoRaScope.
//! Implements Phase 7 CSV import scaffolding.

use lorascope_domain::prelude::*;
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
    pub source: DataSource,
    pub sample_count: usize,
    pub average_current_ma: f64,
    pub max_current_ma: f64,
    pub min_current_ma: f64,
    pub samples: Vec<PowerSample>,
}

impl PPK2Dataset {
    pub fn parse_csv_str(name: &str, csv_content: &str) -> Result<Self, ImportError> {
        let mut samples = Vec::new();
        let mut sum = 0.0;
        let mut max_curr = f64::MIN;
        let mut min_curr = f64::MAX;

        for (line_idx, line) in csv_content.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line_idx == 0 && line.to_lowercase().contains("time") {
                continue;
            }
            let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
            if parts.len() < 2 {
                continue;
            }
            let time_val: f64 = parts[0].parse().map_err(|e| {
                ImportError::InvalidFormat(format!("Line {}: time error {:?}", line_idx, e))
            })?;
            let curr_val: f64 = parts[1].parse().map_err(|e| {
                ImportError::InvalidFormat(format!("Line {}: current error {:?}", line_idx, e))
            })?;

            sum += curr_val;
            if curr_val > max_curr {
                max_curr = curr_val;
            }
            if curr_val < min_curr {
                min_curr = curr_val;
            }
            samples.push(PowerSample {
                timestamp_sec: time_val,
                current_ma: curr_val,
            });
        }

        let count = samples.len();
        if count == 0 {
            return Err(ImportError::InvalidFormat(
                "No valid sample rows found in CSV".into(),
            ));
        }

        Ok(Self {
            name: name.to_string(),
            source: DataSource::ImportedMeasurement,
            sample_count: count,
            average_current_ma: sum / count as f64,
            max_current_ma: max_curr,
            min_current_ma: min_curr,
            samples,
        })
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
}
