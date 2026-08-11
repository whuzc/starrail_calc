use serde::{Deserialize, Serialize};

/// 子属性词条类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SubstatType {
    CritRate,
    CritDmg,
    AtkPercent,
    HpPercent,
    DefPercent,
    Speed,
    BreakEffect,
    EffectHitRate,
}

impl std::fmt::Display for SubstatType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SubstatType::CritRate => write!(f, "暴击率"),
            SubstatType::CritDmg => write!(f, "暴击伤害"),
            SubstatType::AtkPercent => write!(f, "攻击百分比"),
            SubstatType::HpPercent => write!(f, "生命百分比"),
            SubstatType::DefPercent => write!(f, "防御百分比"),
            SubstatType::Speed => write!(f, "速度"),
            SubstatType::BreakEffect => write!(f, "击破特攻"),
            SubstatType::EffectHitRate => write!(f, "效果命中"),
        }
    }
}

/// 词条质量
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SubstatQuality {
    Average,
    High,
    Max,
}

impl std::fmt::Display for SubstatQuality {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SubstatQuality::Average => write!(f, "平均"),
            SubstatQuality::High => write!(f, "高"),
            SubstatQuality::Max => write!(f, "最高"),
        }
    }
}

/// 获取单个词条在该质量下的数值百分比（如 2.5 表示 2.5%）
pub fn get_substat_value(substat: SubstatType, quality: SubstatQuality) -> f64 {
    match (substat, quality) {
        (SubstatType::CritRate, SubstatQuality::Average) => 2.5,
        (SubstatType::CritRate, SubstatQuality::High) => 2.9,
        (SubstatType::CritRate, SubstatQuality::Max) => 3.2,
        (SubstatType::CritDmg, SubstatQuality::Average) => 5.1,
        (SubstatType::CritDmg, SubstatQuality::High) => 5.8,
        (SubstatType::CritDmg, SubstatQuality::Max) => 6.4,
        (SubstatType::AtkPercent, SubstatQuality::Average) => 3.4,
        (SubstatType::AtkPercent, SubstatQuality::High) => 3.8,
        (SubstatType::AtkPercent, SubstatQuality::Max) => 4.3,
        (SubstatType::HpPercent, SubstatQuality::Average) => 3.4,
        (SubstatType::HpPercent, SubstatQuality::High) => 3.8,
        (SubstatType::HpPercent, SubstatQuality::Max) => 4.3,
        (SubstatType::DefPercent, SubstatQuality::Average) => 4.2,
        (SubstatType::DefPercent, SubstatQuality::High) => 4.8,
        (SubstatType::DefPercent, SubstatQuality::Max) => 5.3,
        (SubstatType::Speed, SubstatQuality::Average) => 2.0,
        (SubstatType::Speed, SubstatQuality::High) => 2.3,
        (SubstatType::Speed, SubstatQuality::Max) => 2.6,
        (SubstatType::BreakEffect, SubstatQuality::Average) => 5.1,
        (SubstatType::BreakEffect, SubstatQuality::High) => 5.8,
        (SubstatType::BreakEffect, SubstatQuality::Max) => 6.4,
        (SubstatType::EffectHitRate, SubstatQuality::Average) => 3.4,
        (SubstatType::EffectHitRate, SubstatQuality::High) => 3.8,
        (SubstatType::EffectHitRate, SubstatQuality::Max) => 4.3,
    }
}

/// 词条配置——总词条数、有效类型、质量
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubstatConfig {
    pub total_count: u32,
    pub valid_types: Vec<SubstatType>,
    pub quality: SubstatQuality,
    /// 手动分配（按类型指定词条数）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manual_allocation: Option<std::collections::HashMap<SubstatType, u32>>,
}
