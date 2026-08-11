use std::collections::HashMap;
use std::sync::LazyLock;

use starrail_types::{
    buff::{BuffSource, PoemConfig},
    character::{CharacterConfig, LightConeConfig, RelicSetConfig},
    error::CalcError,
};

mod buff_relics;
mod buffs;
mod characters;
mod extra_skills;
mod light_cones;
mod poems;
mod relics;

// ====== 角色查找 ======

/// 返回所有角色
pub fn all_characters() -> Vec<CharacterConfig> {
    characters::all_characters()
}

/// 返回角色数量
pub fn character_count() -> usize {
    CHARACTER_MAP.len()
}

static CHARACTER_MAP: LazyLock<HashMap<String, CharacterConfig>> = LazyLock::new(|| {
    characters::all_characters()
        .into_iter()
        .map(|c| (c.id.clone(), c))
        .collect()
});

/// 按 ID 查找角色
pub fn find_character(id: &str) -> Result<&'static CharacterConfig, CalcError> {
    CHARACTER_MAP
        .get(id)
        .ok_or_else(|| CalcError::CharacterNotFound { id: id.to_string() })
}

/// 按 ID 查找角色（返回 Option）
pub fn get_character(id: &str) -> Option<&'static CharacterConfig> {
    CHARACTER_MAP.get(id)
}

// ====== 光锥查找 ======

/// 返回所有光锥
pub fn all_light_cones() -> Vec<LightConeConfig> {
    light_cones::all_light_cones()
}

static LIGHT_CONE_MAP: LazyLock<HashMap<String, LightConeConfig>> = LazyLock::new(|| {
    light_cones::all_light_cones()
        .into_iter()
        .map(|lc| (lc.id.clone(), lc))
        .collect()
});

/// 按 ID 查找光锥
pub fn find_light_cone(id: &str) -> Result<&'static LightConeConfig, CalcError> {
    LIGHT_CONE_MAP
        .get(id)
        .ok_or_else(|| CalcError::LightConeNotFound { id: id.to_string() })
}

/// 按 ID 查找光锥（返回 Option）
pub fn get_light_cone(id: &str) -> Option<&'static LightConeConfig> {
    LIGHT_CONE_MAP.get(id)
}

// ====== 遗器套装查找 ======

/// 返回所有遗器套装
pub fn all_relic_sets() -> Vec<RelicSetConfig> {
    relics::all_relic_sets()
}

static RELIC_SET_MAP: LazyLock<HashMap<String, RelicSetConfig>> = LazyLock::new(|| {
    relics::all_relic_sets()
        .into_iter()
        .map(|s| (s.id.clone(), s))
        .collect()
});

/// 按 ID 查找遗器套装
pub fn find_relic_set(id: &str) -> Result<&'static RelicSetConfig, CalcError> {
    RELIC_SET_MAP
        .get(id)
        .ok_or_else(|| CalcError::RelicSetNotFound { id: id.to_string() })
}

/// 按 ID 查找遗器套装（返回 Option）
pub fn get_relic_set(id: &str) -> Option<&'static RelicSetConfig> {
    RELIC_SET_MAP.get(id)
}

/// 返回遗器主词条选项（按槽位）
pub fn main_stat_options() -> std::collections::BTreeMap<
    starrail_types::relic::RelicSlot,
    Vec<starrail_types::relic::MainStatOption>,
> {
    relics::main_stat_options()
}

/// 返回固定主词条（头、手）
pub fn fixed_main_stats() -> std::collections::BTreeMap<
    starrail_types::relic::RelicSlot,
    starrail_types::relic::MainStatOption,
> {
    relics::fixed_main_stats()
}

// ====== Buff 来源查找 ======

/// 返回所有 Buff 来源
pub fn all_buff_sources() -> Vec<BuffSource> {
    buffs::all_buff_sources()
}

static BUFF_SOURCE_MAP: LazyLock<HashMap<String, BuffSource>> = LazyLock::new(|| {
    buffs::all_buff_sources()
        .into_iter()
        .map(|bs| (bs.id.clone(), bs))
        .collect()
});

/// 按 ID 查找 Buff 来源
pub fn find_buff_source(id: &str) -> Result<&'static BuffSource, CalcError> {
    BUFF_SOURCE_MAP
        .get(id)
        .ok_or_else(|| CalcError::BuffSourceNotFound { id: id.to_string() })
}

/// 按 ID 查找 Buff 来源（返回 Option）
pub fn get_buff_source(id: &str) -> Option<&'static BuffSource> {
    BUFF_SOURCE_MAP.get(id)
}

// ====== 辅助遗器查找 ======

/// 返回所有辅助遗器 Buff 来源
pub fn all_buff_relics() -> Vec<BuffSource> {
    buff_relics::all_buff_relics()
}

static BUFF_RELIC_MAP: LazyLock<HashMap<String, BuffSource>> = LazyLock::new(|| {
    buff_relics::all_buff_relics()
        .into_iter()
        .map(|br| (br.id.clone(), br))
        .collect()
});

/// 按 ID 查找辅助遗器
pub fn find_buff_relic(id: &str) -> Result<&'static BuffSource, CalcError> {
    BUFF_RELIC_MAP
        .get(id)
        .ok_or_else(|| CalcError::BuffSourceNotFound { id: id.to_string() })
}

/// 按 ID 查找辅助遗器（返回 Option）
pub fn get_buff_relic(id: &str) -> Option<&'static BuffSource> {
    BUFF_RELIC_MAP.get(id)
}

// ====== 诗篇查找 ======

/// 返回所有诗篇配置
pub fn all_poems() -> Vec<PoemConfig> {
    poems::all_poems()
}

static POEM_MAP: LazyLock<HashMap<String, PoemConfig>> = LazyLock::new(|| {
    poems::all_poems()
        .into_iter()
        .map(|p| (p.id.clone(), p))
        .collect()
});

/// 按 ID 查找诗篇
pub fn find_poem(id: &str) -> Result<&'static PoemConfig, CalcError> {
    POEM_MAP
        .get(id)
        .ok_or_else(|| CalcError::PoemNotFound { id: id.to_string() })
}

/// 按 ID 查找诗篇（返回 Option）
pub fn get_poem(id: &str) -> Option<&'static PoemConfig> {
    POEM_MAP.get(id)
}

/// 黄金裔角色名列表
pub const GOLDEN_ELDERS: &[&str] = poems::GOLDEN_ELDERS;

// ====== 重新导出常用函数 ======

pub use buffs::{qianyi_blade, tosaka_rin};
pub use characters::{archer, bai_e};
pub use extra_skills::extra_skills_for;
pub use light_cones::{dawn_burns, ideal_burning_hell};
pub use relics::fixed_main_stats as relics_fixed_main_stats;
pub use relics::main_stat_options as relics_main_stat_options;
pub use relics::{fairy_paradise, genius_stars, sea_captain};
