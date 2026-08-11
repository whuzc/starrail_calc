use crate::substat::SubstatType;
use serde::{Deserialize, Serialize};

/// 乘区展开明细（前端展示用）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MultiplierBreakdown {
    pub base_attack: f64,
    pub multiplier_pct: f64,
    pub damage_bonus: f64,
    pub crit_rate: f64,
    pub crit_dmg: f64,
    pub defense_multiplier: f64,
    pub resistance_multiplier: f64,
    pub toughness_multiplier: f64,
    pub vulnerability_multiplier: f64,
    pub real_damage_multiplier: f64,
    pub final_multiplier: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level_coefficient: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub break_effect: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub super_break_multiplier: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delight_multiplier: Option<f64>,
}

/// 单个命中段的计算结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HitResult {
    pub hit_id: String,
    pub label: String,
    /// 单段伤害
    pub damage: f64,
    /// 攻击次数（目标数）
    pub hits: u32,
    /// 总伤害 = damage × hits
    pub total_damage: f64,
    /// 公式文字说明（中文）
    pub formula_breakdown: String,
    /// 乘区明细
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multiplier_breakdown: Option<MultiplierBreakdown>,
}

/// 单个技能的计算结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillResult {
    pub skill_id: String,
    pub skill_name: String,
    /// 技能总伤害
    pub total_damage: f64,
    pub hit_results: Vec<HitResult>,
}

/// 完整计算结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculationResult {
    /// 应用全部 Buff 后的最终面板
    pub final_panel: crate::panel::FinalPanel,
    /// 各技能伤害结果（含诗篇附加和奇袭）
    pub skill_results: Vec<SkillResult>,
}

// ====== 词条配平 ======

/// 词条分配条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubstatAllocation {
    pub substat_type: SubstatType,
    pub count: u32,
    pub value_per_roll: f64,
    pub total_value: f64,
}

/// 配平结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceResult {
    pub allocations: Vec<SubstatAllocation>,
    pub final_panel: crate::panel::FinalPanel,
    pub remaining_substats: u32,
    pub details: String,
}
