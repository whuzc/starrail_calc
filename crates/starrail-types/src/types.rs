use serde::{Deserialize, Serialize};
use std::fmt;

// ====== 核心枚举 ======

/// 技能标签
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SkillTag {
    /// 全伤害（buff 通配符——匹配所有技能标签，但伤害类型过滤排除欢愉/击破/超击破）
    AllDamage,
    /// 普攻
    Basic,
    /// 战技
    Skill,
    /// 终结技
    Ultimate,
    /// 追加攻击
    FollowUp,
    /// 天赋
    Talent,
    /// 秘技
    Technique,
    /// 欢愉技
    Delight,
}

impl fmt::Display for SkillTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SkillTag::AllDamage => write!(f, "全伤害"),
            SkillTag::Basic => write!(f, "普通攻击"),
            SkillTag::Skill => write!(f, "战技"),
            SkillTag::Ultimate => write!(f, "终结技"),
            SkillTag::FollowUp => write!(f, "追加攻击"),
            SkillTag::Talent => write!(f, "天赋"),
            SkillTag::Technique => write!(f, "秘技"),
            SkillTag::Delight => write!(f, "欢愉技"),
        }
    }
}

/// 伤害类型——决定使用哪条伤害公式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DamageType {
    /// 直伤
    Direct,
    /// 持续伤害
    Dot,
    /// 击破伤害
    Break,
    /// 超击破
    SuperBreak,
    /// 欢愉伤害
    Delight,
}

impl fmt::Display for DamageType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DamageType::Direct => write!(f, "直伤"),
            DamageType::Dot => write!(f, "持续伤害"),
            DamageType::Break => write!(f, "击破伤害"),
            DamageType::SuperBreak => write!(f, "超击破"),
            DamageType::Delight => write!(f, "欢愉伤害"),
        }
    }
}

/// 基础属性类型——技能伤害基于哪种属性计算
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BaseStatType {
    /// 攻击力
    Attack,
    /// 生命上限
    MaxHp,
    /// 等级系数
    LevelCoefficient,
}

impl fmt::Display for BaseStatType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BaseStatType::Attack => write!(f, "攻击力"),
            BaseStatType::MaxHp => write!(f, "生命上限"),
            BaseStatType::LevelCoefficient => write!(f, "等级系数"),
        }
    }
}

/// 元素属性
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ElementType {
    Physical,  // 物理
    Fire,      // 火
    Ice,       // 冰
    Lightning, // 雷
    Wind,      // 风
    Quantum,   // 量子
    Imaginary, // 虚数
}

impl fmt::Display for ElementType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ElementType::Physical => write!(f, "物理"),
            ElementType::Fire => write!(f, "火"),
            ElementType::Ice => write!(f, "冰"),
            ElementType::Lightning => write!(f, "雷"),
            ElementType::Wind => write!(f, "风"),
            ElementType::Quantum => write!(f, "量子"),
            ElementType::Imaginary => write!(f, "虚数"),
        }
    }
}

/// 角色命途，用于表达只对特定命途输出角色生效的辅助效果。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PathType {
    Destruction,
    Hunt,
    Erudition,
    Harmony,
    Nihility,
    Preservation,
    Abundance,
    Remembrance,
    Emanator,
    Unknown,
}

impl fmt::Display for PathType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PathType::Destruction => write!(f, "毁灭"),
            PathType::Hunt => write!(f, "巡猎"),
            PathType::Erudition => write!(f, "智识"),
            PathType::Harmony => write!(f, "同谐"),
            PathType::Nihility => write!(f, "虚无"),
            PathType::Preservation => write!(f, "存护"),
            PathType::Abundance => write!(f, "丰饶"),
            PathType::Remembrance => write!(f, "记忆"),
            PathType::Emanator => write!(f, "使令"),
            PathType::Unknown => write!(f, "未知"),
        }
    }
}

/// Buff 效果类型——applyEffectToPanel 的唯一映射来源
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuffEffectType {
    AttackFlat,
    AttackPercent,
    HpFlat,
    HpPercent,
    DefPercent,
    CritRate,
    CritDmg,
    Speed,
    DamageBonus,
    SkillDamage,
    UltimateDamage,
    FollowUpDamage,
    BasicDamage,
    ResistPenetration,
    ResistanceReduction,
    DefReduction,
    DefIgnore,
    Vulnerability,
    RealDamage,
    BreakEffect,
    SuperBreakMultiplier,
    LaughPoints,
    GoodShow,
    SkillCritDmg,
    SkillDefIgnore,
    SkillFinalMultiplier,
}

impl fmt::Display for BuffEffectType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BuffEffectType::AttackFlat => write!(f, "攻击固定值"),
            BuffEffectType::AttackPercent => write!(f, "攻击百分比"),
            BuffEffectType::HpFlat => write!(f, "生命固定值"),
            BuffEffectType::HpPercent => write!(f, "生命百分比"),
            BuffEffectType::DefPercent => write!(f, "防御百分比"),
            BuffEffectType::CritRate => write!(f, "暴击率"),
            BuffEffectType::CritDmg => write!(f, "暴击伤害"),
            BuffEffectType::Speed => write!(f, "速度"),
            BuffEffectType::DamageBonus => write!(f, "属性增伤"),
            BuffEffectType::SkillDamage => write!(f, "战技增伤"),
            BuffEffectType::UltimateDamage => write!(f, "终结技增伤"),
            BuffEffectType::FollowUpDamage => write!(f, "追加攻击增伤"),
            BuffEffectType::BasicDamage => write!(f, "普攻增伤"),
            BuffEffectType::ResistPenetration => write!(f, "抗性穿透"),
            BuffEffectType::ResistanceReduction => write!(f, "抗性降低"),
            BuffEffectType::DefReduction => write!(f, "防御减免"),
            BuffEffectType::DefIgnore => write!(f, "防御无视"),
            BuffEffectType::Vulnerability => write!(f, "易伤"),
            BuffEffectType::RealDamage => write!(f, "真实伤害"),
            BuffEffectType::BreakEffect => write!(f, "击破特攻"),
            BuffEffectType::SuperBreakMultiplier => write!(f, "超击破倍率"),
            BuffEffectType::LaughPoints => write!(f, "笑点"),
            BuffEffectType::GoodShow => write!(f, "好活"),
            BuffEffectType::SkillCritDmg => write!(f, "战技暴击伤害"),
            BuffEffectType::SkillDefIgnore => write!(f, "战技防御无视"),
            BuffEffectType::SkillFinalMultiplier => write!(f, "战技最终倍率"),
        }
    }
}

/// 主词条类型（遗器槽位对应）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MainStatType {
    HpFlat,
    AtkFlat,
    HpPercent,
    AtkPercent,
    DefPercent,
    CritRate,
    CritDmg,
    Speed,
    DamageBonus,
    BreakEffect,
    EnergyRegen,
    HealingBonus,
}

impl fmt::Display for MainStatType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MainStatType::HpFlat => write!(f, "HP固定"),
            MainStatType::AtkFlat => write!(f, "ATK固定"),
            MainStatType::HpPercent => write!(f, "HP百分比"),
            MainStatType::AtkPercent => write!(f, "ATK百分比"),
            MainStatType::DefPercent => write!(f, "DEF百分比"),
            MainStatType::CritRate => write!(f, "暴击率"),
            MainStatType::CritDmg => write!(f, "暴击伤害"),
            MainStatType::Speed => write!(f, "速度"),
            MainStatType::DamageBonus => write!(f, "属性增伤"),
            MainStatType::BreakEffect => write!(f, "击破特攻"),
            MainStatType::EnergyRegen => write!(f, "能量恢复效率"),
            MainStatType::HealingBonus => write!(f, "治疗加成"),
        }
    }
}

// ====== 词条数值表 ======
// 词条数值查找函数见 substat::get_substat_value()
