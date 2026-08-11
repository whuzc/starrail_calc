//! 5种伤害类型公式 + compute_common_multipliers + calc_hit_damage
use starrail_types::{
    enemy::EnemyConfig,
    panel::FinalPanel,
    results::MultiplierBreakdown,
    skill::HitEntry,
    types::{DamageType, ElementType, SkillTag},
};

use crate::multipliers::{
    defense::calc_defense_multiplier_full,
    delight::{calc_joy_degree_multiplier, calc_laugh_point_multiplier, calc_zengxiao_multiplier},
    resistance::calc_resistance_multiplier_full,
    toughness::calc_toughness_multiplier,
};

// 等级系数表（80级 ≈ 7535）
const LEVEL_COEFFICIENT_80: f64 = 7535.0;

pub fn get_level_coefficient(level: u32) -> f64 {
    match level {
        80 => LEVEL_COEFFICIENT_80,
        _ => LEVEL_COEFFICIENT_80, // 目前只有80级
    }
}

/// 伤害计算参数
pub struct DamageCalcParams<'a> {
    pub hit: &'a HitEntry,
    pub panel: &'a FinalPanel,
    pub enemy: &'a EnemyConfig,
    pub element: ElementType,
    pub attacker_level: u32,
    pub skill_tag: SkillTag,
}

/// 各伤害类型共用的公共乘区
struct CommonMultipliers {
    defense_multiplier: f64,
    resistance_multiplier: f64,
    toughness_multiplier: f64,
    vulnerability_multiplier: f64,
    real_damage_multiplier: f64,
}

fn compute_common_multipliers(params: &DamageCalcParams) -> CommonMultipliers {
    let conditional_def_ignore: f64 = params
        .panel
        .conditional_def_ignore
        .iter()
        .filter(|(element, _)| params.enemy.weaknesses.contains(element))
        .map(|(_, value)| *value)
        .sum();
    let total_def_ignore = (params.panel.def_ignore
        + conditional_def_ignore
        + params
            .panel
            .skill_def_ignore
            .get(&params.skill_tag)
            .copied()
            .unwrap_or(0.0))
    .min(1.0);

    CommonMultipliers {
        defense_multiplier: calc_defense_multiplier_full(
            params.enemy.level,
            params.attacker_level,
            params.panel.def_reduction,
            total_def_ignore,
        ),
        resistance_multiplier: calc_resistance_multiplier_full(
            &params.enemy.resistances,
            params.element,
            params.panel.resist_penetration,
            params.panel.resistance_reduction,
        ),
        toughness_multiplier: calc_toughness_multiplier(params.enemy.toughness_state),
        vulnerability_multiplier: 1.0 + params.panel.vulnerability,
        real_damage_multiplier: 1.0 + params.panel.real_damage,
    }
}

/// 乘区展开明细
pub fn get_hit_breakdown(params: &DamageCalcParams) -> MultiplierBreakdown {
    let final_mul = params.hit.final_multiplier.unwrap_or(1.0)
        * (1.0
            + params
                .panel
                .skill_final_multiplier
                .get(&params.skill_tag)
                .copied()
                .unwrap_or(0.0));
    let total_crit_dmg = params.panel.crit_dmg
        + params
            .panel
            .skill_crit_dmg
            .get(&params.skill_tag)
            .copied()
            .unwrap_or(0.0);
    let cm = compute_common_multipliers(params);

    let mut breakdown = MultiplierBreakdown {
        base_attack: params.panel.attack,
        multiplier_pct: params.hit.multiplier,
        damage_bonus: 1.0
            + params.panel.damage_bonus
            + params
                .panel
                .skill_damage_bonus
                .get(&params.skill_tag)
                .copied()
                .unwrap_or(0.0)
            + params.hit.damage_bonus.unwrap_or(0.0),
        crit_rate: params.panel.crit_rate.min(1.0),
        crit_dmg: total_crit_dmg,
        defense_multiplier: cm.defense_multiplier,
        resistance_multiplier: cm.resistance_multiplier,
        toughness_multiplier: cm.toughness_multiplier,
        vulnerability_multiplier: cm.vulnerability_multiplier,
        real_damage_multiplier: cm.real_damage_multiplier,
        final_multiplier: final_mul,
        level_coefficient: None,
        break_effect: None,
        super_break_multiplier: None,
        delight_multiplier: None,
    };

    // 击破/超击破/欢愉特有字段
    match params.hit.damage_type {
        DamageType::Break | DamageType::SuperBreak => {
            breakdown.level_coefficient = Some(get_level_coefficient(params.attacker_level));
            breakdown.break_effect = Some(1.0 + params.panel.break_effect);
            if matches!(params.hit.damage_type, DamageType::SuperBreak) {
                breakdown.super_break_multiplier = Some(
                    params
                        .panel
                        .super_break_multiplier
                        .max(params.hit.multiplier / 100.0),
                );
            }
        }
        DamageType::Delight => {
            breakdown.level_coefficient = Some(get_level_coefficient(params.attacker_level));
            breakdown.delight_multiplier = Some(
                params
                    .panel
                    .delight_multiplier
                    .max(params.hit.delight_multiplier.unwrap_or(1.0)),
            );
        }
        _ => {}
    }

    breakdown
}

/// 计算单段伤害（主入口）
pub fn calc_hit_damage(params: &DamageCalcParams) -> f64 {
    let final_mul = params.hit.final_multiplier.unwrap_or(1.0)
        * (1.0
            + params
                .panel
                .skill_final_multiplier
                .get(&params.skill_tag)
                .copied()
                .unwrap_or(0.0));
    let base = match params.hit.damage_type {
        DamageType::Direct => calc_direct_damage(params),
        DamageType::Dot => calc_dot_damage(params),
        DamageType::Break => calc_break_damage(params),
        DamageType::SuperBreak => calc_super_break_damage(params),
        DamageType::Delight => calc_delight_damage(params),
    };
    base * final_mul
}

// ====== 直伤 ======
// 直伤 = 基础攻击 × 技能倍率 × (1+增伤) × (1+暴击率×暴击伤害) × 防御区 × 抗性区 × 韧性区 × (1+易伤) × (1+真实伤害)

fn calc_direct_damage(params: &DamageCalcParams) -> f64 {
    let base_attack = params.panel.attack;
    let multiplier = params.hit.multiplier / 100.0;
    let damage_bonus = 1.0
        + params.panel.damage_bonus
        + params
            .panel
            .skill_damage_bonus
            .get(&params.skill_tag)
            .copied()
            .unwrap_or(0.0)
        + params.hit.damage_bonus.unwrap_or(0.0);
    let total_crit_dmg = params.panel.crit_dmg
        + params
            .panel
            .skill_crit_dmg
            .get(&params.skill_tag)
            .copied()
            .unwrap_or(0.0);
    let crit_multiplier = 1.0 + params.panel.crit_rate.min(1.0) * total_crit_dmg;
    let cm = compute_common_multipliers(params);

    base_attack
        * multiplier
        * damage_bonus
        * crit_multiplier
        * cm.defense_multiplier
        * cm.resistance_multiplier
        * cm.toughness_multiplier
        * cm.vulnerability_multiplier
        * cm.real_damage_multiplier
}

// ====== 持续伤害 ======
// DoT = 基础攻击 × DoT倍率 × (1+增伤) × 抗性区 × (1+易伤) × (1+真实伤害)

fn calc_dot_damage(params: &DamageCalcParams) -> f64 {
    let damage_bonus = 1.0
        + params.panel.damage_bonus
        + params
            .panel
            .skill_damage_bonus
            .get(&params.skill_tag)
            .copied()
            .unwrap_or(0.0)
        + params.hit.damage_bonus.unwrap_or(0.0);
    let cm = compute_common_multipliers(params);

    params.panel.attack
        * (params.hit.multiplier / 100.0)
        * damage_bonus
        * cm.resistance_multiplier
        * cm.vulnerability_multiplier
        * cm.real_damage_multiplier
}

// ====== 击破伤害 ======
// 击破 = 等级系数 × 击破倍率 × (1+击破特攻) × 抗性区 × 韧性区 × (1+易伤) × (1+真实伤害)

fn calc_break_damage(params: &DamageCalcParams) -> f64 {
    let cm = compute_common_multipliers(params);

    get_level_coefficient(params.attacker_level)
        * (params.hit.multiplier / 100.0)
        * (1.0 + params.panel.break_effect)
        * cm.resistance_multiplier
        * cm.toughness_multiplier
        * cm.vulnerability_multiplier
        * cm.real_damage_multiplier
}

// ====== 超击破 ======
// 超击破 = 等级系数 × 超击破倍率 × (1+击破特攻) × 抗性区 × 韧性区 × (1+易伤) × (1+真实伤害)

fn calc_super_break_damage(params: &DamageCalcParams) -> f64 {
    let cm = compute_common_multipliers(params);
    let super_break_mul = params
        .panel
        .super_break_multiplier
        .max(params.hit.multiplier / 100.0);

    get_level_coefficient(params.attacker_level)
        * super_break_mul
        * (1.0 + params.panel.break_effect)
        * cm.resistance_multiplier
        * cm.toughness_multiplier
        * cm.vulnerability_multiplier
        * cm.real_damage_multiplier
}

// ====== 欢愉伤害 ======
// 欢愉伤害 = 等级系数 × 欢愉倍率 × (1+欢愉度) × (1+增笑) × 笑点乘区 × 双爆区 × 防御区 × 抗性区 × 韧性区 × (1+真实伤害)

fn calc_delight_damage(params: &DamageCalcParams) -> f64 {
    let cm = compute_common_multipliers(params);
    let delight_multiplier = params
        .panel
        .delight_multiplier
        .max(params.hit.delight_multiplier.unwrap_or(1.0));
    let joy_degree = params
        .panel
        .joy_degree
        .max(params.hit.joy_degree.unwrap_or(0.0));
    let zengxiao = params
        .panel
        .zengxiao
        .max(params.hit.zengxiao.unwrap_or(0.0));
    let laugh_points = params
        .panel
        .laugh_points
        .max(params.hit.laugh_points.unwrap_or(0.0));

    get_level_coefficient(params.attacker_level)
        * delight_multiplier
        * calc_joy_degree_multiplier(joy_degree)
        * calc_zengxiao_multiplier(zengxiao)
        * calc_laugh_point_multiplier(laugh_points)
        * (1.0 + params.panel.crit_rate.min(1.0) * params.panel.crit_dmg)
        * cm.defense_multiplier
        * cm.resistance_multiplier
        * cm.toughness_multiplier
        * cm.real_damage_multiplier
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use std::collections::BTreeMap;

    fn make_test_panel() -> FinalPanel {
        let mut panel = FinalPanel::empty();
        panel.base_attack = 1000.0;
        panel.attack = 3000.0;
        panel.crit_rate = 0.8;
        panel.crit_dmg = 1.5;
        panel.damage_bonus = 0.5;
        panel
    }

    fn make_test_enemy() -> EnemyConfig {
        EnemyConfig {
            level: 90,
            weaknesses: vec![],
            resistances: BTreeMap::new(),
            toughness_state: starrail_types::enemy::ToughnessState::Intact,
        }
    }

    fn make_test_hit(damage_type: DamageType, multiplier: f64) -> HitEntry {
        HitEntry {
            id: "test".into(),
            label: "测试".into(),
            damage_type,
            base_stat_type: starrail_types::types::BaseStatType::Attack,
            multiplier,
            target_type: starrail_types::skill::TargetType::Single,
            target_count: 1,
            final_multiplier: None,
            damage_bonus: None,
            delight_multiplier: None,
            joy_degree: None,
            laugh_points: None,
            good_show: None,
            zengxiao: None,
        }
    }

    fn calculate(hit: &HitEntry, panel: &FinalPanel, skill_tag: SkillTag) -> f64 {
        let enemy = make_test_enemy();
        let params = DamageCalcParams {
            hit,
            panel,
            enemy: &enemy,
            element: ElementType::Fire,
            attacker_level: 80,
            skill_tag,
        };
        calc_hit_damage(&params)
    }

    #[test]
    fn test_direct_damage_matches_typescript_baseline() {
        let panel = make_test_panel();
        let hit = make_test_hit(DamageType::Direct, 100.0);
        let damage = calculate(&hit, &panel, SkillTag::Skill);
        let expected = 3000.0 * 1.0 * 1.5 * 2.2 * (1000.0 / 2100.0) * 0.8 * 0.9;
        assert_abs_diff_eq!(damage, expected, epsilon = 0.1);
    }

    #[test]
    fn test_final_multiplier_is_independent() {
        let panel = make_test_panel();
        let base_hit = make_test_hit(DamageType::Direct, 100.0);
        let mut boosted_hit = make_test_hit(DamageType::Direct, 100.0);
        boosted_hit.final_multiplier = Some(1.1);

        let base = calculate(&base_hit, &panel, SkillTag::Skill);
        let boosted = calculate(&boosted_hit, &panel, SkillTag::Skill);
        assert_abs_diff_eq!(boosted, base * 1.1, epsilon = 0.1);
    }

    #[test]
    fn test_hit_damage_bonus_is_added_to_damage_bonus_zone() {
        let panel = make_test_panel();
        let base_hit = make_test_hit(DamageType::Direct, 100.0);
        let mut boosted_hit = make_test_hit(DamageType::Direct, 100.0);
        boosted_hit.damage_bonus = Some(1.0);

        let base = calculate(&base_hit, &panel, SkillTag::Skill);
        let boosted = calculate(&boosted_hit, &panel, SkillTag::Skill);
        assert_abs_diff_eq!(boosted, base * (2.5 / 1.5), epsilon = 0.1);

        let enemy = make_test_enemy();
        let breakdown = get_hit_breakdown(&DamageCalcParams {
            hit: &boosted_hit,
            panel: &panel,
            enemy: &enemy,
            element: ElementType::Fire,
            attacker_level: 80,
            skill_tag: SkillTag::Skill,
        });
        assert_abs_diff_eq!(breakdown.damage_bonus, 2.5, epsilon = 1e-10);
        assert_abs_diff_eq!(breakdown.final_multiplier, 1.0, epsilon = 1e-10);
    }

    #[test]
    fn test_skill_damage_bonus_matches_typescript_baseline() {
        let base_panel = make_test_panel();
        let mut panel = make_test_panel();
        panel.skill_damage_bonus.insert(SkillTag::Skill, 0.3);
        let hit = make_test_hit(DamageType::Direct, 100.0);

        let base = calculate(&hit, &base_panel, SkillTag::Skill);
        let boosted = calculate(&hit, &panel, SkillTag::Skill);
        assert_abs_diff_eq!(boosted, base * (1.8 / 1.5), epsilon = 0.1);
    }

    #[test]
    fn test_full_crit_matches_typescript_baseline() {
        let base_panel = make_test_panel();
        let mut panel = make_test_panel();
        panel.crit_rate = 1.0;
        panel.crit_dmg = 2.0;
        let hit = make_test_hit(DamageType::Direct, 100.0);

        let base = calculate(&hit, &base_panel, SkillTag::Skill);
        let boosted = calculate(&hit, &panel, SkillTag::Skill);
        assert_abs_diff_eq!(boosted, base * (3.0 / 2.2), epsilon = 0.1);
    }

    #[test]
    fn test_dot_matches_typescript_baseline() {
        let panel = make_test_panel();
        let hit = make_test_hit(DamageType::Dot, 50.0);
        let damage = calculate(&hit, &panel, SkillTag::Talent);
        let expected = 3000.0 * 0.5 * 1.5 * 0.8;
        assert_abs_diff_eq!(damage, expected, epsilon = 0.1);
    }

    #[test]
    fn test_break_damage_matches_typescript_baseline() {
        let mut panel = make_test_panel();
        panel.break_effect = 0.5;
        let hit = make_test_hit(DamageType::Break, 100.0);
        let damage = calculate(&hit, &panel, SkillTag::Talent);
        let expected = 7535.0 * 1.0 * 1.5 * 0.8 * 0.9;
        assert_abs_diff_eq!(damage, expected, epsilon = 0.1);
    }

    #[test]
    fn test_super_break_matches_typescript_baseline() {
        let mut panel = make_test_panel();
        panel.break_effect = 0.6;
        panel.super_break_multiplier = 1.5;
        let hit = make_test_hit(DamageType::SuperBreak, 100.0);
        let damage = calculate(&hit, &panel, SkillTag::Talent);
        let expected = 7535.0 * 1.5 * 1.6 * 0.8 * 0.9;
        assert_abs_diff_eq!(damage, expected, epsilon = 0.1);
    }

    #[test]
    fn test_breakdown_matches_typescript_baseline() {
        let panel = make_test_panel();
        let enemy = make_test_enemy();
        let hit = make_test_hit(DamageType::Direct, 100.0);
        let params = DamageCalcParams {
            hit: &hit,
            panel: &panel,
            enemy: &enemy,
            element: ElementType::Fire,
            attacker_level: 80,
            skill_tag: SkillTag::Skill,
        };

        let breakdown = get_hit_breakdown(&params);
        assert_abs_diff_eq!(breakdown.base_attack, 3000.0, epsilon = 1e-10);
        assert_abs_diff_eq!(breakdown.multiplier_pct, 100.0, epsilon = 1e-10);
        assert_abs_diff_eq!(breakdown.damage_bonus, 1.5, epsilon = 1e-10);
        assert_abs_diff_eq!(breakdown.crit_rate, 0.8, epsilon = 1e-10);
        assert_abs_diff_eq!(breakdown.crit_dmg, 1.5, epsilon = 1e-10);
        assert_abs_diff_eq!(
            breakdown.defense_multiplier,
            1000.0 / 2100.0,
            epsilon = 1e-10
        );
        assert_abs_diff_eq!(breakdown.resistance_multiplier, 0.8, epsilon = 1e-10);
        assert_abs_diff_eq!(breakdown.toughness_multiplier, 0.9, epsilon = 1e-10);
    }
}
