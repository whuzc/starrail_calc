use starrail_types::{buff::BuffEffect, character::LightConeConfig, types::BuffEffectType};

/// 黎明恰如此燃烧
pub fn dawn_burns() -> LightConeConfig {
    LightConeConfig {
        id: "dawn_burns_like_this".into(),
        name: "黎明恰如此燃烧".into(),
        base_attack: 688.0,
        base_hp: 953.0,
        base_def: 397.0,
        effects: vec![
            BuffEffect {
                effect_type: BuffEffectType::Speed,
                value: 12.0,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
            BuffEffect {
                effect_type: BuffEffectType::DefIgnore,
                value: 0.18,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
            BuffEffect {
                effect_type: BuffEffectType::DamageBonus,
                value: 0.60,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
        ],
    }
}
