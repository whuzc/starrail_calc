import type {
  BuffEffect,
  BuffEffectType,
  DamageType,
  ElementType,
  MainStatType,
  RelicCondition,
  RelicSlot,
  SkillTag,
  SubstatQuality,
  SubstatTypeEnum,
} from './types';

export const ELEMENT_LABELS: Record<ElementType, string> = {
  Physical: '物理',
  Fire: '火',
  Ice: '冰',
  Lightning: '雷',
  Wind: '风',
  Quantum: '量子',
  Imaginary: '虚数',
};

export const ELEMENT_CLASS: Record<ElementType, string> = {
  Physical: 'physical',
  Fire: 'fire',
  Ice: 'ice',
  Lightning: 'lightning',
  Wind: 'wind',
  Quantum: 'quantum',
  Imaginary: 'imaginary',
};

export const SKILL_LABELS: Record<SkillTag, string> = {
  AllDamage: '全伤害',
  Basic: '普攻',
  Skill: '战技',
  Ultimate: '终结技',
  FollowUp: '追加攻击',
  Talent: '天赋',
  Technique: '秘技',
  Delight: '欢愉技',
};

export const DAMAGE_LABELS: Record<DamageType, string> = {
  Direct: '直伤',
  Dot: '持续伤害',
  Break: '击破伤害',
  SuperBreak: '超击破',
  Delight: '欢愉伤害',
};

export const EFFECT_LABELS: Record<BuffEffectType, string> = {
  AttackFlat: '攻击固定值',
  AttackPercent: '攻击百分比',
  HpFlat: '生命固定值',
  HpPercent: '生命百分比',
  DefPercent: '防御百分比',
  CritRate: '暴击率',
  CritDmg: '暴击伤害',
  Speed: '速度',
  DamageBonus: '属性增伤',
  SkillDamage: '战技增伤',
  UltimateDamage: '终结技增伤',
  FollowUpDamage: '追加攻击增伤',
  BasicDamage: '普攻增伤',
  ResistPenetration: '抗性穿透',
  ResistanceReduction: '抗性降低',
  DefReduction: '防御减免',
  DefIgnore: '防御无视',
  Vulnerability: '易伤',
  RealDamage: '真实伤害',
  BreakEffect: '击破特攻',
  SuperBreakMultiplier: '超击破倍率',
  LaughPoints: '笑点',
  GoodShow: '好活',
  SkillCritDmg: '战技暴击伤害',
  SkillDefIgnore: '战技防御无视',
  SkillFinalMultiplier: '战技最终倍率',
};

export const MAIN_STAT_LABELS: Record<MainStatType, string> = {
  HpFlat: '生命值',
  AtkFlat: '攻击力',
  HpPercent: '生命值%',
  AtkPercent: '攻击力%',
  DefPercent: '防御力%',
  CritRate: '暴击率',
  CritDmg: '暴击伤害',
  Speed: '速度',
  DamageBonus: '属性增伤',
  BreakEffect: '击破特攻',
  EnergyRegen: '能量恢复效率',
  HealingBonus: '治疗加成',
};

export const SLOT_LABELS: Record<RelicSlot, string> = {
  Head: '头部',
  Hands: '手部',
  Body: '身体',
  Feet: '鞋',
  Sphere: '球',
  Rope: '绳',
};

export const SLOT_DATA_KEYS: Record<RelicSlot, string> = {
  Head: '头',
  Hands: '手',
  Body: '身体',
  Feet: '鞋',
  Sphere: '球',
  Rope: '绳',
};

export const SUBSTAT_LABELS: Record<SubstatTypeEnum, string> = {
  CritRate: '暴击率',
  CritDmg: '暴击伤害',
  AtkPercent: '攻击百分比',
  HpPercent: '生命百分比',
  DefPercent: '防御百分比',
  Speed: '速度',
  BreakEffect: '击破特攻',
  EffectHitRate: '效果命中',
};

export const QUALITY_LABELS: Record<SubstatQuality, string> = {
  Average: '普通',
  High: '优秀',
  Max: '极品',
};

const FLAT_EFFECTS = new Set<BuffEffectType>(['AttackFlat', 'HpFlat', 'Speed', 'LaughPoints']);

export function formatEffect(effect: BuffEffect): string {
  const value = FLAT_EFFECTS.has(effect.effect_type)
    ? Math.round(effect.value).toLocaleString('zh-CN')
    : `${(effect.value * 100).toFixed(1)}%`;
  const atmosphere = effect.atmosphere_value
    ? ` + 气氛值×${(effect.atmosphere_value * 100).toFixed(1)}%`
    : '';
  const energy = effect.energy_cap_value
    ? ` + 能量上限×${(effect.energy_cap_value * 100).toFixed(1)}%`
    : '';
  return `${EFFECT_LABELS[effect.effect_type]} +${value}${atmosphere}${energy}`;
}

export function formatMainStat(type: MainStatType, value: number): string {
  if (type === 'Speed' || type === 'HpFlat' || type === 'AtkFlat') {
    return `${MAIN_STAT_LABELS[type]} +${Math.round(value)}`;
  }
  return `${MAIN_STAT_LABELS[type]} +${(value * 100).toFixed(1)}%`;
}

export function formatRelicCondition(condition: RelicCondition): string {
  if (condition.type === 'TargetHasWeakness') {
    return `目标拥有${ELEMENT_LABELS[condition.element]}弱点时`;
  }
  return '满足条件时';
}
