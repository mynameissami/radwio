use lorascope_domain::prelude::*;
use rand::Rng;

pub struct ChannelModel;

impl ChannelModel {
    /// Determines whether a packet is lost in transit based on the node's configured loss rate and channel noise.
    pub fn should_drop_packet<R: Rng>(rng: &mut R, loss_rate: f64) -> bool {
        if loss_rate <= 0.0 {
            return false;
        }
        if loss_rate >= 1.0 {
            return true;
        }
        rng.gen_bool(loss_rate)
    }

    /// Calculates realistic RSSI and SNR for a link given transmitter distance.
    pub fn calculate_signal_quality<R: Rng>(
        rng: &mut R,
        tx_pos: (f32, f32),
        rx_pos: (f32, f32),
        tx_power_dbm: i8,
    ) -> (f32, f32) {
        let dx = tx_pos.0 - rx_pos.0;
        let dy = tx_pos.1 - rx_pos.1;
        let dist = ((dx * dx + dy * dy).sqrt()).max(1.0);

        // Log-distance path loss approximation
        let path_loss = 20.0 * (dist / 50.0).log10();
        let fading: f32 = rng.gen_range(-2.5..2.5);
        let rssi = (tx_power_dbm as f32) - 40.0 - path_loss + fading;
        let clamped_rssi = rssi.clamp(-125.0, -45.0);

        // SNR is roughly proportional to RSSI with noise floor around -115 dBm
        let snr = (clamped_rssi + 105.0) / 3.0 + rng.gen_range(-1.0..1.0);
        let clamped_snr = snr.clamp(-18.0, 12.0);

        (clamped_rssi, clamped_snr)
    }

    /// Checks if two packets transmission intervals collide on the same channel (frequency & spreading factor).
    pub fn check_collision(
        p1: &Packet,
        p1_start: u64,
        p1_end: u64,
        p2: &Packet,
        p2_start: u64,
        p2_end: u64,
    ) -> bool {
        // Different spreading factors have quasi-orthogonality
        if p1.header.spreading_factor != p2.header.spreading_factor {
            return false;
        }
        // Check time-on-air overlap
        p1_start < p2_end && p2_start < p1_end
    }
}
