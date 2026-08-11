use starrail_types::{
    buff::{BuffEffect, BuffEntry, BuffSource},
    types::{BuffEffectType, DamageType, SkillTag},
};

const DIRECT_DAMAGE_TYPES: &[DamageType] = &[
    DamageType::Direct,
    DamageType::Dot,
    DamageType::Break,
    DamageType::SuperBreak,
];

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

fn buff(
    id: &str,
    name: &str,
    description: &str,
    tags: Vec<SkillTag>,
    effects: Vec<BuffEffect>,
    condition_description: Option<&str>,
    is_conditional: bool,
) -> BuffEntry {
    BuffEntry {
        id: id.into(),
        name: name.into(),
        description: description.into(),
        tags,
        damage_types: DIRECT_DAMAGE_TYPES.to_vec(),
        effects,
        condition_description: condition_description.map(str::to_owned),
        is_conditional,
        enabled: true,
        source_based: None,
        source_name: None,
        max_stack: None,
        atmosphere_cap_bonus: None,
    }
}

/// 远坂凛
pub fn tosaka_rin() -> BuffSource {
    BuffSource {
        id: "tosaka_rin".into(),
        name: "远坂凛".into(),
        category: Some("角色辅助".into()),
        atmosphere_cap: None,
        buffs: vec![
            buff(
                "tosaka_rin_star_furnace",
                "山脉震撼•明星之薪",
                "使敌方全体受到的伤害提高20%",
                vec![SkillTag::AllDamage],
                vec![effect(BuffEffectType::Vulnerability, 0.20)],
                None,
                false,
            ),
            buff(
                "tosaka_rin_gem_magic",
                "宝石魔术",
                "我方目标暴击伤害提高70%",
                vec![SkillTag::AllDamage],
                vec![effect(BuffEffectType::CritDmg, 0.70)],
                None,
                false,
            ),
            buff(
                "tosaka_rin_combo",
                "自在远坂流",
                "当输出角色为Archer时，获得300%攻击力的量子属性追加攻击",
                vec![SkillTag::FollowUp],
                vec![],
                Some("仅当输出角色为 Archer 生效；作为独立追加攻击结果展示"),
                true,
            ),
            buff(
                "tosaka_rin_elegance",
                "秉持优雅",
                "若输出角色为Archer，攻击力提高150%，量子属性抗性穿透提高15%",
                vec![SkillTag::AllDamage],
                vec![
                    effect(BuffEffectType::AttackPercent, 1.50),
                    effect(BuffEffectType::ResistPenetration, 0.15),
                ],
                Some("仅当输出角色为 Archer 生效"),
                true,
            ),
            buff(
                "tosaka_rin_e2",
                "位面的旅行者（二命）",
                "我方全体造成的战技伤害为原伤害的130%；独立乘区，在战技伤害结算后生效",
                vec![SkillTag::Skill],
                vec![effect(BuffEffectType::SkillFinalMultiplier, 0.30)],
                Some("独立最终乘区：仅作用于战技结果"),
                true,
            ),
        ],
    }
}

/// 千冶•刃
pub fn qianyi_blade() -> BuffSource {
    BuffSource {
        id: "qianyi_blade".into(),
        name: "千冶•刃".into(),
        category: Some("角色辅助".into()),
        atmosphere_cap: None,
        buffs: vec![
            buff(
                "qianyi_blade_furnace",
                "骸骨当炉，血肉即薪",
                "使敌方目标防御力降低30%，受到的伤害提高50%",
                vec![SkillTag::AllDamage],
                vec![
                    effect(BuffEffectType::DefReduction, 0.30),
                    effect(BuffEffectType::Vulnerability, 0.50),
                ],
                None,
                false,
            ),
            buff(
                "qianyi_blade_tempering",
                "万淬心",
                "我方目标造成的伤害提高50%",
                vec![SkillTag::AllDamage],
                vec![effect(BuffEffectType::DamageBonus, 0.50)],
                None,
                false,
            ),
            buff(
                "qianyi_blade_nihility_ult",
                "万淬心•虚无终结技",
                "若输出角色为虚无命途，我方目标造成的终结技伤害提高75%",
                vec![SkillTag::Ultimate],
                vec![effect(BuffEffectType::UltimateDamage, 0.75)],
                Some("仅当输出角色命途为虚无时生效"),
                true,
            ),
            buff(
                "qianyi_blade_e1",
                "我殁之前，我仍未成形（一命）",
                "敌方全体全属性抗性降低20%",
                vec![SkillTag::AllDamage],
                vec![effect(BuffEffectType::ResistanceReduction, 0.20)],
                None,
                false,
            ),
            buff(
                "qianyi_blade_e2",
                "心若死灰，而炉火未熄（二命）",
                "我方角色的终结技额外视为追加攻击；我方目标造成的追加攻击伤害提高75%",
                vec![SkillTag::FollowUp],
                vec![effect(BuffEffectType::FollowUpDamage, 0.75)],
                Some("终结技同时获得终结技与追加攻击效果"),
                true,
            ),
            buff(
                "qianyi_blade_e4",
                "锻打遗恨，后剑骨自成（四命）",
                "我方目标造成的伤害提高50%",
                vec![SkillTag::AllDamage],
                vec![effect(BuffEffectType::DamageBonus, 0.50)],
                None,
                false,
            ),
        ],
    }
}
