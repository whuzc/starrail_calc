use starrail_types::{
    buff::{BuffEffect, PoemConfig},
    types::BuffEffectType,
};

/// 黄金裔角色名（共 14 名）
pub const GOLDEN_ELDERS: &[&str] = &[
    "昔涟",
    "缇宝",
    "刻律德菈",
    "长夜月",
    "丹恒·腾荒",
    "海瑟音",
    "风堇",
    "白厄",
    "那刻夏",
    "阿格莱雅",
    "万敌",
    "遐蝶",
    "赛飞儿",
    "开拓者·记忆",
];

/// 此诗，献予一切生命（通用）
fn poem_all_life() -> PoemConfig {
    PoemConfig {
        id: "poem_all_life".into(),
        name: "此诗，献予一切生命".into(),
        effects: vec![BuffEffect {
            effect_type: BuffEffectType::DamageBonus,
            value: 0.40,
            atmosphere_value: None,
            energy_cap_value: None,
            energy_cap_threshold: None,
            energy_cap_max: None,
            energy_cap_zero_only: None,
        }],
        gold_spawn_ids: None,
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 献予「创世」之诗 — 开拓者·记忆
fn poem_creation() -> PoemConfig {
    PoemConfig {
        id: "poem_creation".into(),
        name: "献予「创世」之诗".into(),
        effects: vec![],
        gold_spawn_ids: Some(vec!["kaituozhe".into()]),
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 献予「浪漫」之诗 — 阿格莱雅
fn poem_romance() -> PoemConfig {
    PoemConfig {
        id: "poem_romance".into(),
        name: "献予「浪漫」之诗".into(),
        effects: vec![
            BuffEffect {
                effect_type: BuffEffectType::DamageBonus,
                value: 0.72,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
            BuffEffect {
                effect_type: BuffEffectType::DefIgnore,
                value: 0.36,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
        ],
        gold_spawn_ids: Some(vec!["aglay".into()]),
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 献予「门径」之诗 — 缇宝
fn poem_gate() -> PoemConfig {
    PoemConfig {
        id: "poem_gate".into(),
        name: "献予「门径」之诗".into(),
        effects: vec![BuffEffect {
            effect_type: BuffEffectType::DefIgnore,
            value: 0.12,
            atmosphere_value: None,
            energy_cap_value: None,
            energy_cap_threshold: None,
            energy_cap_max: None,
            energy_cap_zero_only: None,
        }],
        gold_spawn_ids: Some(vec!["tibao".into()]),
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 献予「纷争」之诗 — 万敌
fn poem_strife() -> PoemConfig {
    PoemConfig {
        id: "poem_strife".into(),
        name: "献予「纷争」之诗".into(),
        effects: vec![BuffEffect {
            effect_type: BuffEffectType::CritDmg,
            value: 2.00,
            atmosphere_value: None,
            energy_cap_value: None,
            energy_cap_threshold: None,
            energy_cap_max: None,
            energy_cap_zero_only: None,
        }],
        gold_spawn_ids: Some(vec!["wandi".into()]),
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 献予「生死」之诗 — 遐蝶
fn poem_life_death() -> PoemConfig {
    PoemConfig {
        id: "poem_life_death".into(),
        name: "献予「生死」之诗".into(),
        effects: vec![],
        gold_spawn_ids: Some(vec!["xiadie".into()]),
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 献予「理性」之诗 — 那刻夏
fn poem_reason() -> PoemConfig {
    PoemConfig {
        id: "poem_reason".into(),
        name: "献予「理性」之诗".into(),
        effects: vec![
            BuffEffect {
                effect_type: BuffEffectType::AttackPercent,
                value: 0.60,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
            BuffEffect {
                effect_type: BuffEffectType::DamageBonus,
                value: 0.40,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
        ],
        gold_spawn_ids: Some(vec!["nakexia".into()]),
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 献予「天空」之诗 — 风堇
fn poem_sky() -> PoemConfig {
    PoemConfig {
        id: "poem_sky".into(),
        name: "献予「天空」之诗".into(),
        effects: vec![],
        gold_spawn_ids: Some(vec!["fengjin".into()]),
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 献予「诡计」之诗 — 赛飞儿
fn poem_trickery() -> PoemConfig {
    PoemConfig {
        id: "poem_trickery".into(),
        name: "献予「诡计」之诗".into(),
        effects: vec![
            BuffEffect {
                effect_type: BuffEffectType::DamageBonus,
                value: 0.36,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
            BuffEffect {
                effect_type: BuffEffectType::DefReduction,
                value: 0.20,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
            BuffEffect {
                effect_type: BuffEffectType::DefReduction,
                value: 0.12,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
        ],
        gold_spawn_ids: Some(vec!["saifeier".into()]),
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 献予「负世」之诗 — 白厄
fn poem_world_bearing() -> PoemConfig {
    PoemConfig {
        id: "poem_world_bearing".into(),
        name: "献予「负世」之诗".into(),
        effects: vec![
            BuffEffect {
                effect_type: BuffEffectType::CritDmg,
                value: 0.36,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
            BuffEffect {
                effect_type: BuffEffectType::CritRate,
                value: 0.16,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            },
        ],
        gold_spawn_ids: Some(vec!["baiE".into()]),
        extra_multiplier: Some(10.0),
        extra_count: Some(5),
    }
}

/// 献予「海洋」之诗 — 海瑟音
fn poem_ocean() -> PoemConfig {
    PoemConfig {
        id: "poem_ocean".into(),
        name: "献予「海洋」之诗".into(),
        effects: vec![BuffEffect {
            effect_type: BuffEffectType::DamageBonus,
            value: 1.20,
            atmosphere_value: None,
            energy_cap_value: None,
            energy_cap_threshold: None,
            energy_cap_max: None,
            energy_cap_zero_only: None,
        }],
        gold_spawn_ids: Some(vec!["haisuoyin".into()]),
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 献予「律法」之诗 — 刻律德菈
fn poem_law() -> PoemConfig {
    PoemConfig {
        id: "poem_law".into(),
        name: "献予「律法」之诗".into(),
        effects: vec![BuffEffect {
            effect_type: BuffEffectType::CritDmg,
            value: 0.30,
            atmosphere_value: None,
            energy_cap_value: None,
            energy_cap_threshold: None,
            energy_cap_max: None,
            energy_cap_zero_only: None,
        }],
        gold_spawn_ids: Some(vec!["keli_dela".into()]),
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 献予「岁月」之诗 — 长夜月
fn poem_time() -> PoemConfig {
    PoemConfig {
        id: "poem_time".into(),
        name: "献予「岁月」之诗".into(),
        effects: vec![BuffEffect {
            effect_type: BuffEffectType::DamageBonus,
            value: 0.18,
            atmosphere_value: None,
            energy_cap_value: None,
            energy_cap_threshold: None,
            energy_cap_max: None,
            energy_cap_zero_only: None,
        }],
        gold_spawn_ids: Some(vec!["changyeyue".into()]),
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 献予「大地」之诗 — 丹恒·腾荒
fn poem_earth() -> PoemConfig {
    PoemConfig {
        id: "poem_earth".into(),
        name: "献予「大地」之诗".into(),
        effects: vec![BuffEffect {
            effect_type: BuffEffectType::DamageBonus,
            value: 0.24,
            atmosphere_value: None,
            energy_cap_value: None,
            energy_cap_threshold: None,
            energy_cap_max: None,
            energy_cap_zero_only: None,
        }],
        gold_spawn_ids: Some(vec!["danheng_teng".into()]),
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 献予「真我」之诗 — 昔涟
fn poem_true_self() -> PoemConfig {
    PoemConfig {
        id: "poem_true_self".into(),
        name: "献予「真我」之诗".into(),
        effects: vec![],
        gold_spawn_ids: Some(vec!["xilian".into()]),
        extra_multiplier: None,
        extra_count: None,
    }
}

/// 返回所有诗篇配置
pub fn all_poems() -> Vec<PoemConfig> {
    vec![
        poem_all_life(),
        poem_creation(),
        poem_romance(),
        poem_gate(),
        poem_strife(),
        poem_life_death(),
        poem_reason(),
        poem_sky(),
        poem_trickery(),
        poem_world_bearing(),
        poem_ocean(),
        poem_law(),
        poem_time(),
        poem_earth(),
        poem_true_self(),
    ]
}
