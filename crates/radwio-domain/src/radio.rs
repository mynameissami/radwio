use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default,
)]
pub enum SpreadingFactor {
    SF7 = 7,
    SF8 = 8,
    SF9 = 9,
    SF10 = 10,
    SF11 = 11,
    #[default]
    SF12 = 12,
}

impl SpreadingFactor {
    pub fn value(&self) -> u32 {
        *self as u32
    }

    pub fn all() -> &'static [SpreadingFactor] {
        &[
            SpreadingFactor::SF7,
            SpreadingFactor::SF8,
            SpreadingFactor::SF9,
            SpreadingFactor::SF10,
            SpreadingFactor::SF11,
            SpreadingFactor::SF12,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Bandwidth {
    BW125 = 125,
    #[default]
    BW250 = 250,
    BW500 = 500,
}

impl Bandwidth {
    pub fn in_khz(&self) -> f64 {
        *self as u32 as f64
    }

    pub fn in_hz(&self) -> f64 {
        self.in_khz() * 1000.0
    }

    pub fn all() -> &'static [Bandwidth] {
        &[Bandwidth::BW125, Bandwidth::BW250, Bandwidth::BW500]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CodingRate {
    #[default]
    CR4_5 = 1, // 4/5
    CR4_6 = 2, // 4/6
    CR4_7 = 3, // 4/7
    CR4_8 = 4, // 4/8
}

impl CodingRate {
    pub fn denominator(&self) -> u32 {
        4 + (*self as u32)
    }

    pub fn all() -> &'static [CodingRate] {
        &[
            CodingRate::CR4_5,
            CodingRate::CR4_6,
            CodingRate::CR4_7,
            CodingRate::CR4_8,
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum RegionalBand {
    #[default]
    EU868,
    US915,
    AS923,
    AU915,
}

impl RegionalBand {
    pub fn all() -> &'static [RegionalBand] {
        &[
            RegionalBand::EU868,
            RegionalBand::US915,
            RegionalBand::AS923,
            RegionalBand::AU915,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            RegionalBand::EU868 => "EU868 (1% DC)",
            RegionalBand::US915 => "US915 (No DC)",
            RegionalBand::AS923 => "AS923 (1% DC)",
            RegionalBand::AU915 => "AU915 (No DC)",
        }
    }

    /// Regulatory sub-band duty-cycle cap as a fraction (e.g., 0.01 = 1%), or None if dwell-time regulated.
    pub fn duty_cycle_limit(&self) -> Option<f64> {
        match self {
            RegionalBand::EU868 | RegionalBand::AS923 => Some(0.01),
            RegionalBand::US915 | RegionalBand::AU915 => None,
        }
    }

    pub fn max_tx_power_dbm(&self) -> i8 {
        match self {
            RegionalBand::EU868 => 14,
            RegionalBand::AS923 => 16,
            RegionalBand::US915 | RegionalBand::AU915 => 30,
        }
    }

    pub fn default_freq_hz(&self) -> u64 {
        match self {
            RegionalBand::EU868 => 868_100_000,
            RegionalBand::US915 => 902_300_000,
            RegionalBand::AS923 => 923_200_000,
            RegionalBand::AU915 => 915_200_000,
        }
    }

    /// Resolve a human-readable band label (as shown in the hardware UI) to a
    /// supported regulatory profile.
    ///
    /// Returns `None` for "Unspecified", "Custom", or unsupported bands so the
    /// RF gate can refuse to arm rather than guessing a frequency plan.
    pub fn from_label(label: &str) -> Option<Self> {
        let upper = label.trim().to_ascii_uppercase();
        if upper.contains("EU868") {
            Some(RegionalBand::EU868)
        } else if upper.contains("US915") {
            Some(RegionalBand::US915)
        } else if upper.contains("AS923") {
            Some(RegionalBand::AS923)
        } else if upper.contains("AU915") {
            Some(RegionalBand::AU915)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RadioConfiguration {
    pub frequency_hz: u64,
    pub bandwidth: Bandwidth,
    pub spreading_factor: SpreadingFactor,
    pub coding_rate: CodingRate,
    pub tx_power_dbm: i8,
    pub preamble_len: u16,
    pub explicit_header: bool,
    pub crc_enabled: bool,
    pub low_data_rate_optimize: bool,
}

impl Default for RadioConfiguration {
    fn default() -> Self {
        Self {
            frequency_hz: 868_100_000, // 868.1 MHz standard EU channel
            bandwidth: Bandwidth::BW125,
            spreading_factor: SpreadingFactor::SF7,
            coding_rate: CodingRate::CR4_5,
            tx_power_dbm: 14,
            preamble_len: 8,
            explicit_header: true,
            crc_enabled: true,
            low_data_rate_optimize: false,
        }
    }
}

impl RadioConfiguration {
    /// Calculate exact LoRa time-on-air in milliseconds according to standard Semtech SX1276/SX1262 formulas.
    pub fn calculate_time_on_air_ms(&self, payload_bytes: usize) -> f64 {
        let sf = self.spreading_factor.value() as f64;
        let bw = self.bandwidth.in_hz();
        let t_sym = (2.0f64.powf(sf) / bw) * 1000.0; // symbol period in ms

        // Preamble duration
        let n_preamble = self.preamble_len as f64;
        let t_preamble = (n_preamble + 4.25) * t_sym;

        // Payload symbol count
        let de =
            if self.low_data_rate_optimize || (sf >= 11.0 && self.bandwidth == Bandwidth::BW125) {
                1.0
            } else {
                0.0
            };

        let ih: f64 = if self.explicit_header { 0.0 } else { 1.0 };
        let crc: f64 = if self.crc_enabled { 1.0 } else { 0.0 };
        let cr = self.coding_rate as u32 as f64;

        let pl = payload_bytes as f64;
        let numerator = 8.0 * pl - 4.0 * sf + 28.0 + 16.0 * crc - 20.0 * ih;
        let denominator = 4.0 * (sf - 2.0 * de);

        let payload_sym_nb = if denominator <= 0.0 {
            8.0
        } else {
            let terms = (numerator / denominator).ceil();
            8.0 + terms.max(0.0) * (cr + 4.0)
        };

        let t_payload = payload_sym_nb * t_sym;
        t_preamble + t_payload
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_time_on_air_positive_and_realistic() {
        let config = RadioConfiguration::default();
        let toa_10 = config.calculate_time_on_air_ms(10);
        let toa_50 = config.calculate_time_on_air_ms(50);

        assert!(toa_10 > 10.0 && toa_10 < 100.0, "TOA 10 bytes: {toa_10} ms");
        assert!(toa_50 > toa_10, "Higher payload must have longer TOA");
    }

    #[test]
    fn test_sf_impacts_toa() {
        let config_sf7 = RadioConfiguration {
            spreading_factor: SpreadingFactor::SF7,
            ..Default::default()
        };

        let config_sf12 = RadioConfiguration {
            spreading_factor: SpreadingFactor::SF12,
            ..Default::default()
        };

        let toa_sf7 = config_sf7.calculate_time_on_air_ms(20);
        let toa_sf12 = config_sf12.calculate_time_on_air_ms(20);

        assert!(
            toa_sf12 > toa_sf7 * 10.0,
            "SF12 TOA should be roughly 2^5 = 32x longer than SF7"
        );
    }

    #[test]
    fn regional_band_label_parsing_is_explicit() {
        assert_eq!(
            RegionalBand::from_label("EU868 (863–870 MHz)"),
            Some(RegionalBand::EU868)
        );
        assert_eq!(
            RegionalBand::from_label("US915 (902–928 MHz)"),
            Some(RegionalBand::US915)
        );
        assert_eq!(
            RegionalBand::from_label("AS923 (920–923 MHz)"),
            Some(RegionalBand::AS923)
        );
        assert_eq!(
            RegionalBand::from_label("AU915 (915–928 MHz)"),
            Some(RegionalBand::AU915)
        );
        assert_eq!(
            RegionalBand::from_label("Unspecified — Check Local Allocation"),
            None
        );
        assert_eq!(RegionalBand::from_label("Custom (Verified Locally)"), None);
    }
}
