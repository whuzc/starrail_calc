use crate::{
    buff::BuffEffect,
    skill::SkillEntry,
    types::{ElementType, PathType},
};
use serde::{Deserialize, Serialize};

/// 角色基础白值
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterBaseStats {
    pub base_attack: f64,
    pub base_hp: f64,
    pub base_def: f64,
    pub base_speed: f64,
    /// 基础暴击率（含行迹/天赋常驻，小数如 0.05 = 5%）
    pub base_crit_rate: f64,
    /// 基础暴击伤害（含行迹/天赋常驻，小数如 0.50 = 50%）
    pub base_crit_dmg: f64,
    /// 能量上限（如 120；0 = 无能量系统，供部分辅助 buff 缩放用）
    pub energy_cap: f64,
}

/// 命座
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Eidolon {
    pub id: String,
    pub name: String,
    pub description: String,
    /// 命座提供的面板效果（常驻）
    pub effects: Vec<BuffEffect>,
}

/// 角色配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterConfig {
    pub id: String,
    pub name: String,
    pub element: ElementType,
    pub path: PathType,
    pub level: u32,
    pub base_stats: CharacterBaseStats,
    /// 技能列表（可能包含命座变体，如 技能名(3命)）
    pub skills: Vec<SkillEntry>,
    /// 自拐效果（行迹等常驻 buff）
    pub self_buffs: Vec<BuffEffect>,
    /// 命座列表
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eidolons: Option<Vec<Eidolon>>,
}

/// 光锥配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LightConeConfig {
    pub id: String,
    pub name: String,
    pub base_attack: f64,
    pub base_hp: f64,
    pub base_def: f64,
    /// 光锥提供的面板效果
    pub effects: Vec<BuffEffect>,
}

/// 遗器条件类型。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "element")]
pub enum RelicCondition {
    TargetHasWeakness(ElementType),
}

/// 遗器套装的条件效果。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConditionalRelicEffect {
    pub condition: RelicCondition,
    pub effect: BuffEffect,
}

/// 遗器套装定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelicSetConfig {
    pub id: String,
    pub name: String,
    /// 二件套效果（可选——个别套装无二件套效果）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub two_piece: Option<BuffEffect>,
    /// 四件套效果（可选——二件套遗器无四件效果；一套可含多个效果）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub four_piece: Option<Vec<BuffEffect>>,
    /// 四件套的条件效果，例如目标拥有量子弱点时额外无视防御。
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub conditional_four_piece: Option<Vec<ConditionalRelicEffect>>,
}
