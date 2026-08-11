use crate::types::{BaseStatType, DamageType};
use serde::{Deserialize, Serialize};

/// 目标选择类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetType {
    /// 单体
    Single,
    /// 扩散（主目标+相邻）
    Blast,
    /// 全体（每目标全额伤害）
    Aoe,
    /// 全体均分（固定总伤，不随目标数翻倍）
    AoeSplit,
    /// 弹射
    Bounce,
}

impl std::fmt::Display for TargetType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TargetType::Single => write!(f, "单体"),
            TargetType::Blast => write!(f, "扩散"),
            TargetType::Aoe => write!(f, "全体"),
            TargetType::AoeSplit => write!(f, "全体均分"),
            TargetType::Bounce => write!(f, "弹射"),
        }
    }
}

/// 技能命中段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HitEntry {
    pub id: String,
    pub label: String,
    pub damage_type: DamageType,
    pub base_stat_type: BaseStatType,
    /// 倍率（百分比，如 200 表示 200%）
    pub multiplier: f64,
    pub target_type: TargetType,
    /// 目标数
    pub target_count: u32,
    /// 独立乘区（如 1.10 表示伤害变为 110%）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub final_multiplier: Option<f64>,
    /// 命中段额外增伤，计入普通增伤区（如 1.0 表示额外 100%）
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub damage_bonus: Option<f64>,
    // 欢愉伤害专属字段
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delight_multiplier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joy_degree: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub laugh_points: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub good_show: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub zengxiao: Option<f64>,
}

/// 技能条目——包含技能标签和命中段列表
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillEntry {
    pub id: String,
    pub name: String,
    pub tag: crate::types::SkillTag,
    pub hits: Vec<HitEntry>,
}
