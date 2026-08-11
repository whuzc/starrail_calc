mod dawn_burns;
mod ideal_burning_hell;

pub use dawn_burns::dawn_burns;
pub use ideal_burning_hell::ideal_burning_hell;

use starrail_types::character::LightConeConfig;

/// 返回所有光锥配置
pub fn all_light_cones() -> Vec<LightConeConfig> {
    vec![dawn_burns(), ideal_burning_hell()]
}
