// starrail-engine — 崩坏星穹铁道伤害计算引擎
// 纯函数，零 I/O 依赖

pub mod balancer;
pub mod buff_resolver;
pub mod calculate;
pub mod formula;
pub mod multipliers;
pub mod panel;

pub use balancer::{BalanceInput, balance_substats};
pub use buff_resolver::resolve_base_panel_buffs;
pub use calculate::{CalculateAllParams, calculate_all, filter_buffs_for_character};
pub use formula::{DamageCalcParams, calc_hit_damage, get_hit_breakdown};
pub use panel::{apply_effect_to_panel, build_base_panel};
