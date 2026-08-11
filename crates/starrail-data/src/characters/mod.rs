mod archer;
mod bai_e;
pub use archer::archer;
pub use bai_e::bai_e;

use starrail_types::character::CharacterConfig;

/// 返回所有角色配置
pub fn all_characters() -> Vec<CharacterConfig> {
    vec![bai_e(), archer()]
}
