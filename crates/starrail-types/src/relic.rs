use crate::types::MainStatType;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 遗器槽位
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RelicSlot {
    Head,   // 头
    Hands,  // 手
    Body,   // 身体
    Feet,   // 鞋
    Sphere, // 球
    Rope,   // 绳
}

impl std::fmt::Display for RelicSlot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RelicSlot::Head => write!(f, "头"),
            RelicSlot::Hands => write!(f, "手"),
            RelicSlot::Body => write!(f, "身体"),
            RelicSlot::Feet => write!(f, "鞋"),
            RelicSlot::Sphere => write!(f, "球"),
            RelicSlot::Rope => write!(f, "绳"),
        }
    }
}

/// 主词条配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MainStatOption {
    pub stat_type: MainStatType,
    /// 满级数值
    pub value: f64,
}

/// 遗器配置
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RelicConfig {
    /// 各槽位主词条
    #[serde(default)]
    pub main_stats: BTreeMap<RelicSlot, MainStatOption>,
    /// 四件套 ID（含 2+4 件效果）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub four_piece_set: Option<String>,
    /// 二件套 ID（仅 2 件效果）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub two_piece_set: Option<String>,
}
