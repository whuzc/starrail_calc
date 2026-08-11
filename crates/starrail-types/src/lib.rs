// 崩坏星穹铁道伤害计算器 — 核心类型定义
// starrail-types：零外部依赖（除 serde/thiserror）的基础类型系统

pub mod buff;
pub mod character;
pub mod enemy;
pub mod error;
pub mod panel;
pub mod relic;
pub mod results;
pub mod save;
pub mod skill;
pub mod substat;
pub mod types;

// 重导出常用类型
pub use buff::{BuffEffect, BuffEntry, BuffSource, BuffSourceBased, PoemConfig, PoemExtraHit};
pub use character::{
    CharacterBaseStats, CharacterConfig, ConditionalRelicEffect, Eidolon, LightConeConfig,
    RelicCondition, RelicSetConfig,
};
pub use enemy::{EnemyConfig, ToughnessState};
pub use error::CalcError;
pub use panel::{FinalPanel, SupportPanel};
pub use relic::{MainStatOption, RelicConfig, RelicSlot};
pub use results::{
    BalanceResult, CalculationResult, HitResult, MultiplierBreakdown, SkillResult,
    SubstatAllocation,
};
pub use save::SavedPlan;
pub use skill::{HitEntry, SkillEntry, TargetType};
pub use substat::{SubstatConfig, SubstatQuality, SubstatType, get_substat_value};
pub use types::{BuffEffectType, DamageType, ElementType, MainStatType, PathType, SkillTag};
