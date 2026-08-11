use std::collections::BTreeMap;

use starrail_types::{
    buff::BuffEffect,
    character::{ConditionalRelicEffect, RelicCondition, RelicSetConfig},
    relic::{MainStatOption, RelicSlot},
    types::{BuffEffectType, MainStatType},
};

/// 恶海逐波的船长
pub fn sea_captain() -> RelicSetConfig {
    RelicSetConfig {
        id: "sea_captain".into(),
        name: "恶海逐波的船长".into(),
        two_piece: Some(BuffEffect {
            effect_type: BuffEffectType::CritDmg,
            value: 0.16,
            atmosphere_value: None,
            energy_cap_value: None,
            energy_cap_threshold: None,
            energy_cap_max: None,
            energy_cap_zero_only: None,
        }),
        four_piece: Some(vec![BuffEffect {
            effect_type: BuffEffectType::AttackPercent,
            value: 0.48,
            atmosphere_value: None,
            energy_cap_value: None,
            energy_cap_threshold: None,
            energy_cap_max: None,
            energy_cap_zero_only: None,
        }]),
        conditional_four_piece: None,
    }
}

/// 妖精织梦的乐园
pub fn fairy_paradise() -> RelicSetConfig {
    RelicSetConfig {
        id: "fairy_paradise".into(),
        name: "妖精织梦的乐园".into(),
        two_piece: Some(BuffEffect {
            effect_type: BuffEffectType::DamageBonus,
            value: 0.36,
            atmosphere_value: None,
            energy_cap_value: None,
            energy_cap_threshold: None,
            energy_cap_max: None,
            energy_cap_zero_only: None,
        }),
        four_piece: None,
        conditional_four_piece: None,
    }
}

/// 星如我见的领航员（四件套）
/// 四件套：攻击力提高12%；战技和终结技造成的伤害提高54%
pub fn navigator_stars() -> RelicSetConfig {
    RelicSetConfig {
        id: "navigator_stars".into(),
        name: "星如我见的领航员".into(),
        two_piece: None,
        four_piece: Some(vec![
            BuffEffect {
                effect_type: BuffEffectType::AttackPercent,
                value: 0.12,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
            BuffEffect {
                effect_type: BuffEffectType::SkillDamage,
                value: 0.54,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
            BuffEffect {
                effect_type: BuffEffectType::UltimateDamage,
                value: 0.54,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
        ]),
        conditional_four_piece: None,
    }
}

/// 天国@直播间（二件套）
pub fn heaven_broadcast() -> RelicSetConfig {
    RelicSetConfig {
        id: "heaven_broadcast".into(),
        name: "天国@直播间".into(),
        two_piece: Some(BuffEffect {
            effect_type: BuffEffectType::CritDmg,
            value: 0.48,
            atmosphere_value: None,
            energy_cap_value: None,
            energy_cap_threshold: None,
            energy_cap_max: None,
            energy_cap_zero_only: None,
        }),
        four_piece: None,
        conditional_four_piece: None,
    }
}

/// 繁星璀璨的天才
/// 2件套：属性增伤10%；4件套：无视10%防御，目标有量子弱点时额外无视10%。
pub fn genius_stars() -> RelicSetConfig {
    RelicSetConfig {
        id: "genius_stars".into(),
        name: "繁星璀璨的天才".into(),
        two_piece: Some(BuffEffect {
            effect_type: BuffEffectType::DamageBonus,
            value: 0.10,
            atmosphere_value: None,
            energy_cap_value: None,
            energy_cap_threshold: None,
            energy_cap_max: None,
            energy_cap_zero_only: None,
        }),
        four_piece: Some(vec![BuffEffect {
            effect_type: BuffEffectType::DefIgnore,
            value: 0.10,
            atmosphere_value: None,
            energy_cap_value: None,
            energy_cap_threshold: None,
            energy_cap_max: None,
            energy_cap_zero_only: None,
        }]),
        conditional_four_piece: Some(vec![ConditionalRelicEffect {
            condition: RelicCondition::TargetHasWeakness(
                starrail_types::types::ElementType::Quantum,
            ),
            effect: BuffEffect {
                effect_type: BuffEffectType::DefIgnore,
                value: 0.10,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
        }]),
    }
}

/// 返回所有遗器套装
pub fn all_relic_sets() -> Vec<RelicSetConfig> {
    vec![
        sea_captain(),
        fairy_paradise(),
        navigator_stars(),
        genius_stars(),
        heaven_broadcast(),
    ]
}

/// 遗器主词条选项（按槽位）
pub fn main_stat_options() -> BTreeMap<RelicSlot, Vec<MainStatOption>> {
    let mut map = BTreeMap::new();

    // 身体
    map.insert(
        RelicSlot::Body,
        vec![
            MainStatOption {
                stat_type: MainStatType::CritRate,
                value: 0.324,
            },
            MainStatOption {
                stat_type: MainStatType::CritDmg,
                value: 0.648,
            },
            MainStatOption {
                stat_type: MainStatType::AtkPercent,
                value: 0.432,
            },
            MainStatOption {
                stat_type: MainStatType::HpPercent,
                value: 0.432,
            },
            MainStatOption {
                stat_type: MainStatType::DefPercent,
                value: 0.540,
            },
            MainStatOption {
                stat_type: MainStatType::HealingBonus,
                value: 0.346,
            },
        ],
    );

    // 鞋
    map.insert(
        RelicSlot::Feet,
        vec![
            MainStatOption {
                stat_type: MainStatType::AtkPercent,
                value: 0.432,
            },
            MainStatOption {
                stat_type: MainStatType::Speed,
                value: 25.0,
            },
            MainStatOption {
                stat_type: MainStatType::HpPercent,
                value: 0.432,
            },
            MainStatOption {
                stat_type: MainStatType::DefPercent,
                value: 0.540,
            },
        ],
    );

    // 球
    map.insert(
        RelicSlot::Sphere,
        vec![
            MainStatOption {
                stat_type: MainStatType::DamageBonus,
                value: 0.388,
            },
            MainStatOption {
                stat_type: MainStatType::AtkPercent,
                value: 0.432,
            },
            MainStatOption {
                stat_type: MainStatType::HpPercent,
                value: 0.432,
            },
            MainStatOption {
                stat_type: MainStatType::DefPercent,
                value: 0.540,
            },
        ],
    );

    // 绳
    map.insert(
        RelicSlot::Rope,
        vec![
            MainStatOption {
                stat_type: MainStatType::AtkPercent,
                value: 0.432,
            },
            MainStatOption {
                stat_type: MainStatType::EnergyRegen,
                value: 0.194,
            },
            MainStatOption {
                stat_type: MainStatType::BreakEffect,
                value: 0.648,
            },
            MainStatOption {
                stat_type: MainStatType::HpPercent,
                value: 0.432,
            },
            MainStatOption {
                stat_type: MainStatType::DefPercent,
                value: 0.540,
            },
        ],
    );

    map
}

/// 固定主词条（头、手）
pub fn fixed_main_stats() -> BTreeMap<RelicSlot, MainStatOption> {
    let mut map = BTreeMap::new();
    map.insert(
        RelicSlot::Head,
        MainStatOption {
            stat_type: MainStatType::HpFlat,
            value: 705.0,
        },
    );
    map.insert(
        RelicSlot::Hands,
        MainStatOption {
            stat_type: MainStatType::AtkFlat,
            value: 352.0,
        },
    );
    map
}
