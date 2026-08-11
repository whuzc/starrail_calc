use starrail_types::{buff::BuffEffect, character::LightConeConfig, types::BuffEffectType};

fn effect(effect_type: BuffEffectType, value: f64) -> BuffEffect {
    BuffEffect {
        effect_type,
        value,
        atmosphere_value: None,
        energy_cap_value: None,
        energy_cap_threshold: None,
        energy_cap_max: None,
        energy_cap_zero_only: None,
    }
}

/// 理想燃烧的地狱
pub fn ideal_burning_hell() -> LightConeConfig {
    LightConeConfig {
        id: "ideal_burning_hell".into(),
        name: "理想燃烧的地狱".into(),
        base_hp: 953.0,
        base_attack: 582.0,
        base_def: 529.0,
        effects: vec![
            effect(BuffEffectType::CritRate, 0.16),
            effect(BuffEffectType::AttackPercent, 0.80),
        ],
    }
}
