//! Visual banking during elytra flight. The player retains ordinary aim and motion.
use mod_api::ClientHost;

pub fn bank(host: &dyn ClientHost) -> f32 {
    let Some(player) = host.local_player().map(|player| player.entity()) else {
        return 0.0;
    };
    if host.camera_entity() != Some(player) || player.pose(host) != Some("fall_flying") {
        return 0.0;
    }
    let (Some([x, _, z]), Some([yaw, pitch])) = (player.velocity(host), player.rotation(host))
    else {
        return 0.0;
    };
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    let reach = f64::from(pitch).to_radians().cos();
    bank_degrees([x, z], [-sin * reach, cos * reach])
}

fn bank_degrees([x, z]: [f64; 2], [look_x, look_z]: [f64; 2]) -> f32 {
    let speed = x.hypot(z);
    let reach = look_x.hypot(look_z);
    if !speed.is_finite() || speed == 0.0 || !reach.is_finite() || reach < 1e-6 {
        return 0.0;
    }
    // atan2 gives the signed separation without an unstable acos near alignment.
    let cross = x * look_z - z * look_x;
    if cross == 0.0 {
        return 0.0;
    }
    let dot = x * look_x + z * look_z;
    (-(cross.atan2(dot).to_degrees() / 2.5).clamp(-22.5, 22.5)) as f32
}

#[cfg(test)]
mod tests {
    use super::bank_degrees;

    #[test]
    fn banking_is_signed_and_limited() {
        assert_eq!(bank_degrees([0.0, 1.0], [0.0, 1.0]), 0.0);
        assert_eq!(bank_degrees([0.0, 0.0], [0.0, 1.0]), 0.0);
        assert_eq!(bank_degrees([1.0, 0.0], [0.0, 1.0]), -22.5);
        assert_eq!(bank_degrees([-1.0, 0.0], [0.0, 1.0]), 22.5);
        assert_eq!(bank_degrees([1.0, 1.0], [0.0, 1.0]), -18.0);
    }
}
