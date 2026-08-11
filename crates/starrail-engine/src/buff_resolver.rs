//! Buff 匹配与数值解析
//!
//! resolve_base_panel_buffs: 对所有已启用 buff 汇总到面板
//! 深拷贝面板，sourceBased 计算，force_flat 应用
use starrail_types::{
    buff::{BuffEffect, BuffEntry, BuffSourceBased},
    panel::{FinalPanel, SupportPanel},
};

use crate::panel::apply_effect_to_panel;

/// 解析所有已启用的 buffs，计算基础面板加成
/// 返回全新面板（深拷贝），不污染原面板
pub fn resolve_base_panel_buffs(
    buffs: &[BuffEntry],
    base_panel: &FinalPanel,
    support_panels: &[SupportPanel],
) -> FinalPanel {
    // 深拷贝：Clone 自动递归克隆 BTreeMap 等嵌套字段
    let mut panel = base_panel.clone();

    let active_buffs: Vec<&BuffEntry> = buffs.iter().filter(|b| b.enabled).collect();

    for buff in &active_buffs {
        for effect in &buff.effects {
            apply_effect_with_source(buff, effect, &mut panel, support_panels);
        }
    }

    panel
}

/// 应用单个 buff effect，处理 sourceBased 与气氛值缩放逻辑
fn apply_effect_with_source(
    buff: &BuffEntry,
    effect: &BuffEffect,
    panel: &mut FinalPanel,
    support_panels: &[SupportPanel],
) {
    // 匹配来源面板（sourceBased / 气氛值 buff 共用；面板缺失时气氛值按 0 处理）
    let support = support_panels
        .iter()
        .find(|s| buff.source_name.as_deref() == Some(&s.name));
    let atmosphere = support.map(|s| s.atmosphere).unwrap_or(0.0);

    let mut value = effect.value;
    let mut force_flat = false;

    // sourceBased: value 为 0 表示待计算，从辅助面板取值（ratio 含气氛值缩放）
    if let Some(source_based) = &buff.source_based
        && effect.value == 0.0
        && let Some(support) = support
    {
        value = calc_source_based_value(source_based, support);
        force_flat = true;
    }

    // 气氛值缩放：值 = 基础值 + 气氛值 × 每点数值
    if let Some(atmosphere_value) = effect.atmosphere_value {
        value += atmosphere * atmosphere_value;
    }

    // 能量上限缩放：仅当能量上限为 0 的目标生效（命座类条件）
    if effect.energy_cap_zero_only == Some(true) && panel.energy_cap != 0.0 {
        value = 0.0;
    }
    // 能量上限缩放：每点能量上限追加数值（含阈值与封顶）
    if let Some(energy_cap_value) = effect.energy_cap_value {
        let threshold = effect.energy_cap_threshold.unwrap_or(0.0);
        let excess = (panel.energy_cap - threshold).max(0.0);
        let scaled = excess * energy_cap_value;
        let capped = effect.energy_cap_max.map_or(scaled, |max| scaled.min(max));
        value += capped;
    }

    apply_effect_to_panel(panel, effect.effect_type, value, force_flat);
}

/// 基于辅助面板属性计算 buff 数值（ratio 含气氛值追加）
fn calc_source_based_value(source_based: &BuffSourceBased, support: &SupportPanel) -> f64 {
    let source_value = match source_based.source_stat {
        starrail_types::buff::SourceStat::Attack => support.attack,
        starrail_types::buff::SourceStat::CritDmg => support.crit_dmg / 100.0,
        starrail_types::buff::SourceStat::MaxHp => support.max_hp,
    };
    let ratio =
        source_based.ratio + source_based.atmosphere_ratio.unwrap_or(0.0) * support.atmosphere;
    source_value * ratio + source_based.flat_bonus
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_abs_diff_eq;
    use starrail_types::{buff::SourceStat, types::BuffEffectType};

    #[test]
    fn test_resolve_buffs_no_pollution() {
        let mut original = FinalPanel::empty();
        original.attack = 1000.0;
        original.base_attack = 1000.0;

        let buff = BuffEntry {
            id: "test".into(),
            name: "测试".into(),
            description: "".into(),
            tags: vec![],
            damage_types: vec![],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::AttackPercent,
                value: 0.50,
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
        };

        let result = resolve_base_panel_buffs(&[buff], &original, &[]);
        // buffed panel: 1000 + 1000*0.50 = 1500
        assert_abs_diff_eq!(result.attack, 1500.0, epsilon = 1e-10);
        // original should NOT be modified
        assert_abs_diff_eq!(original.attack, 1000.0, epsilon = 1e-10);
    }

    #[test]
    fn test_atmosphere_value_scaling() {
        let mut original = FinalPanel::empty();
        original.attack = 1000.0;
        original.base_attack = 1000.0;

        // 气氛值 buff：防御无视 15% + 每点气氛值 0.5%；配套面板气氛值 50
        let buff = BuffEntry {
            id: "atmo_test".into(),
            name: "气氛值测试".into(),
            description: "".into(),
            tags: vec![],
            damage_types: vec![],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::DefIgnore,
                value: 0.15,
                atmosphere_value: Some(0.005),
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: Some("测试角色".into()),
            max_stack: None,
            atmosphere_cap_bonus: None,
        };
        let support = SupportPanel {
            name: "测试角色".into(),
            attack: 0.0,
            crit_dmg: 0.0,
            max_hp: 0.0,
            atmosphere: 50.0,
        };

        let buffs = [buff];
        let result = resolve_base_panel_buffs(&buffs, &original, &[support]);
        // 0.15 + 50*0.005 = 0.40
        assert_abs_diff_eq!(result.def_ignore, 0.40, epsilon = 1e-10);

        // 面板缺失时气氛值按 0 处理：仅基础 0.15
        let no_support = resolve_base_panel_buffs(&buffs, &original, &[]);
        assert_abs_diff_eq!(no_support.def_ignore, 0.15, epsilon = 1e-10);
    }

    #[test]
    fn test_atmosphere_ratio_scaling() {
        let mut original = FinalPanel::empty();
        original.attack = 1000.0;
        original.base_attack = 1000.0;

        // sourceBased + 气氛值：攻击力 = 面板攻击 × (16% + 气氛值×0.4%)，面板攻击 6000，气氛值 70
        let buff = BuffEntry {
            id: "atmo_ratio_test".into(),
            name: "气氛值比例测试".into(),
            description: "".into(),
            tags: vec![],
            damage_types: vec![],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::AttackPercent,
                value: 0.0,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: Some(BuffSourceBased {
                source_stat: SourceStat::MaxHp,
                ratio: 0.16,
                flat_bonus: 0.0,
                atmosphere_ratio: Some(0.004),
            }),
            source_name: Some("测试角色".into()),
            max_stack: None,
            atmosphere_cap_bonus: None,
        };
        let support = SupportPanel {
            name: "测试角色".into(),
            attack: 0.0,
            crit_dmg: 0.0,
            max_hp: 6000.0,
            atmosphere: 70.0,
        };

        let result = resolve_base_panel_buffs(&[buff], &original, &[support]);
        // 6000 × (0.16 + 70×0.004) = 6000 × 0.44 = 2640 攻击加成
        assert_abs_diff_eq!(result.attack, 1000.0 + 2640.0, epsilon = 1e-10);
    }

    #[test]
    fn test_energy_cap_scaling_with_threshold_and_max() {
        let mut original = FinalPanel::empty();
        original.attack = 1000.0;
        original.base_attack = 1000.0;

        // 磁石与长链：能量上限超过 100 点后，每 10 点 +2%（每点 0.2%），最多 +20%
        let buff = BuffEntry {
            id: "energy_test".into(),
            name: "能量缩放测试".into(),
            description: "".into(),
            tags: vec![],
            damage_types: vec![],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::RealDamage,
                value: 0.0,
                atmosphere_value: None,
                energy_cap_value: Some(0.002),
                energy_cap_threshold: Some(100.0),
                energy_cap_max: Some(0.20),
                energy_cap_zero_only: None,
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: None,
            atmosphere_cap_bonus: None,
        };

        let buffs = [buff];

        // 能量 130 → (130-100)×0.002 = 0.06
        let mut panel = original.clone();
        panel.energy_cap = 130.0;
        let result = resolve_base_panel_buffs(&buffs, &panel, &[]);
        assert_abs_diff_eq!(result.real_damage, 0.06, epsilon = 1e-10);

        // 能量 200 → (200-100)×0.002 = 0.20，恰好到封顶
        let mut panel = original.clone();
        panel.energy_cap = 200.0;
        let result = resolve_base_panel_buffs(&buffs, &panel, &[]);
        assert_abs_diff_eq!(result.real_damage, 0.20, epsilon = 1e-10);

        // 能量 260 → (260-100)×0.002 = 0.32，被封顶钳制到 0.20
        let mut panel = original.clone();
        panel.energy_cap = 260.0;
        let result = resolve_base_panel_buffs(&buffs, &panel, &[]);
        assert_abs_diff_eq!(result.real_damage, 0.20, epsilon = 1e-10);

        // 能量 ≤100 → 不生效
        let mut panel = original.clone();
        panel.energy_cap = 90.0;
        let result = resolve_base_panel_buffs(&buffs, &panel, &[]);
        assert_abs_diff_eq!(result.real_damage, 0.0, epsilon = 1e-10);
    }

    #[test]
    fn test_energy_cap_zero_only() {
        let mut original = FinalPanel::empty();
        original.attack = 1000.0;
        original.base_attack = 1000.0;

        // 缪斯的新舞伴：能量上限为 0 的目标，真实伤害额外 +6%
        let buff = BuffEntry {
            id: "energy_zero_test".into(),
            name: "零能量测试".into(),
            description: "".into(),
            tags: vec![],
            damage_types: vec![],
            effects: vec![BuffEffect {
                effect_type: BuffEffectType::RealDamage,
                value: 0.06,
                atmosphere_value: None,
                energy_cap_value: None,
                energy_cap_threshold: None,
                energy_cap_max: None,
                energy_cap_zero_only: Some(true),
            }],
            condition_description: None,
            is_conditional: false,
            enabled: true,
            source_based: None,
            source_name: None,
            max_stack: None,
            atmosphere_cap_bonus: None,
        };

        let buffs = [buff];

        // 白厄能量上限 0 → 生效 +6%
        let result = resolve_base_panel_buffs(&buffs, &original, &[]);
        assert_abs_diff_eq!(result.real_damage, 0.06, epsilon = 1e-10);

        // 能量上限 120 的角色 → 不生效
        let mut panel = original.clone();
        panel.energy_cap = 120.0;
        let result = resolve_base_panel_buffs(&buffs, &panel, &[]);
        assert_abs_diff_eq!(result.real_damage, 0.0, epsilon = 1e-10);
    }
}
