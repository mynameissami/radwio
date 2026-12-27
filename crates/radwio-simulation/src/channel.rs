use radwio_domain::prelude::*;
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationConfig {
    pub collision_modeling: bool,
    pub capture_effect: bool,
    pub capture_threshold_db: f32,
    pub acks_enabled: bool,
    pub max_retries: u8,
    pub ack_timeout_ms: u64,
    pub path_loss_exponent: f32,
    pub fading_std_db: f32,
    pub mesh_routing_enabled: bool,
    pub max_hops: u8,
    #[serde(default)]
    pub regional_band: RegionalBand,
    #[serde(default)]
    pub enforce_duty_cycle: bool,
    #[serde(default)]
    pub sim_duration_limit_ms: Option<u64>,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            collision_modeling: false,
            capture_effect: true,
            capture_threshold_db: 6.0,
            acks_enabled: false,
            max_retries: 2,
            ack_timeout_ms: 2000,
            path_loss_exponent: 2.2,
            fading_std_db: 2.5,
            mesh_routing_enabled: false,
            max_hops: 3,
            regional_band: RegionalBand::EU868,
            enforce_duty_cycle: false,
            sim_duration_limit_ms: None,
        }
    }
}

pub struct ChannelModel;

impl ChannelModel {
    /// Determines whether a packet is lost in transit based on the node's configured loss rate.
    pub fn should_drop_packet<R: Rng>(rng: &mut R, loss_rate: f64) -> bool {
        if loss_rate <= 0.0 {
            return false;
        }
        if loss_rate >= 1.0 {
            return true;
        }
        rng.gen_bool(loss_rate)
    }

    /// Approximate SX1262 receiver sensitivity threshold (dBm) for SF & BW.
    pub fn sensitivity_threshold_dbm(radio: &RadioConfiguration) -> f32 {
        let sf_base = match radio.spreading_factor {
            SpreadingFactor::SF7 => -123.0,
            SpreadingFactor::SF8 => -126.0,
            SpreadingFactor::SF9 => -129.0,
            SpreadingFactor::SF10 => -132.0,
            SpreadingFactor::SF11 => -134.5,
            SpreadingFactor::SF12 => -137.0,
        };
        let bw_penalty = match radio.bandwidth {
            Bandwidth::BW125 => 0.0,
            Bandwidth::BW250 => 3.0,
            Bandwidth::BW500 => 6.0,
        };
        sf_base + bw_penalty
    }

    /// Calculates simplified log-distance RSSI (dBm) and SNR (dB) for a link.
    pub fn calculate_signal_quality<R: Rng>(
        rng: &mut R,
        tx_pos: (f32, f32),
        rx_pos: (f32, f32),
        tx_power_dbm: i8,
        path_loss_exponent: f32,
        fading_std_db: f32,
    ) -> (f32, f32) {
        let dx = tx_pos.0 - rx_pos.0;
        let dy = tx_pos.1 - rx_pos.1;
        let dist = ((dx * dx + dy * dy).sqrt()).max(1.0);

        let path_loss = 10.0 * path_loss_exponent * (dist / 50.0).log10();
        let fading: f32 = if fading_std_db > 0.0 {
            rng.gen_range(-fading_std_db..fading_std_db)
        } else {
            0.0
        };
        let rssi = (tx_power_dbm as f32) - 42.0 - path_loss + fading;
        let clamped_rssi = rssi.clamp(-140.0, -40.0);

        let snr = (clamped_rssi + 108.0) / 3.0 + rng.gen_range(-1.0..1.0);
        let clamped_snr = snr.clamp(-20.0, 14.0);

        (clamped_rssi, clamped_snr)
    }

    /// Checks if two transmission intervals overlap on the same spreading factor.
    pub fn check_collision(
        p1: &Packet,
        p1_start: u64,
        p1_end: u64,
        p2: &Packet,
        p2_start: u64,
        p2_end: u64,
    ) -> bool {
        if p1.header.spreading_factor != p2.header.spreading_factor {
            return false;
        }
        p1_start < p2_end && p2_start < p1_end
    }
}
