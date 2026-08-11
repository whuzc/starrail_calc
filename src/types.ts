// ====== 核心枚举 ======

export type SkillTag = 'AllDamage' | 'Basic' | 'Skill' | 'Ultimate' | 'FollowUp' | 'Talent' | 'Technique' | 'Delight';

export type DamageType = 'Direct' | 'Dot' | 'Break' | 'SuperBreak' | 'Delight';

export type BaseStatType = 'Attack' | 'MaxHp' | 'LevelCoefficient';

export type ElementType = 'Physical' | 'Fire' | 'Ice' | 'Lightning' | 'Wind' | 'Quantum' | 'Imaginary';

export type PathType =
  | 'Destruction'
  | 'Hunt'
  | 'Erudition'
  | 'Harmony'
  | 'Nihility'
  | 'Preservation'
  | 'Abundance'
  | 'Remembrance'
  | 'Emanator'
  | 'Unknown';

export type BuffEffectType =
  | 'AttackFlat'
  | 'AttackPercent'
  | 'HpFlat'
  | 'HpPercent'
  | 'DefPercent'
  | 'CritRate'
  | 'CritDmg'
  | 'Speed'
  | 'DamageBonus'
  | 'SkillDamage'
  | 'UltimateDamage'
  | 'FollowUpDamage'
  | 'BasicDamage'
  | 'ResistPenetration'
  | 'ResistanceReduction'
  | 'DefReduction'
  | 'DefIgnore'
  | 'Vulnerability'
  | 'RealDamage'
  | 'BreakEffect'
  | 'SuperBreakMultiplier'
  | 'LaughPoints'
  | 'GoodShow'
  | 'SkillCritDmg'
  | 'SkillDefIgnore'
  | 'SkillFinalMultiplier';

export type MainStatType =
  | 'HpFlat'
  | 'AtkFlat'
  | 'HpPercent'
  | 'AtkPercent'
  | 'DefPercent'
  | 'CritRate'
  | 'CritDmg'
  | 'Speed'
  | 'DamageBonus'
  | 'BreakEffect'
  | 'EnergyRegen'
  | 'HealingBonus';

export type RelicSlot = 'Head' | 'Hands' | 'Body' | 'Feet' | 'Sphere' | 'Rope';

export type SourceStat = 'Attack' | 'CritDmg' | 'MaxHp';

export type TargetType = 'Single' | 'Blast' | 'Aoe' | 'AoeSplit' | 'Bounce';

export type SubstatTypeEnum =
  | 'CritRate'
  | 'CritDmg'
  | 'AtkPercent'
  | 'HpPercent'
  | 'DefPercent'
  | 'Speed'
  | 'BreakEffect'
  | 'EffectHitRate';

export type SubstatQuality = 'Average' | 'High' | 'Max';

export type ToughnessState = 'Intact' | 'Broken';

// ====== 数据结构 ======

export interface BuffEffect {
  effect_type: BuffEffectType;
  value: number;
  /** 气氛值缩放：每点气氛值追加的数值（如 0.005 = 每点气氛值 +0.5%） */
  atmosphere_value?: number | null;
  /** 能量上限缩放：每点能量上限追加的数值（如 0.002 = 每点 +0.2%） */
  energy_cap_value?: number | null;
  /** 能量上限阈值：低于此值不生效 */
  energy_cap_threshold?: number | null;
  /** 能量上限缩放的封顶值 */
  energy_cap_max?: number | null;
  /** 仅当能量上限为 0 的目标生效 */
  energy_cap_zero_only?: boolean | null;
}

export interface BuffSourceBased {
  source_stat: SourceStat;
  ratio: number;
  flat_bonus: number;
  /** 气氛值缩放：每点气氛值追加到 ratio 的数值 */
  atmosphere_ratio?: number | null;
}

export interface BuffEntry {
  id: string;
  name: string;
  description: string;
  tags: SkillTag[];
  damage_types: DamageType[];
  effects: BuffEffect[];
  condition_description?: string | null;
  is_conditional: boolean;
  enabled: boolean;
  source_based?: BuffSourceBased | null;
  source_name?: string | null;
  max_stack?: number | null;
  /** 气氛值上限提升（如命座2：+20 点气氛值上限） */
  atmosphere_cap_bonus?: number | null;
}

export interface BuffSource {
  id: string;
  name: string;
  category?: string | null;
  /** 气氛值上限（存在时该来源的角色面板需要设置气氛值） */
  atmosphere_cap?: number | null;
  buffs: BuffEntry[];
}

export interface PoemExtraHit {
  count: number;
  multiplier: number;
}

export interface PoemConfig {
  id: string;
  name: string;
  effects: BuffEffect[];
  gold_spawn_ids?: string[] | null;
  extra_multiplier?: number | null;
  extra_count?: number | null;
}

export interface CharacterBaseStats {
  base_attack: number;
  base_hp: number;
  base_def: number;
  base_speed: number;
  base_crit_rate: number;
  base_crit_dmg: number;
  /** 能量上限（如 120；0 = 无能量系统，供部分辅助 buff 缩放用） */
  energy_cap: number;
}

export interface Eidolon {
  id: string;
  name: string;
  description: string;
  effects: BuffEffect[];
}

export interface HitEntry {
  id: string;
  label: string;
  damage_type: DamageType;
  base_stat_type: BaseStatType;
  multiplier: number;
  target_type: TargetType;
  target_count: number;
  final_multiplier?: number | null;
  /** 命中段额外增伤，计入普通增伤区，而非独立乘区 */
  damage_bonus?: number | null;
  delight_multiplier?: number | null;
  joy_degree?: number | null;
  laugh_points?: number | null;
  good_show?: number | null;
  zengxiao?: number | null;
}

export interface SkillEntry {
  id: string;
  name: string;
  tag: SkillTag;
  hits: HitEntry[];
}

export interface CharacterConfig {
  id: string;
  name: string;
  element: ElementType;
  path: PathType;
  level: number;
  base_stats: CharacterBaseStats;
  skills: SkillEntry[];
  self_buffs: BuffEffect[];
  eidolons?: Eidolon[] | null;
}

export interface LightConeConfig {
  id: string;
  name: string;
  base_attack: number;
  base_hp: number;
  base_def: number;
  effects: BuffEffect[];
}

export interface MainStatOption {
  stat_type: MainStatType;
  value: number;
}

export interface RelicConfig {
  main_stats: Partial<Record<RelicSlot, MainStatOption>>;
  four_piece_set?: string | null;
  two_piece_set?: string | null;
}

export interface RelicSetConfig {
  id: string;
  name: string;
  /** 二件套效果（可选——个别套装无二件套效果） */
  two_piece?: BuffEffect | null;
  /** 四件套效果（可选——二件套遗器无四件效果；一套可含多个效果） */
  four_piece?: BuffEffect[] | null;
  conditional_four_piece?: ConditionalRelicEffect[] | null;
}

export type RelicCondition = {
  type: 'TargetHasWeakness';
  element: ElementType;
};

export interface ConditionalRelicEffect {
  condition: RelicCondition;
  effect: BuffEffect;
}

export interface EnemyConfig {
  level: number;
  weaknesses: ElementType[];
  resistances: Partial<Record<ElementType, number>>;
  toughness_state: ToughnessState;
}

export interface SubstatConfig {
  total_count: number;
  valid_types: SubstatTypeEnum[];
  quality: SubstatQuality;
  manual_allocation?: Record<SubstatTypeEnum, number> | null;
}

export interface FinalPanel {
  base_attack: number;
  base_hp: number;
  base_def: number;
  base_speed: number;
  attack: number;
  hp: number;
  def: number;
  speed: number;
  crit_rate: number;
  crit_dmg: number;
  damage_bonus: number;
  resist_penetration: number;
  resistance_reduction: number;
  def_reduction: number;
  def_ignore: number;
  conditional_def_ignore?: Partial<Record<ElementType, number>>;
  skill_crit_dmg: Partial<Record<SkillTag, number>>;
  skill_def_ignore: Partial<Record<SkillTag, number>>;
  skill_damage_bonus: Partial<Record<SkillTag, number>>;
  skill_final_multiplier?: Partial<Record<SkillTag, number>>;
  vulnerability: number;
  real_damage: number;
  break_effect: number;
  super_break_multiplier: number;
  /** 能量上限（角色固有属性，供部分辅助 buff 缩放用；0 = 无能量系统） */
  energy_cap: number;
  delight_multiplier: number;
  joy_degree: number;
  laugh_points: number;
  good_show: number;
  zengxiao: number;
}

export interface SupportPanel {
  name: string;
  attack: number;
  crit_dmg: number;
  max_hp: number;
  /** 气氛值（0~上限；上限由 BuffSource.atmosphere_cap + 命座 atmosphere_cap_bonus 决定） */
  atmosphere?: number;
}

export interface MultiplierBreakdown {
  base_attack: number;
  multiplier_pct: number;
  damage_bonus: number;
  crit_rate: number;
  crit_dmg: number;
  defense_multiplier: number;
  resistance_multiplier: number;
  toughness_multiplier: number;
  vulnerability_multiplier: number;
  real_damage_multiplier: number;
  final_multiplier: number;
  level_coefficient?: number | null;
  break_effect?: number | null;
  super_break_multiplier?: number | null;
  delight_multiplier?: number | null;
}

export interface HitResult {
  hit_id: string;
  label: string;
  damage: number;
  hits: number;
  total_damage: number;
  formula_breakdown: string;
  multiplier_breakdown?: MultiplierBreakdown | null;
}

export interface SkillResult {
  skill_id: string;
  skill_name: string;
  total_damage: number;
  hit_results: HitResult[];
}

export interface CalculationResult {
  final_panel: FinalPanel;
  skill_results: SkillResult[];
}

export interface SubstatAllocation {
  substat_type: SubstatTypeEnum;
  count: number;
  value_per_roll: number;
  total_value: number;
}

export interface BalanceResult {
  allocations: SubstatAllocation[];
  final_panel: FinalPanel;
  remaining_substats: number;
  details: string;
}

export interface SavedPlan {
  version?: number;
  timestamp?: number;
  character_id?: string | null;
  light_cone_id?: string | null;
  relic_config: RelicConfig;
  substat_config: SubstatConfig;
  enabled_buff_ids: string[];
  enabled_buff_source_ids: string[];
  enabled_eidolon_ids: string[];
  buff_stacks: Record<string, number>;
  selected_poems: string[];
  enemy_config: EnemyConfig;
  support_panels: SupportPanel[];
  calculation_result?: CalculationResult | null;
  balance_result?: BalanceResult | null;
}

export interface DataIndex {
  characters: CharacterConfig[];
  light_cones: LightConeConfig[];
  relic_sets: RelicSetConfig[];
  buff_sources: BuffSource[];
  buff_relics: BuffSource[];
  poems: PoemConfig[];
  golden_elders: string[];
  main_stat_options: Record<string, MainStatOption[]>;
  fixed_main_stats: Record<string, MainStatOption>;
}

export interface CalculateParams {
  character_id: string;
  balanced_panel: FinalPanel;
  enabled_buff_ids: string[];
  enabled_buff_source_ids: string[];
  enabled_eidolon_ids: string[];
  buff_stacks: Record<string, number>;
  selected_poems: string[];
  enemy_config: EnemyConfig;
  support_panels: SupportPanel[];
}

export interface BalanceParams {
  character_id: string;
  light_cone_id?: string | null;
  relic_config: RelicConfig;
  substat_config: SubstatConfig;
  enabled_buff_ids: string[];
  enabled_buff_source_ids: string[];
  enabled_eidolon_ids: string[];
  buff_stacks: Record<string, number>;
  selected_poems: string[];
  enemy_config: EnemyConfig;
  support_panels: SupportPanel[];
}
