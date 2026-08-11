/// 面板构建管线
///
/// apply_effect_to_panel: BuffEffectType → FinalPanel 字段映射（唯一权威来源）
/// create_empty_panel: 创建空白面板（默认 5%暴击/50%爆伤）
/// build_base_panel: 白值→遗器→光锥→自buff→命座→诗篇 管线
use starrail_types::{
    buff::BuffEffect,
    character::{CharacterConfig, LightConeConfig},
    panel::FinalPanel,
    relic::RelicConfig,
    types::{BuffEffectType, SkillTag},
};

/// 将单个 Buff 效果应用到面板（唯一映射源）
/// @param force_flat 百分比类效果按固定值加算（用于 sourceBased 场景）
pub fn apply_effect_to_panel(
    panel: &mut FinalPanel,
    effect_type: BuffEffectType,
    value: f64,
    force_flat: bool,
) {
    match effect_type {
        BuffEffectType::AttackPercent => {
            if force_flat {
                panel.attack += value;
            } else {
                panel.attack += panel.base_attack * value;
            }
        }
        BuffEffectType::AttackFlat => panel.attack += value,
        BuffEffectType::HpFlat => panel.hp += value,
        BuffEffectType::HpPercent => {
            if force_flat {
                panel.hp += value;
            } else {
                panel.hp += panel.base_hp * value;
            }
        }
        BuffEffectType::DefPercent => {
            panel.def += panel.base_def * value;
        }
        BuffEffectType::CritRate => panel.crit_rate += value,
        BuffEffectType::CritDmg => panel.crit_dmg += value,
        BuffEffectType::Speed => panel.speed += value,
        BuffEffectType::DamageBonus => panel.damage_bonus += value,
        BuffEffectType::SkillDamage => {
            *panel
                .skill_damage_bonus
                .entry(SkillTag::Skill)
                .or_insert(0.0) += value;
        }
        BuffEffectType::UltimateDamage => {
            *panel
                .skill_damage_bonus
                .entry(SkillTag::Ultimate)
                .or_insert(0.0) += value;
        }
        BuffEffectType::FollowUpDamage => {
            *panel
                .skill_damage_bonus
                .entry(SkillTag::FollowUp)
                .or_insert(0.0) += value;
        }
        BuffEffectType::BasicDamage => {
            *panel
                .skill_damage_bonus
                .entry(SkillTag::Basic)
                .or_insert(0.0) += value;
        }
        BuffEffectType::ResistPenetration => panel.resist_penetration += value,
        BuffEffectType::ResistanceReduction => panel.resistance_reduction += value,
        BuffEffectType::DefReduction => {
            panel.def_reduction = (panel.def_reduction + value).min(1.0)
        }
        BuffEffectType::DefIgnore => panel.def_ignore = (panel.def_ignore + value).min(1.0),
        BuffEffectType::SkillCritDmg => {
            *panel.skill_crit_dmg.entry(SkillTag::Skill).or_insert(0.0) += value;
        }
        BuffEffectType::SkillDefIgnore => {
            *panel.skill_def_ignore.entry(SkillTag::Skill).or_insert(0.0) += value;
        }
        BuffEffectType::SkillFinalMultiplier => {
            *panel
                .skill_final_multiplier
                .entry(SkillTag::Skill)
                .or_insert(0.0) += value;
        }
        BuffEffectType::Vulnerability => panel.vulnerability += value,
        BuffEffectType::RealDamage => panel.real_damage += value,
        BuffEffectType::BreakEffect => panel.break_effect += value,
        BuffEffectType::SuperBreakMultiplier => panel.super_break_multiplier += value,
        BuffEffectType::LaughPoints => panel.laugh_points += value,
        BuffEffectType::GoodShow => panel.good_show += value,
    }
}

/// 应用多个 BuffEffect（便捷函数）
pub fn apply_effects_to_panel(panel: &mut FinalPanel, effects: &[BuffEffect], force_flat: bool) {
    for effect in effects {
        apply_effect_to_panel(panel, effect.effect_type, effect.value, force_flat);
    }
}

/// 统一面板构建管线：白值 → 遗器 → 光锥 → 自buff → 命座 → 诗篇
pub fn build_base_panel(
    character: &CharacterConfig,
    light_cone: Option<&LightConeConfig>,
    relic_config: &RelicConfig,
    enabled_eidolon_ids: &[String],
    selected_poem_effects: &[BuffEffect],
) -> FinalPanel {
    let base_atk =
        character.base_stats.base_attack + light_cone.map(|lc| lc.base_attack).unwrap_or(0.0);
    let base_hp = character.base_stats.base_hp + light_cone.map(|lc| lc.base_hp).unwrap_or(0.0);
    let base_def = character.base_stats.base_def + light_cone.map(|lc| lc.base_def).unwrap_or(0.0);
    let base_spd = character.base_stats.base_speed;

    let mut panel = FinalPanel::empty();
    panel.base_attack = base_atk;
    panel.base_hp = base_hp;
    panel.base_def = base_def;
    panel.base_speed = base_spd;
    panel.attack = base_atk;
    panel.hp = base_hp;
    panel.def = base_def;
    panel.speed = base_spd;
    panel.crit_rate = character.base_stats.base_crit_rate;
    panel.crit_dmg = character.base_stats.base_crit_dmg;
    panel.energy_cap = character.base_stats.energy_cap;

    // 遗器固定主词条（头=HP+705，手=ATK+352）
    apply_effect_to_panel(&mut panel, BuffEffectType::HpFlat, 705.0, false);
    apply_effect_to_panel(&mut panel, BuffEffectType::AttackFlat, 352.0, false);

    // 遗器可选主词条
    for main_stat in relic_config.main_stats.values() {
        if let Some(effect_type) = main_stat_to_effect_type(main_stat.stat_type) {
            apply_effect_to_panel(&mut panel, effect_type, main_stat.value, false);
        }
    }

    // 遗器套装效果
    // 四件套同时获得 2 件套与 4 件套效果，额外二件套只获得 2 件套效果。
    if let Some(set_id) = relic_config.four_piece_set.as_deref()
        && let Some(set) = starrail_data::get_relic_set(set_id)
    {
        if let Some(effect) = &set.two_piece {
            apply_effect_to_panel(&mut panel, effect.effect_type, effect.value, false);
        }
        if let Some(effects) = &set.four_piece {
            for effect in effects {
                apply_effect_to_panel(&mut panel, effect.effect_type, effect.value, false);
            }
        }
        if let Some(conditional_effects) = &set.conditional_four_piece {
            for conditional in conditional_effects {
                if conditional.effect.effect_type == BuffEffectType::DefIgnore
                    && let starrail_types::character::RelicCondition::TargetHasWeakness(element) =
                        &conditional.condition
                {
                    *panel.conditional_def_ignore.entry(*element).or_insert(0.0) +=
                        conditional.effect.value;
                }
            }
        }
    }
    if let Some(set_id) = relic_config.two_piece_set.as_deref()
        && let Some(set) = starrail_data::get_relic_set(set_id)
        && let Some(effect) = &set.two_piece
    {
        apply_effect_to_panel(&mut panel, effect.effect_type, effect.value, false);
    }

    // 光锥效果
    if let Some(lc) = light_cone {
        apply_effects_to_panel(&mut panel, &lc.effects, false);
    }

    // 角色自buff
    apply_effects_to_panel(&mut panel, &character.self_buffs, false);

    // 命座效果
    if let Some(eidolons) = &character.eidolons {
        for eidolon in eidolons {
            if enabled_eidolon_ids.contains(&eidolon.id) {
                apply_effects_to_panel(&mut panel, &eidolon.effects, false);
            }
        }
    }

    // 诗篇效果
    apply_effects_to_panel(&mut panel, selected_poem_effects, false);

    panel
}

// MainStatType → BuffEffectType 映射（用于遗器主词条）
fn main_stat_to_effect_type(mt: starrail_types::types::MainStatType) -> Option<BuffEffectType> {
    match mt {
        starrail_types::types::MainStatType::HpFlat => Some(BuffEffectType::HpFlat),
        starrail_types::types::MainStatType::AtkFlat => Some(BuffEffectType::AttackFlat),
        starrail_types::types::MainStatType::HpPercent => Some(BuffEffectType::HpPercent),
        starrail_types::types::MainStatType::AtkPercent => Some(BuffEffectType::AttackPercent),
        starrail_types::types::MainStatType::DefPercent => Some(BuffEffectType::DefPercent),
        starrail_types::types::MainStatType::CritRate => Some(BuffEffectType::CritRate),
        starrail_types::types::MainStatType::CritDmg => Some(BuffEffectType::CritDmg),
        starrail_types::types::MainStatType::Speed => Some(BuffEffectType::Speed),
        starrail_types::types::MainStatType::DamageBonus => Some(BuffEffectType::DamageBonus),
        starrail_types::types::MainStatType::BreakEffect => Some(BuffEffectType::BreakEffect),
        starrail_types::types::MainStatType::EnergyRegen
        | starrail_types::types::MainStatType::HealingBonus => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;

    #[test]
    fn test_empty_panel_defaults() {
        let panel = FinalPanel::empty();
        assert_abs_diff_eq!(panel.crit_rate, 0.05, epsilon = 1e-10);
        assert_abs_diff_eq!(panel.crit_dmg, 0.50, epsilon = 1e-10);
        assert_abs_diff_eq!(panel.attack, 0.0, epsilon = 1e-10);
    }

    #[test]
    fn test_apply_attack_percent() {
        let mut panel = FinalPanel::empty();
        panel.base_attack = 1000.0;
        panel.attack = 1000.0;
        apply_effect_to_panel(&mut panel, BuffEffectType::AttackPercent, 0.50, false);
        // 1000 + 1000*0.50 = 1500
        assert_abs_diff_eq!(panel.attack, 1500.0, epsilon = 1e-10);
    }

    #[test]
    fn test_apply_attack_percent_force_flat() {
        let mut panel = FinalPanel::empty();
        panel.base_attack = 1000.0;
        panel.attack = 1000.0;
        // force_flat: 直接加绝对值，不乘白值
        apply_effect_to_panel(&mut panel, BuffEffectType::AttackPercent, 720.0, true);
        // 1000 + 720 = 1720
        assert_abs_diff_eq!(panel.attack, 1720.0, epsilon = 1e-10);
    }

    #[test]
    fn test_apply_crit_rate() {
        let mut panel = FinalPanel::empty();
        apply_effect_to_panel(&mut panel, BuffEffectType::CritRate, 0.12, false);
        assert_abs_diff_eq!(panel.crit_rate, 0.17, epsilon = 1e-10); // 5% base + 12%
    }

    #[test]
    fn test_apply_skill_crit_dmg() {
        let mut panel = FinalPanel::empty();
        apply_effect_to_panel(&mut panel, BuffEffectType::SkillCritDmg, 0.72, false);
        assert_abs_diff_eq!(
            panel.skill_crit_dmg[&SkillTag::Skill],
            0.72,
            epsilon = 1e-10
        );
    }

    #[test]
    fn test_def_reduction_clamped() {
        let mut panel = FinalPanel::empty();
        apply_effect_to_panel(&mut panel, BuffEffectType::DefReduction, 0.8, false);
        apply_effect_to_panel(&mut panel, BuffEffectType::DefReduction, 0.5, false);
        assert_abs_diff_eq!(panel.def_reduction, 1.0, epsilon = 1e-10);
    }

    #[test]
    fn test_build_base_panel_applies_relic_set_effects() {
        let character = starrail_data::bai_e();
        let relic_config = RelicConfig {
            main_stats: Default::default(),
            four_piece_set: Some("sea_captain".into()),
            two_piece_set: Some("fairy_paradise".into()),
        };

        let panel = build_base_panel(&character, None, &relic_config, &[], &[]);

        assert_abs_diff_eq!(panel.crit_dmg, 0.50 + 0.30 + 0.373 + 0.16, epsilon = 1e-10);
        assert_abs_diff_eq!(panel.damage_bonus, 0.36, epsilon = 1e-10);
        assert_abs_diff_eq!(
            panel.attack,
            character.base_stats.base_attack
                + 352.0
                + character.base_stats.base_attack * (0.50 + 0.80 + 0.48),
            epsilon = 1e-10
        );
    }
}
