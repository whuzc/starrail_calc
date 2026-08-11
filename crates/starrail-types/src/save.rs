use crate::{
    enemy::EnemyConfig,
    panel::SupportPanel,
    relic::RelicConfig,
    results::{BalanceResult, CalculationResult},
    substat::SubstatConfig,
};
use serde::{Deserialize, Serialize};

/// 保存方案——完整的配置+结果快照
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedPlan {
    pub id: String,
    pub name: String,
    /// 保存时间戳（秒）
    pub timestamp: u64,
    pub character_id: String,
    pub light_cone_id: String,
    pub relic_config: RelicConfig,
    pub substat_config: SubstatConfig,
    /// 已启用的 Buff ID 列表（辅助角色 buff 级别）
    pub enabled_buff_ids: Vec<String>,
    /// 已启用的 Buff 来源 ID 列表（辅助光锥/遗器来源级别）
    #[serde(default)]
    pub enabled_buff_source_ids: Vec<String>,
    /// 已启用的命座 ID 列表
    #[serde(default)]
    pub enabled_eidolon_ids: Vec<String>,
    /// Buff 叠层映射（key: lc_/relic_ + sourceId, value: 层数）
    #[serde(default)]
    pub buff_stacks: std::collections::HashMap<String, u32>,
    /// 所选诗篇 ID 列表
    #[serde(default)]
    pub selected_poems: Vec<String>,
    pub enemy_config: EnemyConfig,
    pub support_panels: Vec<SupportPanel>,
    /// 计算结果（已缓存）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calculation_result: Option<CalculationResult>,
    /// 配平结果（已缓存）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_result: Option<BalanceResult>,
}
