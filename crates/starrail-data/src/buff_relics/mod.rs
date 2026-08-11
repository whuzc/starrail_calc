use starrail_types::{
    buff::{BuffEffect, BuffEntry, BuffSource},
    types::{BuffEffectType, DamageType, SkillTag},
};

/// 不老者的仙舟 (二件套)
fn buzhou() -> BuffSource {
    BuffSource {
        id: "buff_relic_buzhou".into(),
        name: "不老者的仙舟".into(),
        category: Some("辅助遗器(二件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_buzhou_atk".into(),
            name: "仙舟·攻击力".into(),
            description: "我方全体在本场战斗中攻击力提高8%".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::AttackPercent,
                value: 0.08,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: None,
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 沉陆海域露莎卡 (二件套)
fn lusaka() -> BuffSource {
    BuffSource {
        id: "buff_relic_lusaka".into(),
        name: "沉陆海域露莎卡".into(),
        category: Some("辅助遗器(二件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_lusaka_atk".into(),
            name: "露莎卡·攻击力".into(),
            description: "出战角色攻击力提高12%".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::AttackPercent,
                value: 0.12,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: None,
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 梦想之地匹诺康尼 (二件套)
fn pinocconi() -> BuffSource {
    BuffSource {
        id: "buff_relic_pinocconi".into(),
        name: "梦想之地匹诺康尼".into(),
        category: Some("辅助遗器(二件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_pinocconi_dmg".into(),
            name: "匹诺康尼·增伤".into(),
            description: "我方角色造成的伤害提高10%".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::DamageBonus,
                value: 0.10,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: None,
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 千星荟萃之城 (二件套)
fn star_city() -> BuffSource {
    BuffSource {
        id: "buff_relic_star_city".into(),
        name: "千星荟萃之城".into(),
        category: Some("辅助遗器(二件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_star_city_cd".into(),
            name: "千星城·暴击伤害".into(),
            description: "我方全体暴击伤害提高12%，该效果无法叠加".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::CritDmg,
                value: 0.12,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: Some(1),
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 永恒之地翁法罗斯 (二件套)
fn olympus() -> BuffSource {
    BuffSource {
        id: "buff_relic_olympus".into(),
        name: "永恒之地翁法罗斯".into(),
        category: Some("辅助遗器(二件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_olympus_spd".into(),
            name: "翁法罗斯·速度".into(),
            description: "我方全体速度提高8%，该效果无法叠加".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::Speed,
                value: 8.0,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: Some(1),
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 折断的龙骨 (二件套)
fn broken_dragon() -> BuffSource {
    BuffSource {
        id: "buff_relic_broken_dragon".into(),
        name: "折断的龙骨".into(),
        category: Some("辅助遗器(二件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_broken_dragon_cd".into(),
            name: "龙骨·暴击伤害".into(),
            description: "我方全体暴击伤害提高10%".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::CritDmg,
                value: 0.10,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: None,
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 骇域漫游的信使 (四件套)
fn messenger() -> BuffSource {
    BuffSource {
        id: "buff_relic_messenger".into(),
        name: "骇域漫游的信使".into(),
        category: Some("辅助遗器(四件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_messenger_spd".into(),
            name: "信使·速度".into(),
            description: "我方全体速度提高12%，该效果无法叠加".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::Speed,
                value: 12.0,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: Some(1),
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 机心戏梦的钟表匠 (四件套)
fn clockmaker() -> BuffSource {
    BuffSource {
        id: "buff_relic_clockmaker".into(),
        name: "机心戏梦的钟表匠".into(),
        category: Some("辅助遗器(四件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_clockmaker_be".into(),
            name: "钟表匠·击破特攻".into(),
            description: "我方全体击破特攻提高30%，该效果无法叠加".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::BreakEffect,
                value: 0.30,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: Some(1),
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 叩问天工的名冶 (四件套)
fn smith() -> BuffSource {
    BuffSource {
        id: "buff_relic_smith".into(),
        name: "叩问天工的名冶".into(),
        category: Some("辅助遗器(四件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_smith_dmg".into(),
            name: "名冶·助燃".into(),
            description: "使我方全体造成的伤害增加15%，该效果无法叠加".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::DamageBonus,
                value: 0.15,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: Some(1),
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 烈阳惊雷的女武神 (四件套)
fn valkyrie() -> BuffSource {
    BuffSource {
        id: "buff_relic_valkyrie".into(),
        name: "烈阳惊雷的女武神".into(),
        category: Some("辅助遗器(四件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_valkyrie_cd".into(),
            name: "女武神·暴击伤害".into(),
            description: "我方全体暴击伤害提高15%，该效果无法叠加".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::CritDmg,
                value: 0.15,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: Some(1),
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 应天涉远的卜者 (四件套)
fn diviner() -> BuffSource {
    BuffSource {
        id: "buff_relic_diviner".into(),
        name: "应天涉远的卜者".into(),
        category: Some("辅助遗器(四件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_diviner_joy".into(),
            name: "卜者·欢愉度".into(),
            description: "使我方全体欢愉度提高10%，该效果无法叠加".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::GoodShow,
                value: 0.10,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: Some(1),
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 再创天地的救世主 (四件套)
fn savior() -> BuffSource {
    BuffSource {
        id: "buff_relic_savior".into(),
        name: "再创天地的救世主".into(),
        category: Some("辅助遗器(四件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_savior_dmg".into(),
            name: "救世主·增伤".into(),
            description: "我方全体造成的伤害提高15%".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::DamageBonus,
                value: 0.15,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: None,
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 重循苦旅的司铎 (四件套)
fn priest() -> BuffSource {
    BuffSource {
        id: "buff_relic_priest".into(),
        name: "重循苦旅的司铎".into(),
        category: Some("辅助遗器(四件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_priest_cd".into(),
            name: "司铎·暴击伤害".into(),
            description: "使技能目标的暴击伤害提高36%".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::CritDmg,
                value: 0.36,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: None,
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 自匿星芒的隐士 (四件套)
fn hermit() -> BuffSource {
    BuffSource {
        id: "buff_relic_hermit".into(),
        name: "自匿星芒的隐士".into(),
        category: Some("辅助遗器(四件套)".into()),
        atmosphere_cap: None,
        buffs: vec![BuffEntry {
            id: "buff_relic_hermit_cd".into(),
            name: "隐士·暴击伤害".into(),
            description: "我方目标暴击伤害提高15%".into(),
            tags: vec![SkillTag::AllDamage],
            damage_types: vec![
                DamageType::Direct,
                DamageType::Dot,
                DamageType::Break,
                DamageType::SuperBreak,
            ],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::CritDmg,
                value: 0.15,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: None,
            atmosphere_cap_bonus: None,
        }],
    }
}

/// 返回所有辅助遗器 Buff 来源
pub fn all_buff_relics() -> Vec<BuffSource> {
    vec![
        buzhou(),
        lusaka(),
        pinocconi(),
        star_city(),
        olympus(),
        broken_dragon(),
        messenger(),
        clockmaker(),
        smith(),
        valkyrie(),
        diviner(),
        savior(),
        priest(),
        hermit(),
    ]
}
