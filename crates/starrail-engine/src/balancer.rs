//! 词条配平算法
//!
//! 策略：优先满暴击率 → 剩余词条穷举/贪心最大化期望伤害
//! 打分函数通过闭包注入，允许外部用完整伤害管线做评分
use starrail_types::{
    panel::FinalPanel,
    results::{BalanceResult, SubstatAllocation},
    substat::{SubstatConfig, SubstatQuality, SubstatType, get_substat_value},
};

/// 词条配平输入
pub struct BalanceInput<'a> {
    /// 配平前的面板（已含所有 buff）
    pub base_panel: &'a FinalPanel,
    /// 词条配置
    pub config: &'a SubstatConfig,
}

/// 执行词条配平
/// scorer: 输入候选面板，输出期望伤害值（越大越好）
pub fn balance_substats(
    input: &BalanceInput,
    scorer: impl Fn(&FinalPanel) -> f64,
) -> BalanceResult {
    let base_panel = input.base_panel;
    let total_count = input.config.total_count as usize;
    let valid_types = &input.config.valid_types;
    let quality = input.config.quality;

    let mut allocations: Vec<(SubstatType, usize)> = Vec::new();
    let mut remaining = total_count;
    let mut details = String::new();

    // Step 1: 优先满暴击率
    if valid_types.contains(&SubstatType::CritRate) {
        let crit_rate_per_roll = get_substat_value(SubstatType::CritRate, quality) / 100.0;
        let current_crit = base_panel.crit_rate;

        if current_crit < 1.0 {
            let needed = 1.0 - current_crit;
            let rolls_needed = (needed / crit_rate_per_roll).ceil() as usize;
            let rolls_alloc = rolls_needed.min(remaining);

            if rolls_alloc > 0 {
                allocations.push((SubstatType::CritRate, rolls_alloc));
                remaining -= rolls_alloc;

                let after = (current_crit + rolls_alloc as f64 * crit_rate_per_roll) * 100.0;
                details.push_str(&format!(
                    "暴击率: {}→{:.1}% ({}条); ",
                    (current_crit * 100.0),
                    after.min(100.0),
                    rolls_alloc
                ));
            }
        }
    }

    // Step 2: 剩余词条用贪心/穷举
    let remaining_types: Vec<SubstatType> = valid_types
        .iter()
        .filter(|t| **t != SubstatType::CritRate)
        .copied()
        .collect();

    if !remaining_types.is_empty() && remaining > 0 {
        let best = find_optimal_allocation(
            base_panel,
            &allocations,
            &remaining_types,
            remaining,
            quality,
            total_count,
            &scorer,
        );

        for (st, count) in &best {
            if *count > 0 {
                allocations.push((*st, *count));
                remaining -= count;
            }
        }
    }

    // 构建输出
    let mut result_allocations: Vec<SubstatAllocation> = Vec::new();
    let mut final_panel = base_panel.clone();

    // 获取已有 crit_rate 词条数
    let current_crit_rate_from_alloc: usize = allocations
        .iter()
        .filter(|(st, _)| *st == SubstatType::CritRate)
        .map(|(_, c)| c)
        .sum();

    for (substat, count) in &allocations {
        if *count > 0 {
            let value_per_roll = get_substat_value(*substat, quality);
            let total_value = value_per_roll * *count as f64 / 100.0;
            result_allocations.push(SubstatAllocation {
                substat_type: *substat,
                count: *count as u32,
                value_per_roll,
                total_value,
            });

            // 应用词条到面板
            apply_substat_to_panel(
                &mut final_panel,
                *substat,
                total_value,
                base_panel,
                current_crit_rate_from_alloc,
                quality,
            );
        }
    }

    // 暴击率上限 100%
    final_panel.crit_rate = final_panel.crit_rate.min(1.0);

    BalanceResult {
        allocations: result_allocations,
        final_panel,
        remaining_substats: remaining as u32,
        details: details.trim_end_matches("; ").to_string(),
    }
}

/// 最优词条分配——穷举/贪心最大化闭包评分
fn find_optimal_allocation(
    base_panel: &FinalPanel,
    existing_alloc: &[(SubstatType, usize)],
    types: &[SubstatType],
    remaining: usize,
    quality: SubstatQuality,
    _total_count: usize,
    scorer: &impl Fn(&FinalPanel) -> f64,
) -> Vec<(SubstatType, usize)> {
    // 计算当前暴击率（含已分配的暴击词条）
    let crit_rate_per_roll = get_substat_value(SubstatType::CritRate, quality) / 100.0;
    let existing_crit_rolls: usize = existing_alloc
        .iter()
        .filter(|(st, _)| *st == SubstatType::CritRate)
        .map(|(_, c)| c)
        .sum();
    let current_crit_rate =
        (base_panel.crit_rate + existing_crit_rolls as f64 * crit_rate_per_roll).min(1.0);

    if types.len() == 1 {
        return vec![(types[0], remaining)];
    }

    if types.len() == 2 {
        // 穷举所有可能
        let mut best_score = 0.0f64;
        let mut best_vec = vec![(types[0], remaining), (types[1], 0)];

        let val_a = get_substat_value(types[0], quality) / 100.0;
        let val_b = get_substat_value(types[1], quality) / 100.0;

        for i in 0..=remaining {
            let j = remaining - i;
            let mut panel = base_panel.clone();
            panel.crit_rate = current_crit_rate;
            apply_substat_to_panel(
                &mut panel,
                types[0],
                val_a * i as f64,
                base_panel,
                existing_crit_rolls + i,
                quality,
            );
            apply_substat_to_panel(
                &mut panel,
                types[1],
                val_b * j as f64,
                base_panel,
                existing_crit_rolls + i,
                quality,
            );

            let score = scorer(&panel);
            if score > best_score {
                best_score = score;
                best_vec = vec![(types[0], i), (types[1], j)];
            }
        }
        best_vec
    } else {
        // 3+ 种类型：贪心算法
        let mut alloc = vec![0usize; types.len()];

        for _ in 0..remaining {
            let mut best_idx = 0;
            let mut best_marginal = f64::NEG_INFINITY;

            for (idx, &_t) in types.iter().enumerate() {
                let mut panel = base_panel.clone();
                panel.crit_rate = current_crit_rate;

                // 应用所有已有分配
                for (tidx, &t2) in types.iter().enumerate() {
                    let val = get_substat_value(t2, quality) / 100.0;
                    let cnt = if tidx == idx {
                        alloc[tidx] + 1
                    } else {
                        alloc[tidx]
                    };
                    if cnt > 0 {
                        apply_substat_to_panel(
                            &mut panel,
                            t2,
                            val * cnt as f64,
                            base_panel,
                            existing_crit_rolls + cnt,
                            quality,
                        );
                    }
                }

                let score = scorer(&panel);
                if score > best_marginal {
                    best_marginal = score;
                    best_idx = idx;
                }
            }

            alloc[best_idx] += 1;
        }

        types
            .iter()
            .enumerate()
            .map(|(i, &t)| (t, alloc[i]))
            .collect()
    }
}

/// 将单个子属性应用到面板
fn apply_substat_to_panel(
    panel: &mut FinalPanel,
    substat: SubstatType,
    value: f64,
    base_panel: &FinalPanel,
    _crit_rate_total: usize,
    _quality: SubstatQuality,
) {
    match substat {
        SubstatType::AtkPercent => panel.attack += base_panel.base_attack * value,
        SubstatType::CritRate => panel.crit_rate += value,
        SubstatType::CritDmg => panel.crit_dmg += value,
        SubstatType::HpPercent => panel.hp += base_panel.base_hp * value,
        SubstatType::DefPercent => panel.def += base_panel.base_def * value,
        SubstatType::Speed => panel.speed += value,
        SubstatType::BreakEffect => panel.break_effect += value,
        SubstatType::EffectHitRate => {} // 效果命中不影响伤害
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_test_panel() -> FinalPanel {
        let mut panel = FinalPanel::empty();
        panel.base_attack = 1270.0;
        panel.attack = 3000.0;
        panel.base_hp = 2000.0;
        panel.hp = 3000.0;
        panel.crit_rate = 0.50;
        panel.crit_dmg = 1.50;
        panel
    }

    #[test]
    fn test_balance_prioritizes_crit_rate() {
        let panel = make_test_panel();
        let config = SubstatConfig {
            total_count: 20,
            valid_types: vec![
                SubstatType::CritRate,
                SubstatType::CritDmg,
                SubstatType::AtkPercent,
            ],
            quality: SubstatQuality::Average,
            manual_allocation: None,
        };

        let scorer = |p: &FinalPanel| p.attack * (1.0 + p.crit_rate.min(1.0) * p.crit_dmg);

        let result = balance_substats(
            &BalanceInput {
                base_panel: &panel,
                config: &config,
            },
            scorer,
        );

        // 应该优先分配暴击率到 100%
        let crit_alloc = result
            .allocations
            .iter()
            .find(|a| a.substat_type == SubstatType::CritRate);
        assert!(crit_alloc.is_some(), "应分配暴击率词条");
        let crit_count = crit_alloc.unwrap().count;
        // 50% → 100%：需要 50/2.5 = 20 条，但总共只有 20 条
        // 全部用完到暴击率 → 刚好 20 条 = 100%
        assert!(crit_count > 0);
    }

    #[test]
    fn test_balance_with_simple_scorer() {
        let panel = make_test_panel();
        let config = SubstatConfig {
            total_count: 10,
            valid_types: vec![SubstatType::CritDmg, SubstatType::AtkPercent],
            quality: SubstatQuality::Average,
            manual_allocation: None,
        };

        let scorer = |p: &FinalPanel| p.attack * (1.0 + p.crit_rate.min(1.0) * p.crit_dmg);
        let result = balance_substats(
            &BalanceInput {
                base_panel: &panel,
                config: &config,
            },
            scorer,
        );

        assert_eq!(result.allocations.len(), 2);
        let total_alloc: u32 = result.allocations.iter().map(|a| a.count).sum();
        assert!(total_alloc <= 10);
    }
}
