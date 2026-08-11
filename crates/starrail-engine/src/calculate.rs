//! 完整伤害计算管线
//!
//! buff 收集 → 面板构建 → 技能/诗篇/奇袭伤害计算
//! 纯函数，不依赖 React 或 Store
use starrail_types::{
    buff::{BuffEntry, PoemConfig, PoemExtraHit},
    character::CharacterConfig,
    enemy::EnemyConfig,
    panel::{FinalPanel, SupportPanel},
    results::{CalculationResult, HitResult, SkillResult},
    skill::{HitEntry, SkillEntry},
    types::{BaseStatType, DamageType, ElementType, PathType, SkillTag},
};

use crate::buff_resolver::resolve_base_panel_buffs;
use crate::formula::{DamageCalcParams, calc_hit_damage, get_hit_breakdown};

/// calculate_all 的输入参数
pub struct CalculateAllParams<'a> {
    pub character: &'a CharacterConfig,
    pub base_panel: &'a FinalPanel,
    pub enemy_config: &'a EnemyConfig,
    pub active_buffs: &'a [BuffEntry],
    pub enabled_eidolon_ids: &'a [String],
    pub support_panels: &'a [SupportPanel],
    pub selected_poems: &'a [PoemConfig],
}

/// 完整伤害计算管线
pub fn calculate_all(params: &CalculateAllParams) -> CalculationResult {
    let character = params.character;
    let enemy = effective_enemy_config(params);
    let active_buffs = filter_buffs_for_character(params.active_buffs, character);

    // 1. 分离奇袭 buff
    let (non_nobility_buffs, nobility_active) = split_nobility_buffs(&active_buffs);

    // 2. 构建 buff 后面板
    let buffed_panel = resolve_base_panel_buffs(
        &non_nobility_buffs,
        params.base_panel,
        params.support_panels,
    );

    // 3. 过滤技能（按命座）
    let active_skills = filter_skills_by_eidolons(
        &character.skills,
        params.enabled_eidolon_ids,
        character.eidolons.as_deref(),
    );

    // 4. 计算技能伤害
    let follow_up_ultimates = active_buffs.iter().any(|buff| buff.id == "qianyi_blade_e2");
    let mut skill_results: Vec<SkillResult> = active_skills
        .iter()
        .map(|skill| {
            let skill_panel = panel_for_skill(&buffed_panel, skill.tag, follow_up_ultimates);
            calc_skill_damage(
                skill,
                &skill_panel,
                &enemy,
                character.element,
                character.level,
            )
        })
        .collect();

    // 辅助角色创造的连携技不属于输出角色技能列表，单独追加到结果中。
    let active_buff_ids: Vec<&str> = active_buffs.iter().map(|buff| buff.id.as_str()).collect();
    for extra_skill in starrail_data::extra_skills_for(character.id.as_str(), &active_buff_ids) {
        skill_results.push(calc_skill_damage(
            &extra_skill,
            &buffed_panel,
            &enemy,
            character.element,
            character.level,
        ));
    }

    // 5. 诗篇附加伤害
    for poem in params.selected_poems {
        let extras = poem.extra_hits();
        if !extras.is_empty() {
            for extra in &extras {
                let poem_result = calc_poem_extra_damage(
                    poem,
                    extra,
                    &buffed_panel,
                    &enemy,
                    character.element,
                    character.level,
                );
                skill_results.push(poem_result);
            }
        }
    }

    // 6. 奇袭（爵位）伤害
    if nobility_active
        && let Some(nobility_buff) = active_buffs.iter().find(|b| b.id == "keli_nobility")
    {
        let qixi_results = calc_qixi_damage(
            nobility_buff,
            &active_skills,
            &buffed_panel,
            &enemy,
            character.element,
            character.level,
            &active_buffs,
        );
        skill_results.extend(qixi_results);
    }

    CalculationResult {
        final_panel: buffed_panel,
        skill_results,
    }
}

/// 过滤只对特定输出角色或命途生效的辅助 Buff。
///
/// 数据文件中的条件描述保留给前端展示；这些有限的目标条件在计算入口统一执行，
/// 确保配平和最终伤害使用同一套生效规则。
pub fn filter_buffs_for_character(
    buffs: &[BuffEntry],
    character: &CharacterConfig,
) -> Vec<BuffEntry> {
    buffs
        .iter()
        .filter(|buff| match buff.id.as_str() {
            "tosaka_rin_combo" | "tosaka_rin_elegance" => character.id == "archer",
            "qianyi_blade_nihility_ult" => character.path == PathType::Nihility,
            _ => true,
        })
        .cloned()
        .collect()
}

/// Archer 二命在计算副本中降低量子抗性并添加量子弱点，不污染原始配置。
fn effective_enemy_config(params: &CalculateAllParams) -> EnemyConfig {
    let mut enemy = params.enemy_config.clone();
    if params.character.id == "archer"
        && params
            .enabled_eidolon_ids
            .iter()
            .any(|id| id == "archer_e2")
    {
        // “降低20%抗性”和“添加量子弱点”是两个独立效果；弱点不会把原抗性改为0。
        let quantum_resistance = enemy
            .resistances
            .get(&ElementType::Quantum)
            .copied()
            .unwrap_or(0.20);
        enemy
            .resistances
            .insert(ElementType::Quantum, quantum_resistance - 0.20);
        if !enemy.weaknesses.contains(&ElementType::Quantum) {
            enemy.weaknesses.push(ElementType::Quantum);
        }
    }
    enemy
}

/// 千冶•刃二命：终结技同时获得追加攻击的增伤乘区。
fn panel_for_skill(
    panel: &FinalPanel,
    skill_tag: SkillTag,
    follow_up_ultimates: bool,
) -> FinalPanel {
    let mut skill_panel = panel.clone();
    if follow_up_ultimates && skill_tag == SkillTag::Ultimate {
        let follow_up_bonus = skill_panel
            .skill_damage_bonus
            .get(&SkillTag::FollowUp)
            .copied()
            .unwrap_or(0.0);
        if follow_up_bonus != 0.0 {
            *skill_panel
                .skill_damage_bonus
                .entry(SkillTag::Ultimate)
                .or_insert(0.0) += follow_up_bonus;
        }
    }
    skill_panel
}

/// 将全 buff 列表拆分为非爵位 buff + 是否激活爵位
fn split_nobility_buffs(buffs: &[BuffEntry]) -> (Vec<BuffEntry>, bool) {
    let non_nobility: Vec<BuffEntry> = buffs
        .iter()
        .filter(|b| b.id != "keli_nobility")
        .cloned()
        .collect();
    let nobility_active = buffs.iter().any(|b| b.id == "keli_nobility");
    (non_nobility, nobility_active)
}

/// 根据已开启的命座，过滤技能变体——只保留最高等级变体
fn filter_skills_by_eidolons(
    skills: &[SkillEntry],
    enabled_eidolon_ids: &[String],
    eidolons: Option<&[starrail_types::character::Eidolon]>,
) -> Vec<SkillEntry> {
    let eidolon_ids = match eidolons {
        Some(e) => e,
        None => return skills.to_vec(),
    };
    if eidolon_ids.is_empty() {
        return skills.to_vec();
    }

    let enabled_set: std::collections::HashSet<&str> =
        enabled_eidolon_ids.iter().map(|s| s.as_str()).collect();

    // 计算命座前缀（如 "baiE_"）
    let prefix = eidolon_ids[0]
        .id
        .rfind('e')
        .map(|i| &eidolon_ids[0].id[..i])
        .unwrap_or("");

    // Step 1: 过滤——只保留当前命座开启的变体
    let filtered: Vec<&SkillEntry> = skills
        .iter()
        .filter(|skill| {
            let suffix = skill.id.strip_prefix(prefix).unwrap_or(&skill.id);
            // 检查是否为 eidolon variant（如 _e3, _e5）
            if let Some(e_pos) = suffix.rfind("_e") {
                let e_nums = &suffix[e_pos + 2..];
                e_nums.chars().all(|c| {
                    let eid = format!("{}e{}", prefix, c);
                    enabled_set.contains(eid.as_str())
                })
            } else {
                true // 非变体，总是保留
            }
        })
        .collect();

    // Step 2: 去重——每个 base skill 只保留最高命座变体
    let mut result: Vec<SkillEntry> = Vec::new();
    for skill in &filtered {
        let base = if let Some(e_pos) = skill.id.rfind("_e") {
            &skill.id[..e_pos]
        } else {
            &skill.id
        };

        let current_nums = extract_eidolon_sum(&skill.id);
        let higher_exists = filtered.iter().any(|s| {
            let s_base = if let Some(e_pos) = s.id.rfind("_e") {
                &s.id[..e_pos]
            } else {
                &s.id
            };
            s_base == base && extract_eidolon_sum(&s.id) > current_nums
        });

        if !higher_exists && !result.iter().any(|s| s.id == skill.id) {
            result.push((*skill).clone());
        }
    }

    result
}

fn extract_eidolon_sum(skill_id: &str) -> u32 {
    if let Some(e_pos) = skill_id.rfind("_e") {
        skill_id[e_pos + 2..]
            .chars()
            .filter_map(|c| c.to_digit(10))
            .sum()
    } else {
        0
    }
}

/// 计算单个技能的所有命中段伤害
fn calc_skill_damage(
    skill: &SkillEntry,
    panel: &FinalPanel,
    enemy: &EnemyConfig,
    element: starrail_types::types::ElementType,
    attacker_level: u32,
) -> SkillResult {
    let hit_results: Vec<HitResult> = skill
        .hits
        .iter()
        .map(|hit| {
            let params = DamageCalcParams {
                hit,
                panel,
                enemy,
                element,
                attacker_level,
                skill_tag: skill.tag,
            };
            let damage = calc_hit_damage(&params);
            let total_damage = damage * hit.target_count as f64;
            HitResult {
                hit_id: hit.id.clone(),
                label: hit.label.clone(),
                damage: (damage * 100.0).round() / 100.0,
                hits: hit.target_count,
                total_damage: (total_damage * 100.0).round() / 100.0,
                formula_breakdown: String::new(),
                multiplier_breakdown: Some(get_hit_breakdown(&params)),
            }
        })
        .collect();

    let total_damage: f64 = hit_results.iter().map(|h| h.total_damage).sum();

    SkillResult {
        skill_id: skill.id.clone(),
        skill_name: skill.name.clone(),
        total_damage: (total_damage * 100.0).round() / 100.0,
        hit_results,
    }
}

/// 计算诗篇附加伤害
fn calc_poem_extra_damage(
    poem: &PoemConfig,
    extra: &PoemExtraHit,
    panel: &FinalPanel,
    enemy: &EnemyConfig,
    element: starrail_types::types::ElementType,
    attacker_level: u32,
) -> SkillResult {
    let hit = HitEntry {
        id: "poem_extra".into(),
        label: format!("附加伤害×{}", extra.count),
        damage_type: DamageType::Direct,
        base_stat_type: BaseStatType::Attack,
        multiplier: extra.multiplier,
        target_type: starrail_types::skill::TargetType::Bounce,
        target_count: extra.count,
        final_multiplier: None,
        damage_bonus: None,
        delight_multiplier: None,
        joy_degree: None,
        laugh_points: None,
        good_show: None,
        zengxiao: None,
    };

    let params = DamageCalcParams {
        hit: &hit,
        panel,
        enemy,
        element,
        attacker_level,
        skill_tag: SkillTag::AllDamage,
    };

    let damage = calc_hit_damage(&params);
    let total = damage * extra.count as f64;

    SkillResult {
        skill_id: format!("poem_{}", poem.id),
        skill_name: format!("{}·附伤", poem.name),
        total_damage: (total * 100.0).round() / 100.0,
        hit_results: vec![HitResult {
            hit_id: format!("poem_extra_{}", poem.id),
            label: format!("附加伤害×{}", extra.count),
            damage: (damage * 100.0).round() / 100.0,
            hits: extra.count,
            total_damage: (total * 100.0).round() / 100.0,
            formula_breakdown: String::new(),
            multiplier_breakdown: Some(get_hit_breakdown(&params)),
        }],
    }
}

/// 计算奇袭（爵位）伤害
fn calc_qixi_damage(
    nobility_buff: &BuffEntry,
    active_skills: &[SkillEntry],
    buffed_panel: &FinalPanel,
    enemy: &EnemyConfig,
    element: starrail_types::types::ElementType,
    attacker_level: u32,
    all_buffs: &[BuffEntry],
) -> Vec<SkillResult> {
    // 奇袭面板 = buff后面板 + 爵位效果 + 可能有的 e1 战技防御无视
    let mut qixi_panel = buffed_panel.clone();
    for effect in &nobility_buff.effects {
        crate::panel::apply_effect_to_panel(
            &mut qixi_panel,
            effect.effect_type,
            effect.value,
            false,
        );
    }

    // 刻律德菈 e1：战技防御无视 20%（仅奇袭）
    if all_buffs.iter().any(|b| b.id == "keli_e1") {
        crate::panel::apply_effect_to_panel(
            &mut qixi_panel,
            starrail_types::types::BuffEffectType::SkillDefIgnore,
            0.20,
            false,
        );
    }

    let zhanji_skills: Vec<&SkillEntry> = active_skills
        .iter()
        .filter(|s| s.tag == SkillTag::Skill)
        .collect();

    zhanji_skills
        .iter()
        .map(|skill| {
            let mut result = calc_skill_damage(skill, &qixi_panel, enemy, element, attacker_level);
            result.skill_id = format!("qixi_{}", skill.id);
            result.skill_name = format!("奇袭·{}", skill.name);
            for h in &mut result.hit_results {
                h.hit_id = format!("qixi_{}", h.hit_id);
                h.label = format!("奇袭·{}", h.label);
            }
            result
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use starrail_types::{enemy::EnemyConfig, relic::RelicConfig, types::PathType};

    fn archer_base_panel(relic_config: &RelicConfig) -> FinalPanel {
        let character = starrail_data::archer();
        crate::panel::build_base_panel(&character, None, relic_config, &[], &[])
    }

    #[test]
    fn archer_e6_selects_four_arrow_preview_and_five_arrow_total() {
        let character = starrail_data::archer();
        let enabled = vec![
            "archer_e1".into(),
            "archer_e2".into(),
            "archer_e3".into(),
            "archer_e4".into(),
            "archer_e5".into(),
            "archer_e6".into(),
        ];
        let panel = archer_base_panel(&RelicConfig::default());
        let result = calculate_all(&CalculateAllParams {
            character: &character,
            base_panel: &panel,
            enemy_config: &EnemyConfig::default(),
            active_buffs: &[],
            enabled_eidolon_ids: &enabled,
            support_panels: &[],
            selected_poems: &[],
        });

        let skill_preview = result
            .skill_results
            .iter()
            .find(|skill| skill.skill_id == "archer_skill_e6")
            .expect("六命应保留四箭展示");
        assert_eq!(skill_preview.hit_results.len(), 4);
        assert_eq!(skill_preview.hit_results[3].label, "第4箭");

        let total = result
            .skill_results
            .iter()
            .find(|skill| skill.skill_id == "archer_skill_total_e6")
            .expect("六命应保留五箭总计");
        assert_eq!(total.hit_results.len(), 5);
        assert_eq!(total.hit_results[0].label, "第1箭");
        assert_eq!(total.hit_results[4].label, "第5箭");
        let first = total.hit_results[0].multiplier_breakdown.as_ref().unwrap();
        let fourth = total.hit_results[3].multiplier_breakdown.as_ref().unwrap();
        assert_eq!(first.multiplier_pct, 450.0);
        assert_eq!(fourth.multiplier_pct, 450.0);
        assert!((first.damage_bonus - 1.224).abs() < 1e-10);
        assert!((fourth.damage_bonus - 4.824).abs() < 1e-10);
        assert!((first.final_multiplier - 1.0).abs() < 1e-10);
    }

    #[test]
    fn tosaka_rin_combo_adds_an_archer_follow_up_result() {
        let character = starrail_data::archer();
        let source = starrail_data::tosaka_rin();
        let combo = source
            .buffs
            .iter()
            .find(|buff| buff.id == "tosaka_rin_combo")
            .cloned()
            .expect("远坂凛应包含自在远坂流");
        let panel = archer_base_panel(&RelicConfig::default());
        let result = calculate_all(&CalculateAllParams {
            character: &character,
            base_panel: &panel,
            enemy_config: &EnemyConfig::default(),
            active_buffs: &[combo],
            enabled_eidolon_ids: &[],
            support_panels: &[],
            selected_poems: &[],
        });

        assert!(
            result
                .skill_results
                .iter()
                .any(|skill| skill.skill_id == "tosaka_rin_combo_skill")
        );
    }

    #[test]
    fn skill_final_multiplier_is_applied_after_skill_formula() {
        let mut panel = FinalPanel::empty();
        panel.base_attack = 1000.0;
        panel.attack = 1000.0;
        panel.skill_final_multiplier.insert(SkillTag::Skill, 0.30);
        let hit = HitEntry {
            id: "skill".into(),
            label: "战技".into(),
            damage_type: DamageType::Direct,
            base_stat_type: BaseStatType::Attack,
            multiplier: 100.0,
            target_type: starrail_types::skill::TargetType::Single,
            target_count: 1,
            final_multiplier: None,
            damage_bonus: None,
            delight_multiplier: None,
            joy_degree: None,
            laugh_points: None,
            good_show: None,
            zengxiao: None,
        };
        let enemy = EnemyConfig::default();
        let mut base_panel = FinalPanel::empty();
        base_panel.base_attack = 1000.0;
        base_panel.attack = 1000.0;
        let base_params = DamageCalcParams {
            hit: &hit,
            panel: &base_panel,
            enemy: &enemy,
            element: ElementType::Quantum,
            attacker_level: 80,
            skill_tag: SkillTag::Skill,
        };
        let params = DamageCalcParams {
            hit: &hit,
            panel: &panel,
            enemy: &enemy,
            element: ElementType::Quantum,
            attacker_level: 80,
            skill_tag: SkillTag::Skill,
        };
        let base = crate::formula::calc_hit_damage(&base_params);
        let boosted = crate::formula::calc_hit_damage(&params);
        assert!((boosted / base - 1.30).abs() < 1e-10);
    }

    #[test]
    fn quantum_weakness_condition_does_not_change_original_resistance() {
        let character = starrail_data::archer();
        let relic_config = RelicConfig {
            four_piece_set: Some("genius_stars".into()),
            ..RelicConfig::default()
        };
        let panel = archer_base_panel(&relic_config);
        assert_eq!(panel.def_ignore, 0.10);
        assert_eq!(panel.conditional_def_ignore[&ElementType::Quantum], 0.10);

        let mut enemy = EnemyConfig::default();
        enemy.resistances.insert(ElementType::Quantum, 0.20);
        let enabled = vec!["archer_e2".into()];
        let result = calculate_all(&CalculateAllParams {
            character: &character,
            base_panel: &panel,
            enemy_config: &enemy,
            active_buffs: &[],
            enabled_eidolon_ids: &enabled,
            support_panels: &[],
            selected_poems: &[],
        });
        assert_eq!(enemy.resistances[&ElementType::Quantum], 0.20);
        assert!(
            result
                .final_panel
                .conditional_def_ignore
                .contains_key(&ElementType::Quantum)
        );
        let basic = result
            .skill_results
            .iter()
            .find(|skill| skill.skill_id == "archer_basic")
            .unwrap();
        assert_eq!(
            basic.hit_results[0]
                .multiplier_breakdown
                .as_ref()
                .unwrap()
                .resistance_multiplier,
            1.0
        );
    }

    #[test]
    fn nihility_only_buff_is_filtered_by_character_path() {
        let source = starrail_data::qianyi_blade();
        let buff = source
            .buffs
            .iter()
            .find(|buff| buff.id == "qianyi_blade_nihility_ult")
            .cloned()
            .unwrap();
        let archer = starrail_data::archer();
        assert!(filter_buffs_for_character(&[buff.clone()], &archer).is_empty());

        let mut nihility = archer.clone();
        nihility.path = PathType::Nihility;
        assert_eq!(filter_buffs_for_character(&[buff], &nihility).len(), 1);
    }
}
