use starrail_types::{
    buff::BuffEffect,
    character::{CharacterBaseStats, CharacterConfig, Eidolon},
    skill::{HitEntry, SkillEntry, TargetType},
    types::{BaseStatType, BuffEffectType, DamageType, ElementType, PathType, SkillTag},
};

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

fn direct_hit(id: &str, label: &str, multiplier: f64, damage_bonus: Option<f64>) -> HitEntry {
    HitEntry {
        id: id.into(),
        label: label.into(),
        damage_type: DamageType::Direct,
        base_stat_type: BaseStatType::Attack,
        multiplier,
        target_type: TargetType::Single,
        target_count: 1,
        final_multiplier: None,
        damage_bonus,
        delight_multiplier: None,
        joy_degree: None,
        laugh_points: None,
        good_show: None,
        zengxiao: None,
    }
}

fn skill(id: &str, name: &str, tag: SkillTag, hits: Vec<HitEntry>) -> SkillEntry {
    SkillEntry {
        id: id.into(),
        name: name.into(),
        tag,
        hits,
    }
}

fn circuit_arrows(id: &str, name: &str, multiplier: f64, damage_bonuses: &[f64]) -> SkillEntry {
    let hits = damage_bonuses
        .iter()
        .enumerate()
        .map(|(index, damage_bonus)| {
            direct_hit(
                &format!("{id}_arrow{}", index + 1),
                &format!("第{}箭", index + 1),
                multiplier,
                Some(*damage_bonus),
            )
        })
        .collect();
    skill(id, name, SkillTag::Skill, hits)
}

fn circuit_total(id: &str, name: &str, multiplier: f64, damage_bonuses: &[f64]) -> SkillEntry {
    let hits = damage_bonuses
        .iter()
        .enumerate()
        .map(|(index, damage_bonus)| {
            direct_hit(
                &format!("{id}_arrow{}", index + 1),
                &format!("第{}箭", index + 1),
                multiplier,
                Some(*damage_bonus),
            )
        })
        .collect();
    skill(id, name, SkillTag::Skill, hits)
}

/// Archer（巡猎·量子）
///
/// 回路连接的逐箭增伤计入命中段普通增伤区，另提供完整五箭总计卡片，
/// 使结果页既能检查每一箭，也能在已有增伤时正确求出整套战技总伤害。
pub fn archer() -> CharacterConfig {
    CharacterConfig {
        id: "archer".into(),
        name: "Archer".into(),
        element: ElementType::Quantum,
        path: PathType::Hunt,
        level: 80,
        base_stats: CharacterBaseStats {
            base_attack: 621.0,
            base_hp: 1164.0,
            base_def: 485.0,
            base_speed: 105.0,
            base_crit_rate: 0.05,
            base_crit_dmg: 0.50,
            energy_cap: 220.0,
        },
        skills: vec![
            skill(
                "archer_basic",
                "干将•莫邪",
                SkillTag::Basic,
                vec![direct_hit("archer_basic_hit", "主目标", 100.0, None)],
            ),
            circuit_arrows(
                "archer_skill",
                "伪•螺旋剑（第1-3箭）",
                360.0,
                &[0.0, 1.0, 2.0],
            ),
            circuit_total(
                "archer_skill_total",
                "伪•螺旋剑（五箭总计）",
                360.0,
                &[0.0, 1.0, 2.0, 2.0, 2.0],
            ),
            circuit_arrows(
                "archer_skill_e3",
                "伪•螺旋剑（3命，第1-3箭）",
                450.0,
                &[0.0, 1.2, 2.4],
            ),
            circuit_total(
                "archer_skill_total_e3",
                "伪•螺旋剑（3命，五箭总计）",
                450.0,
                &[0.0, 1.2, 2.4, 2.4, 2.4],
            ),
            circuit_arrows(
                "archer_skill_e6",
                "伪•螺旋剑（6命，第1-4箭）",
                450.0,
                &[0.0, 1.2, 2.4, 3.6],
            ),
            circuit_total(
                "archer_skill_total_e6",
                "伪•螺旋剑（6命，五箭总计）",
                450.0,
                &[0.0, 1.2, 2.4, 3.6, 3.6],
            ),
            skill(
                "archer_ult",
                "无限剑制",
                SkillTag::Ultimate,
                vec![direct_hit("archer_ult_hit", "主目标", 1000.0, None)],
            ),
            skill(
                "archer_ult_e5",
                "无限剑制（5命）",
                SkillTag::Ultimate,
                vec![direct_hit("archer_ult_e5_hit", "主目标", 1200.0, None)],
            ),
            skill(
                "archer_talent",
                "心眼（真）",
                SkillTag::FollowUp,
                vec![direct_hit("archer_talent_hit", "追加攻击", 200.0, None)],
            ),
            skill(
                "archer_talent_e5",
                "心眼（真）（5命）",
                SkillTag::FollowUp,
                vec![direct_hit("archer_talent_e5_hit", "追加攻击", 250.0, None)],
            ),
        ],
        self_buffs: vec![
            effect(BuffEffectType::CritDmg, 1.20),
            effect(BuffEffectType::AttackPercent, 0.18),
            effect(BuffEffectType::CritRate, 0.067),
            effect(BuffEffectType::DamageBonus, 0.224),
        ],
        eidolons: Some(vec![
            Eidolon {
                id: "archer_e1".into(),
                name: "未曾触及的理想".into(),
                description: "单个回合内施放3次战技后恢复2个战技点（不参与伤害计算）".into(),
                effects: vec![],
            },
            Eidolon {
                id: "archer_e2".into(),
                name: "未能实现的幸福".into(),
                description: "使敌方量子属性抗性降低20%，并添加量子属性弱点；添加弱点不改变原有量子抗性".into(),
                effects: vec![],
            },
            Eidolon {
                id: "archer_e3".into(),
                name: "难为凡庸的意气".into(),
                description: "战技倍率变为450%，回路连接每层战技增伤变为120%，普攻倍率变为130%".into(),
                effects: vec![],
            },
            Eidolon {
                id: "archer_e4".into(),
                name: "难称英雄的一生".into(),
                description: "终结技伤害提高150%".into(),
                effects: vec![effect(BuffEffectType::UltimateDamage, 1.50)],
            },
            Eidolon {
                id: "archer_e5".into(),
                name: "无铭孤影的守望".into(),
                description: "终结技倍率变为1200%，心眼（真）倍率变为250%".into(),
                effects: vec![],
            },
            Eidolon {
                id: "archer_e6".into(),
                name: "无尽徘徊的巡礼".into(),
                description: "回路连接的增伤上限提高1层，战技伤害无视20%防御力（第4箭与五箭总计按4层上限展示）".into(),
                effects: vec![effect(BuffEffectType::SkillDefIgnore, 0.20)],
            },
        ]),
    }
}
