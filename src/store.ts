import { create } from 'zustand';
import type {
  BalanceResult,
  CalculationResult,
  CharacterConfig,
  DataIndex,
  ElementType,
  EnemyConfig,
  LightConeConfig,
  RelicConfig,
  SavedPlan,
  SubstatConfig,
  SupportPanel,
} from './types';
import { balanceSubstats, calculateDamage, loadAllData } from './api';

interface CalculatorState {
  dataIndex: DataIndex | null;
  dataLoaded: boolean;
  loadError: string | null;

  character: CharacterConfig | null;
  lightCone: LightConeConfig | null;
  relicConfig: RelicConfig;
  substatConfig: SubstatConfig;
  enabledBuffIds: string[];
  enabledBuffSourceIds: string[];
  buffStacks: Record<string, number>;
  enabledEidolonIds: string[];
  selectedPoems: string[];
  enemyConfig: EnemyConfig;
  supportPanels: SupportPanel[];

  calculationResult: CalculationResult | null;
  balanceResult: BalanceResult | null;
  isCalculating: boolean;
  actionError: string | null;

  loadData: () => Promise<void>;
  setCharacterById: (id: string | null) => void;
  setLightConeById: (id: string | null) => void;
  toggleEidolon: (id: string) => void;
  setRelicConfig: (config: Partial<RelicConfig>) => void;
  setSubstatConfig: (config: Partial<SubstatConfig>) => void;
  toggleBuff: (id: string) => void;
  toggleBuffSource: (id: string) => void;
  setBuffStack: (key: string, count: number) => void;
  togglePoem: (id: string) => void;
  setEnemyConfig: (config: Partial<EnemyConfig>) => void;
  setSupportPanels: (panels: SupportPanel[]) => void;
  balance: () => Promise<void>;
  calculate: () => Promise<void>;
  createPlan: () => SavedPlan;
  restorePlan: (plan: Partial<SavedPlan>) => void;
  clearActionError: () => void;
}

const defaultEnemy: EnemyConfig = {
  level: 90,
  weaknesses: [],
  resistances: {},
  toughness_state: 'Intact',
};

const defaultRelic: RelicConfig = {
  four_piece_set: null,
  two_piece_set: null,
  main_stats: {},
};

const defaultSubstats: SubstatConfig = {
  total_count: 25,
  valid_types: ['CritRate', 'CritDmg', 'AtkPercent'],
  quality: 'Average',
};

const invalidate = {
  balanceResult: null,
  calculationResult: null,
  actionError: null,
};

function errorText(error: unknown): string {
  if (typeof error === 'string') return error;
  if (error instanceof Error) return error.message;
  return '操作失败';
}

export const useCalculatorStore = create<CalculatorState>((set, get) => ({
  dataIndex: null,
  dataLoaded: false,
  loadError: null,
  character: null,
  lightCone: null,
  relicConfig: defaultRelic,
  substatConfig: defaultSubstats,
  enabledBuffIds: [],
  enabledBuffSourceIds: [],
  buffStacks: {},
  enabledEidolonIds: [],
  selectedPoems: [],
  enemyConfig: defaultEnemy,
  supportPanels: [],
  calculationResult: null,
  balanceResult: null,
  isCalculating: false,
  actionError: null,

  loadData: async () => {
    try {
      const dataIndex = await loadAllData();
      set({ dataIndex, dataLoaded: true, loadError: null });
    } catch (error) {
      set({ dataLoaded: false, loadError: errorText(error) });
      throw error;
    }
  },

  setCharacterById: (id) => {
    const character = id
      ? get().dataIndex?.characters.find((item) => item.id === id) ?? null
      : null;
    set({ character, enabledEidolonIds: [], ...invalidate });
  },

  setLightConeById: (id) => {
    const lightCone = id
      ? get().dataIndex?.light_cones.find((item) => item.id === id) ?? null
      : null;
    set({ lightCone, ...invalidate });
  },

  toggleEidolon: (id) => {
    const { character, enabledEidolonIds } = get();
    const eidolons = character?.eidolons;
    if (!eidolons) return;
    const index = eidolons.findIndex((eidolon) => eidolon.id === id);
    if (index < 0) return;

    const next = enabledEidolonIds.includes(id)
      ? enabledEidolonIds.filter(
          (enabledId) => eidolons.findIndex((eidolon) => eidolon.id === enabledId) < index,
        )
      : Array.from(
          new Set([
            ...enabledEidolonIds,
            ...eidolons.slice(0, index + 1).map((eidolon) => eidolon.id),
          ]),
        );
    set({ enabledEidolonIds: next, ...invalidate });
  },

  setRelicConfig: (config) =>
    set((state) => ({
      relicConfig: { ...state.relicConfig, ...config },
      ...invalidate,
    })),

  setSubstatConfig: (config) =>
    set((state) => ({
      substatConfig: { ...state.substatConfig, ...config },
      ...invalidate,
    })),

  toggleBuff: (id) =>
    set((state) => ({
      enabledBuffIds: state.enabledBuffIds.includes(id)
        ? state.enabledBuffIds.filter((item) => item !== id)
        : [...state.enabledBuffIds, id],
      calculationResult: null,
      actionError: null,
    })),

  toggleBuffSource: (id) =>
    set((state) => ({
      enabledBuffSourceIds: state.enabledBuffSourceIds.includes(id)
        ? state.enabledBuffSourceIds.filter((item) => item !== id)
        : [...state.enabledBuffSourceIds, id],
      calculationResult: null,
      actionError: null,
    })),

  setBuffStack: (key, count) =>
    set((state) => ({
      buffStacks: { ...state.buffStacks, [key]: Math.max(1, Math.floor(count)) },
      calculationResult: null,
      actionError: null,
    })),

  togglePoem: (id) =>
    set((state) => ({
      selectedPoems: state.selectedPoems.includes(id)
        ? state.selectedPoems.filter((item) => item !== id)
        : [...state.selectedPoems, id],
      ...invalidate,
    })),

  setEnemyConfig: (config) =>
    set((state) => ({
      enemyConfig: { ...state.enemyConfig, ...config },
      calculationResult: null,
      actionError: null,
    })),

  setSupportPanels: (supportPanels) =>
    set({ supportPanels, calculationResult: null, actionError: null }),

  balance: async () => {
    const state = get();
    if (!state.character) return;
    set({ isCalculating: true, actionError: null, calculationResult: null });
    try {
      const result = await balanceSubstats({
        character_id: state.character.id,
        light_cone_id: state.lightCone?.id ?? null,
        relic_config: state.relicConfig,
        substat_config: state.substatConfig,
        enabled_buff_ids: state.enabledBuffIds,
        enabled_buff_source_ids: state.enabledBuffSourceIds,
        enabled_eidolon_ids: state.enabledEidolonIds,
        buff_stacks: state.buffStacks,
        selected_poems: state.selectedPoems,
        enemy_config: state.enemyConfig,
        support_panels: state.supportPanels,
      });
      set({ balanceResult: result });
    } catch (error) {
      set({ actionError: errorText(error) });
    } finally {
      set({ isCalculating: false });
    }
  },

  calculate: async () => {
    const state = get();
    if (!state.character || !state.balanceResult) return;
    set({ isCalculating: true, actionError: null });
    try {
      const result = await calculateDamage({
        character_id: state.character.id,
        balanced_panel: state.balanceResult.final_panel,
        enabled_buff_ids: state.enabledBuffIds,
        enabled_buff_source_ids: state.enabledBuffSourceIds,
        enabled_eidolon_ids: state.enabledEidolonIds,
        buff_stacks: state.buffStacks,
        selected_poems: state.selectedPoems,
        enemy_config: state.enemyConfig,
        support_panels: state.supportPanels,
      });
      set({ calculationResult: result });
    } catch (error) {
      set({ actionError: errorText(error) });
    } finally {
      set({ isCalculating: false });
    }
  },

  createPlan: () => {
    const state = get();
    return {
      version: 2,
      timestamp: Date.now(),
      character_id: state.character?.id ?? null,
      light_cone_id: state.lightCone?.id ?? null,
      relic_config: state.relicConfig,
      substat_config: state.substatConfig,
      enabled_buff_ids: state.enabledBuffIds,
      enabled_buff_source_ids: state.enabledBuffSourceIds,
      enabled_eidolon_ids: state.enabledEidolonIds,
      buff_stacks: state.buffStacks,
      selected_poems: state.selectedPoems,
      enemy_config: state.enemyConfig,
      support_panels: state.supportPanels,
      calculation_result: state.calculationResult,
      balance_result: state.balanceResult,
    };
  },

  restorePlan: (plan) => {
    const dataIndex = get().dataIndex;
    const character = plan.character_id
      ? dataIndex?.characters.find((item) => item.id === plan.character_id) ?? null
      : null;
    const lightCone = plan.light_cone_id
      ? dataIndex?.light_cones.find((item) => item.id === plan.light_cone_id) ?? null
      : null;
    set({
      character,
      lightCone,
      relicConfig: plan.relic_config ?? defaultRelic,
      substatConfig: plan.substat_config ?? defaultSubstats,
      enabledBuffIds: plan.enabled_buff_ids ?? [],
      enabledBuffSourceIds: plan.enabled_buff_source_ids ?? [],
      enabledEidolonIds: plan.enabled_eidolon_ids ?? [],
      buffStacks: plan.buff_stacks ?? {},
      selectedPoems: plan.selected_poems ?? [],
      enemyConfig: plan.enemy_config ?? defaultEnemy,
      supportPanels: (plan.support_panels ?? []).map((panel) => ({
        ...panel,
        atmosphere: panel.atmosphere ?? 0,
      })),
      balanceResult: plan.balance_result ?? null,
      calculationResult: plan.calculation_result ?? null,
      actionError: null,
    });
  },

  clearActionError: () => set({ actionError: null }),
}));

export const ELEMENTS: ElementType[] = [
  'Physical',
  'Fire',
  'Ice',
  'Lightning',
  'Wind',
  'Quantum',
  'Imaginary',
];
