use serde::{Deserialize, Serialize};
use thiserror::Error;

/// 计算器错误——细粒度，每个出错场景一个 variant
#[derive(Error, Debug, Clone, Serialize, Deserialize)]
pub enum CalcError {
    #[error("角色未找到: {id}")]
    CharacterNotFound { id: String },

    #[error("光锥未找到: {id}")]
    LightConeNotFound { id: String },

    #[error("遗器套装未找到: {id}")]
    RelicSetNotFound { id: String },

    #[error("Buff 未找到: {id}")]
    BuffNotFound { id: String },

    #[error("Buff 来源未找到: {id}")]
    BuffSourceNotFound { id: String },

    #[error("诗篇未找到: {id}")]
    PoemNotFound { id: String },

    #[error("辅助面板未找到: {name}")]
    SupportPanelNotFound { name: String },

    #[error("无效的乘数 {value}: {reason}")]
    InvalidMultiplier { value: f64, reason: String },

    #[error("词条溢出: 已分配 {allocated}，总数 {total}")]
    SubstatOverflow { allocated: usize, total: usize },

    #[error("敌人等级不能为零")]
    EnemyLevelZero,

    #[error("不支持的伤害类型: {damage_type}")]
    UnsupportedDamageType { damage_type: String },

    #[error("主词条未找到: 槽位 {slot}")]
    MainStatNotFound { slot: String },

    #[error("序列化失败: {0}")]
    SerializeError(String),

    #[error("反序列化失败: {0}")]
    DeserializeError(String),

    #[error("版本不兼容: 文件版本 {found}，当前版本 {expected}")]
    IncompatibleVersion { found: u32, expected: u32 },

    #[error("无效输入 — {field} = {value}: {reason}")]
    InvalidInput {
        field: String,
        value: String,
        reason: String,
    },
}
