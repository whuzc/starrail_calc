use crate::types::{BuffEffectType, DamageType, SkillTag};
use serde::{Deserialize, Serialize};

/// Buff 效果——单条属性加成
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuffEffect {
    pub effect_type: BuffEffectType,
    /// 数值（小数，如 0.30 表示 30%）
    pub value: f64,
    /// 气氛值缩放：每点气氛值追加的数值（如 0.005 = 每点气氛值 +0.5%）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atmosphere_value: Option<f64>,
    /// 能量上限缩放：每点能量上限追加的数值（如 0.002 = 每点 +0.2%）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub energy_cap_value: Option<f64>,
    /// 能量上限阈值：低于此值不生效（如 100，即"超过 100 点后开始计算"）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub energy_cap_threshold: Option<f64>,
    /// 能量上限缩放的封顶值（如 0.20 = 最多追加 20%）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub energy_cap_max: Option<f64>,
    /// 仅当能量上限为 0 的目标生效（如命座："能量上限为0的目标额外提高6%"）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub energy_cap_zero_only: Option<bool>,
}

/// 基于来源属性计算值的 Buff（如"提高数值等同于刻律德菈攻击力的 24%"）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuffSourceBased {
    pub source_stat: SourceStat,
    pub ratio: f64,
    pub flat_bonus: f64,
    /// 气氛值缩放：每点气氛值追加到 ratio 的数值（如 0.004 = 每点气氛值 +0.4%）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atmosphere_ratio: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SourceStat {
    Attack,
    CritDmg,
    MaxHp,
}

/// 单个 Buff 条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuffEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    /// 生效的技能标签（含 AllDamage 通配符）
    pub tags: Vec<SkillTag>,
    /// 生效的伤害类型
    pub damage_types: Vec<DamageType>,
    /// Buff 效果列表
    pub effects: Vec<BuffEffect>,
    /// 条件描述（如"持有军功时"）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition_description: Option<String>,
    /// 是否为条件性 Buff（默认关闭，需手动开启）
    pub is_conditional: bool,
    /// 是否已启用
    pub enabled: bool,
    /// 基于来源属性的数值计算
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_based: Option<BuffSourceBased>,
    /// 所属 Buff 来源名称，用于匹配辅助面板
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_name: Option<String>,
    /// 最大叠层数（1=不可叠加，None=无限）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_stack: Option<u32>,
    /// 气氛值上限提升（如命座2：+20 点气氛值上限）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atmosphere_cap_bonus: Option<f64>,
}

/// Buff 来源——一组 Buff 的集合
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuffSource {
    pub id: String,
    pub name: String,
    /// 分类标签：角色辅助 / 辅助光锥 / 辅助遗器(二件套) / 辅助遗器(四件套)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// 气氛值上限（存在时该来源的角色面板需要设置气氛值，默认 50 之类的数值由数据定义）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub atmosphere_cap: Option<f64>,
    pub buffs: Vec<BuffEntry>,
}

/// 诗篇——昔涟专属系统
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoemConfig {
    pub id: String,
    pub name: String,
    /// 诗篇提供的面板效果
    pub effects: Vec<BuffEffect>,
    /// 黄金裔角色 ID 列表（关联检测用）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gold_spawn_ids: Option<Vec<String>>,
    /// 附加命中的额外伤害倍率
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_multiplier: Option<f64>,
    /// 附加命中的次数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_count: Option<u32>,
}

/// 诗篇附加命中段描述
pub struct PoemExtraHit {
    pub count: u32,
    pub multiplier: f64,
}

impl PoemConfig {
    /// 从诗篇配置提取附加命中段列表
    pub fn extra_hits(&self) -> Vec<PoemExtraHit> {
        if let (Some(count), Some(multiplier)) = (self.extra_count, self.extra_multiplier)
            && count > 0
        {
            return vec![PoemExtraHit { count, multiplier }];
        }
        vec![]
    }
}
