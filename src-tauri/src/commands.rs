//! Tauri commands bridging the engine crates to the frontend.
//!
//! Three commands:
//! - `get_all_data` — full game data index, called once on app load.
//! - `calculate_damage` — full damage pipeline for a given configuration.
//! - `balance_substats` — substat optimisation given a configuration and scorer.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use starrail_types::{
    buff::{BuffEffect, BuffEntry, BuffSource, PoemConfig},
    character::{CharacterConfig, LightConeConfig, RelicSetConfig},
    enemy::EnemyConfig,
    panel::{FinalPanel, SupportPanel},
    relic::{MainStatOption, RelicConfig},
    results::{BalanceResult, CalculationResult},
    substat::SubstatConfig,
    types::BuffEffectType,
};

// ============================================================
// DataIndex — returned once on app load
// ============================================================

/// Combined game data index sent to the frontend on startup.
#[derive(Serialize)]
pub struct DataIndex {
    pub characters: Vec<CharacterConfig>,
    pub light_cones: Vec<LightConeConfig>,
    pub relic_sets: Vec<RelicSetConfig>,
    pub buff_sources: Vec<BuffSource>,
    pub buff_relics: Vec<BuffSource>,
    pub poems: Vec<PoemConfig>,
    pub golden_elders: Vec<String>,
    /// Main stat options keyed by RelicSlot Display string (头/手/身体/鞋/球/绳).
    pub main_stat_options: BTreeMap<String, Vec<MainStatOption>>,
    /// Fixed main stats for Head (HP) and Hands (ATK) slots.
    pub fixed_main_stats: BTreeMap<String, MainStatOption>,
}

/// Load all static game data once.
#[tauri::command]
pub fn get_all_data() -> Result<DataIndex, String> {
    let characters = starrail_data::all_characters();
    let light_cones = starrail_data::all_light_cones();
    let relic_sets = starrail_data::all_relic_sets();
    let buff_sources = starrail_data::all_buff_sources();
    let buff_relics = starrail_data::all_buff_relics();
    let poems = starrail_data::all_poems();

    let golden_elders: Vec<String> = starrail_data::GOLDEN_ELDERS
        .iter()
        .map(|s| s.to_string())
        .collect();

    let main_stat_options: BTreeMap<String, Vec<MainStatOption>> =
        starrail_data::relics_main_stat_options()
            .into_iter()
            .map(|(slot, opts)| (slot.to_string(), opts))
            .collect();

    let fixed_main_stats: BTreeMap<String, MainStatOption> =
        starrail_data::relics_fixed_main_stats()
            .into_iter()
            .map(|(slot, stat)| (slot.to_string(), stat))
            .collect();

    Ok(DataIndex {
        characters,
        light_cones,
        relic_sets,
        buff_sources,
        buff_relics,
        poems,
        golden_elders,
        main_stat_options,
        fixed_main_stats,
    })
}

// ============================================================
// CalculateParams — frontend sends this to calculate_damage
// ============================================================

/// Input parameters for the full damage calculation.
#[derive(Deserialize)]
pub struct CalculateParams {
    pub character_id: String,
    /// The panel returned by `balance_substats`.
    pub balanced_panel: FinalPanel,
    /// IDs of individually enabled buff entries.
    pub enabled_buff_ids: Vec<String>,
    /// IDs of enabled buff sources (character/light-cone/relic sources).
    pub enabled_buff_source_ids: Vec<String>,
    pub enabled_eidolon_ids: Vec<String>,
    /// Stack counts keyed by `lc_<sourceId>` or `relic_<sourceId>`.
    pub buff_stacks: HashMap<String, u32>,
    /// Selected poem IDs.
    pub selected_poems: Vec<String>,
    pub enemy_config: EnemyConfig,
    pub support_panels: Vec<SupportPanel>,
}

// ============================================================
// BalanceParams — frontend sends this to balance_substats
// ============================================================

/// Input parameters for substat optimisation.
#[derive(Deserialize)]
pub struct BalanceParams {
    pub character_id: String,
    pub light_cone_id: Option<String>,
    pub relic_config: RelicConfig,
    pub substat_config: SubstatConfig,
    pub enabled_buff_ids: Vec<String>,
    pub enabled_buff_source_ids: Vec<String>,
    pub enabled_eidolon_ids: Vec<String>,
    pub buff_stacks: HashMap<String, u32>,
    pub selected_poems: Vec<String>,
    pub enemy_config: EnemyConfig,
    pub support_panels: Vec<SupportPanel>,
}

// ============================================================
// calculate_damage
// ============================================================

/// Execute the full damage calculation pipeline and return results.
#[tauri::command]
pub fn calculate_damage(params: CalculateParams) -> Result<CalculationResult, String> {
    // --- 1. Look up character ---
    let character =
        starrail_data::find_character(&params.character_id).map_err(|e| e.to_string())?;

    // --- 2. Collect active buff entries from enabled sources ---
    let mut active_buffs = collect_active_buffs(
        &params.enabled_buff_source_ids,
        &params.enabled_buff_ids,
        &params.buff_stacks,
    )?;

    // 配平时辅助 buff 的暴击率已提前并入 balanced_panel（见 balance_substats），
    // 此处剥离 CritRate 效果，避免在已含并入暴击的面板上二次叠加。
    strip_crit_rate_effects(&mut active_buffs);

    // --- 3. Look up PoemConfig objects for extra hits ---
    let selected_poem_configs: Vec<PoemConfig> = params
        .selected_poems
        .iter()
        .filter_map(|pid| starrail_data::get_poem(pid))
        .cloned()
        .collect();

    // --- 4. Execute calculation engine ---
    let calc_params = starrail_engine::CalculateAllParams {
        character,
        base_panel: &params.balanced_panel,
        enemy_config: &params.enemy_config,
        active_buffs: &active_buffs,
        enabled_eidolon_ids: &params.enabled_eidolon_ids,
        support_panels: &params.support_panels,
        selected_poems: &selected_poem_configs,
    };

    let result = starrail_engine::calculate_all(&calc_params);
    Ok(result)
}

// ============================================================
// balance_substats
// ============================================================

/// Run substat optimisation for a given configuration.
///
/// Builds the fully-buffed panel first, then uses the built-in
/// simple scorer (ATK * (1 + CR * CD)) to find the optimal substat split.
#[tauri::command]
pub fn balance_substats(params: BalanceParams) -> Result<BalanceResult, String> {
    // Match the TypeScript workflow: balance the base panel first, then apply
    // external support buffs only during damage calculation.
    let character =
        starrail_data::find_character(&params.character_id).map_err(|e| e.to_string())?;

    let light_cone = match &params.light_cone_id {
        Some(id) => Some(starrail_data::find_light_cone(id).map_err(|e| e.to_string())?),
        None => None,
    };

    let poem_buff_effects: Vec<BuffEffect> = params
        .selected_poems
        .iter()
        .filter_map(|pid| starrail_data::get_poem(pid))
        .flat_map(|poem| poem.effects.clone())
        .collect();

    let mut base_panel = starrail_engine::build_base_panel(
        character,
        light_cone,
        &params.relic_config,
        &params.enabled_eidolon_ids,
        &poem_buff_effects,
    );

    // 辅助 buff 的暴击率提前并入配平输入面板（与诗篇效果处理一致）：
    // 配平器据此分配更少的暴击词条，避免计算阶段暴击率叠加后溢出 100% 浪费 buff。
    // calculate_damage 会从 active buffs 中剥离 CritRate 效果（已并入此处），
    // 因此 balanced_panel 上的暴击率不会被二次叠加。
    let active_buffs = collect_active_buffs(
        &params.enabled_buff_source_ids,
        &params.enabled_buff_ids,
        &params.buff_stacks,
    )?;
    let active_buffs = starrail_engine::filter_buffs_for_character(&active_buffs, character);
    let buffed_panel = starrail_engine::resolve_base_panel_buffs(
        &active_buffs,
        &base_panel,
        &params.support_panels,
    );
    base_panel.crit_rate = buffed_panel.crit_rate;

    // --- Simple scorer: expected single-hit damage ---
    // This is the same formula used in the balancer's own tests.
    let scorer = |panel: &FinalPanel| -> f64 {
        let cr = panel.crit_rate.min(1.0);
        panel.attack * (1.0 + cr * panel.crit_dmg)
    };

    let balance_input = starrail_engine::BalanceInput {
        base_panel: &base_panel,
        config: &params.substat_config,
    };

    let result = starrail_engine::balance_substats(&balance_input, scorer);
    Ok(result)
}

// ============================================================
// Helpers
// ============================================================

/// 从已收集的 buff 中移除暴击率效果。
///
/// balance_substats 配平时已将辅助 buff 的暴击率提前并入配平输入面板
/// （与诗篇效果一致），calculate_damage 以配平结果面板为基底再次应用
/// active buffs，因此需剥离 CritRate 防止暴击率被二次叠加。
fn strip_crit_rate_effects(buffs: &mut Vec<BuffEntry>) {
    for buff in buffs {
        buff.effects
            .retain(|e| e.effect_type != BuffEffectType::CritRate);
    }
}

/// Collect active buffs with the same category rules as the TypeScript app.
fn collect_active_buffs(
    enabled_source_ids: &[String],
    enabled_buff_ids: &[String],
    buff_stacks: &HashMap<String, u32>,
) -> Result<Vec<BuffEntry>, String> {
    let mut active_buffs: Vec<BuffEntry> = Vec::new();

    for source_id in enabled_source_ids {
        let (source, is_relic) = match starrail_data::find_buff_source(source_id) {
            Ok(source) => (source, false),
            Err(_) => (
                starrail_data::find_buff_relic(source_id)
                    .map_err(|e| format!("Buff source not found: {} ({})", source_id, e))?,
                true,
            ),
        };
        let category = source.category.as_deref().unwrap_or_default();

        if category == "角色辅助" {
            for buff in source
                .buffs
                .iter()
                .filter(|buff| enabled_buff_ids.contains(&buff.id))
            {
                let stack_count = buff_stacks.get(&buff.id).copied().unwrap_or(1) as usize;
                push_buff_copies(&mut active_buffs, buff, source, stack_count);
            }
            continue;
        }

        let can_stack = !is_relic || !source.buffs.iter().any(|buff| buff.max_stack.is_some());
        let stack_key = if is_relic {
            format!("relic_{}", source_id)
        } else {
            format!("lc_{}", source_id)
        };
        let stack_count = if can_stack {
            buff_stacks.get(&stack_key).copied().unwrap_or(1) as usize
        } else {
            1
        };

        for buff in &source.buffs {
            push_buff_copies(&mut active_buffs, buff, source, stack_count);
        }
    }

    Ok(active_buffs)
}

fn push_buff_copies(
    target: &mut Vec<BuffEntry>,
    buff: &BuffEntry,
    source: &BuffSource,
    count: usize,
) {
    for _ in 0..count {
        let mut active = buff.clone();
        active.enabled = true;
        active.source_name = Some(source.name.clone());
        target.push(active);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use starrail_types::substat::SubstatQuality;

    #[test]
    fn light_cone_sources_enable_all_entries_without_individual_ids() {
        let buffs = collect_active_buffs(
            &["past_future".into()],
            &[],
            &HashMap::from([("lc_past_future".into(), 2)]),
        )
        .unwrap();

        assert_eq!(buffs.len(), 2);
        assert!(buffs.iter().all(|buff| buff.id == "past_future_dmg"));
        assert!(buffs
            .iter()
            .all(|buff| buff.source_name.as_deref() == Some("过往未来")));
    }

    #[test]
    fn character_sources_only_enable_checked_entries() {
        let buffs = collect_active_buffs(
            &["tingyun".into()],
            &["tingyun_ult".into()],
            &HashMap::new(),
        )
        .unwrap();

        assert_eq!(buffs.len(), 1);
        assert_eq!(buffs[0].id, "tingyun_ult");
        assert_eq!(buffs[0].source_name.as_deref(), Some("停云"));
    }

    #[test]
    fn non_stackable_relic_ignores_requested_stack_count() {
        let buffs = collect_active_buffs(
            &["buff_relic_star_city".into()],
            &[],
            &HashMap::from([("relic_buff_relic_star_city".into(), 3)]),
        )
        .unwrap();

        assert_eq!(buffs.len(), 1);
    }

    #[test]
    fn strip_crit_rate_effects_removes_only_crit_rate() {
        let mut buffs = vec![BuffEntry {
            id: "mixed".into(),
            name: "混合".into(),
            description: "".into(),
            tags: vec![],
            damage_types: vec![],
            effects: vec![
                BuffEffect {
                    effect_type: BuffEffectType::CritRate,
                    value: 0.10,
                    atmosphere_value: None,
                    energy_cap_value: None,
                    energy_cap_threshold: None,
                    energy_cap_max: None,
                    energy_cap_zero_only: None,
                },
                BuffEffect {
                    effect_type: BuffEffectType::DamageBonus,
                    value: 0.20,
                    atmosphere_value: None,
                    energy_cap_value: None,
                    energy_cap_threshold: None,
                    energy_cap_max: None,
                    energy_cap_zero_only: None,
                },
            ],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: None,
            atmosphere_cap_bonus: None,
        }];

        strip_crit_rate_effects(&mut buffs);

        assert_eq!(buffs[0].effects.len(), 1);
        assert_eq!(buffs[0].effects[0].effect_type, BuffEffectType::DamageBonus);
    }

    #[test]
    fn external_crit_rate_merged_into_balance_and_not_double_applied() {
        // 记忆 E1（+10% 暴击率）：白厄 base 0.05 + 自 buff 0.12 = 0.17，并入后 0.27
        let balance = balance_substats(BalanceParams {
            character_id: "baiE".into(),
            light_cone_id: None,
            relic_config: RelicConfig::default(),
            substat_config: SubstatConfig {
                total_count: 0,
                valid_types: vec![],
                quality: SubstatQuality::Average,
                manual_allocation: None,
            },
            enabled_buff_ids: vec!["kaituozhe_e1".into()],
            enabled_buff_source_ids: vec!["kaituozhe_jiyi".into()],
            enabled_eidolon_ids: vec![],
            buff_stacks: HashMap::new(),
            selected_poems: vec![],
            enemy_config: EnemyConfig::default(),
            support_panels: vec![],
        })
        .unwrap();

        // 辅助暴击率已提前并入配平输入面板
        assert!((balance.final_panel.crit_rate - 0.27).abs() < 1e-10);

        // 计算阶段剥离 CritRate 效果，最终暴击率不双加
        let calculation = calculate_damage(CalculateParams {
            character_id: "baiE".into(),
            balanced_panel: balance.final_panel,
            enabled_buff_ids: vec!["kaituozhe_e1".into()],
            enabled_buff_source_ids: vec!["kaituozhe_jiyi".into()],
            enabled_eidolon_ids: vec![],
            buff_stacks: HashMap::new(),
            selected_poems: vec![],
            enemy_config: EnemyConfig::default(),
            support_panels: vec![],
        })
        .unwrap();

        assert!((calculation.final_panel.crit_rate - 0.27).abs() < 1e-10);
    }

    #[test]
    fn command_flow_balances_then_calculates() {
        let balance = balance_substats(BalanceParams {
            character_id: "baiE".into(),
            light_cone_id: None,
            relic_config: RelicConfig::default(),
            substat_config: SubstatConfig {
                total_count: 0,
                valid_types: vec![],
                quality: SubstatQuality::Average,
                manual_allocation: None,
            },
            enabled_buff_ids: vec![],
            enabled_buff_source_ids: vec![],
            enabled_eidolon_ids: vec![],
            buff_stacks: HashMap::new(),
            selected_poems: vec![],
            enemy_config: EnemyConfig::default(),
            support_panels: vec![],
        })
        .unwrap();

        assert!(balance.final_panel.attack > 0.0);

        let calculation = calculate_damage(CalculateParams {
            character_id: "baiE".into(),
            balanced_panel: balance.final_panel,
            enabled_buff_ids: vec![],
            enabled_buff_source_ids: vec![],
            enabled_eidolon_ids: vec![],
            buff_stacks: HashMap::new(),
            selected_poems: vec![],
            enemy_config: EnemyConfig::default(),
            support_panels: vec![],
        })
        .unwrap();

        assert!(!calculation.skill_results.is_empty());
        assert!(calculation
            .skill_results
            .iter()
            .all(|skill| skill.total_damage > 0.0));
    }
}
