use crate::types::ElementType;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 敌人配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnemyConfig {
    /// 敌人等级
    pub level: u32,
    /// 弱点属性列表
    #[serde(default)]
    pub weaknesses: Vec<ElementType>,
    /// 各属性抗性（未指定的默认为 0.2）
    #[serde(default)]
    pub resistances: BTreeMap<ElementType, f64>,
    /// 韧性状态
    pub toughness_state: ToughnessState,
}

/// 韧性状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ToughnessState {
    /// 未击破（韧性区 = 0.9，10% 减伤）
    Intact,
    /// 已击破（韧性区 = 1.0，无减伤）
    Broken,
}

impl Default for EnemyConfig {
    fn default() -> Self {
        Self {
            level: 90,
            weaknesses: vec![],
            resistances: BTreeMap::new(),
            toughness_state: ToughnessState::Intact,
        }
    }
}
