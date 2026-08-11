use crate::types::{ElementType, SkillTag};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 最终面板——经过全部加成后的完整属性快照
///
/// 管线：白值 → 遗器 → 光锥 → 自buff → 命座 → 诗篇 → 辅助buff
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinalPanel {
    // 白值（角色基础 + 光锥基础）
    pub base_attack: f64,
    pub base_hp: f64,
    pub base_def: f64,
    pub base_speed: f64,

    // 面板总值
    pub attack: f64,
    pub hp: f64,
    pub def: f64,
    pub speed: f64,
    pub crit_rate: f64,
    pub crit_dmg: f64,
    pub damage_bonus: f64,

    // 抗性区
    pub resist_penetration: f64,
    pub resistance_reduction: f64,

    // 防御区
    pub def_reduction: f64,
    pub def_ignore: f64,
    /// 按目标弱点条件生效的防御无视，键为弱点元素。
    #[serde(default)]
    pub conditional_def_ignore: BTreeMap<ElementType, f64>,

    // 技能标签专属乘区（稀疏映射，无值 = 0）
    pub skill_crit_dmg: BTreeMap<SkillTag, f64>,
    pub skill_def_ignore: BTreeMap<SkillTag, f64>,
    pub skill_damage_bonus: BTreeMap<SkillTag, f64>,
    /// 技能结算后的独立最终倍率加成，例如战技原伤害的130%存储为0.30。
    #[serde(default)]
    pub skill_final_multiplier: BTreeMap<SkillTag, f64>,

    // 其他乘区
    pub vulnerability: f64,
    pub real_damage: f64,
    pub break_effect: f64,
    pub super_break_multiplier: f64,

    /// 能量上限（角色固有属性，供部分辅助 buff 缩放用；0 = 无能量系统）
    pub energy_cap: f64,

    // 欢愉专属
    pub delight_multiplier: f64,
    pub joy_degree: f64,
    pub laugh_points: f64,
    pub good_show: f64,
    pub zengxiao: f64,
}

impl FinalPanel {
    /// 创建空白面板（仅基础暴击率和暴击伤害有默认值）
    /// 完整的面板应通过 `build_base_panel()` 管线构建
    pub fn empty() -> Self {
        Self {
            base_attack: 0.0,
            base_hp: 0.0,
            base_def: 0.0,
            base_speed: 0.0,
            attack: 0.0,
            hp: 0.0,
            def: 0.0,
            speed: 0.0,
            crit_rate: 0.05, // 5% 基础暴击
            crit_dmg: 0.50,  // 50% 基础爆伤
            damage_bonus: 0.0,
            resist_penetration: 0.0,
            resistance_reduction: 0.0,
            def_reduction: 0.0,
            def_ignore: 0.0,
            conditional_def_ignore: BTreeMap::new(),
            skill_crit_dmg: BTreeMap::new(),
            skill_def_ignore: BTreeMap::new(),
            skill_damage_bonus: BTreeMap::new(),
            skill_final_multiplier: BTreeMap::new(),
            vulnerability: 0.0,
            real_damage: 0.0,
            break_effect: 0.0,
            super_break_multiplier: 0.0,
            energy_cap: 0.0,
            delight_multiplier: 0.0,
            joy_degree: 0.0,
            laugh_points: 0.0,
            good_show: 0.0,
            zengxiao: 0.0,
        }
    }
}

impl Default for FinalPanel {
    fn default() -> Self {
        Self::empty()
    }
}

/// 辅助面板——用于 sourceBased buff 的属性来源
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupportPanel {
    pub name: String,
    pub attack: f64,
    pub crit_dmg: f64,
    pub max_hp: f64,
    /// 气氛值（0~上限；上限由 BuffSource.atmosphere_cap + 命座 atmosphere_cap_bonus 决定）
    #[serde(default)]
    pub atmosphere: f64,
}
