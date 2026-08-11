import { useMemo, useState } from 'react';
import {
  EFFECT_LABELS,
  ELEMENT_CLASS,
  ELEMENT_LABELS,
  MAIN_STAT_LABELS,
  QUALITY_LABELS,
  SLOT_DATA_KEYS,
  SLOT_LABELS,
  SUBSTAT_LABELS,
  formatEffect,
  formatMainStat,
  formatRelicCondition,
} from '../labels';
import { ELEMENTS, useCalculatorStore } from '../store';
import type {
  BuffSource,
  ElementType,
  MainStatType,
  PoemConfig,
  RelicSlot,
  SubstatQuality,
  SubstatTypeEnum,
  SupportPanel,
} from '../types';
import { SaveShare } from './SaveShare';

type ConfigTab = '角色' | '遗器' | '词条' | '辅助' | '敌人';

const CONFIG_TABS: ConfigTab[] = ['角色', '遗器', '词条', '辅助', '敌人'];
const OPTIONAL_SLOTS: RelicSlot[] = ['Body', 'Feet', 'Sphere', 'Rope'];
const ALL_SLOTS: RelicSlot[] = ['Head', 'Hands', ...OPTIONAL_SLOTS];
const SUBSTAT_TYPES: SubstatTypeEnum[] = [
  'CritRate',
  'CritDmg',
  'AtkPercent',
  'HpPercent',
  'DefPercent',
  'Speed',
  'BreakEffect',
  'EffectHitRate',
];

/** 该 buff 是否依赖辅助面板（sourceBased 换算或气氛值缩放） */
const usesSourcePanel = (buff: { source_based?: unknown; effects: { atmosphere_value?: number | null }[] }) =>
  Boolean(buff.source_based) || buff.effects.some((effect) => effect.atmosphere_value != null);

/** 辅助角色的气氛值上限 = 来源上限 + 已启用命座的氛围值上限加成 */
const atmosphereCap = (source: BuffSource, enabledBuffIds: string[]) => {
  const bonus = source.buffs
    .filter((buff) => enabledBuffIds.includes(buff.id))
    .reduce((sum, buff) => sum + (buff.atmosphere_cap_bonus ?? 0), 0);
  return (source.atmosphere_cap ?? 0) + bonus;
};

export function ConfigWorkspace() {
  const [tab, setTab] = useState<ConfigTab>('角色');

  return (
    <div className="column-shell glass-panel">
      <div className="column-heading">
        <span>
          <small>BUILD CONFIGURATION</small>
          <strong>配置方案</strong>
        </span>
        <span className="heading-dot" />
      </div>

      <div className="config-tabs">
        {CONFIG_TABS.map((item) => (
          <button
            key={item}
            className={tab === item ? 'active' : ''}
            onClick={() => setTab(item)}
          >
            {item}
          </button>
        ))}
      </div>

      <div className="column-scroll config-scroll">
        {tab === '角色' && <CharacterConfig />}
        {tab === '遗器' && <RelicConfig />}
        {tab === '词条' && <SubstatConfig />}
        {tab === '辅助' && <BuffConfig />}
        {tab === '敌人' && <EnemyConfig />}
      </div>

      <SaveShare />
    </div>
  );
}

function CharacterConfig() {
  const dataIndex = useCalculatorStore((state) => state.dataIndex)!;
  const character = useCalculatorStore((state) => state.character);
  const lightCone = useCalculatorStore((state) => state.lightCone);
  const enabledEidolonIds = useCalculatorStore((state) => state.enabledEidolonIds);
  const setCharacterById = useCalculatorStore((state) => state.setCharacterById);
  const setLightConeById = useCalculatorStore((state) => state.setLightConeById);
  const toggleEidolon = useCalculatorStore((state) => state.toggleEidolon);

  return (
    <div className="config-stack">
      <ConfigCard title="输出角色" subtitle="选择计算主体">
        <label className="field-label" htmlFor="character-select">角色</label>
        <select
          id="character-select"
          className="field-control"
          value={character?.id ?? ''}
          onChange={(event) => setCharacterById(event.target.value || null)}
        >
          <option value="">选择角色</option>
          {dataIndex.characters.map((item) => (
            <option key={item.id} value={item.id}>
              {item.name} · {ELEMENT_LABELS[item.element]}
            </option>
          ))}
        </select>

        {character && (
          <div className="character-summary animate-in">
            <span className={`element-badge ${ELEMENT_CLASS[character.element]}`}>
              {ELEMENT_LABELS[character.element]}
            </span>
            <span>Lv.{character.level}</span>
            <span>ATK {character.base_stats.base_attack}</span>
            <span>SPD {character.base_stats.base_speed}</span>
          </div>
        )}
      </ConfigCard>

      <ConfigCard title="输出光锥" subtitle="基础白值与常驻效果">
        <label className="field-label" htmlFor="light-cone-select">光锥</label>
        <select
          id="light-cone-select"
          className="field-control"
          value={lightCone?.id ?? ''}
          onChange={(event) => setLightConeById(event.target.value || null)}
        >
          <option value="">不装备光锥</option>
          {dataIndex.light_cones.map((item) => (
            <option key={item.id} value={item.id}>{item.name}</option>
          ))}
        </select>
        {lightCone && (
          <div className="effect-list compact animate-in">
            <span>ATK +{lightCone.base_attack}</span>
            <span>HP +{lightCone.base_hp}</span>
            <span>DEF +{lightCone.base_def}</span>
            {lightCone.effects.map((effect, index) => (
              <span key={`${effect.effect_type}-${index}`}>{formatEffect(effect)}</span>
            ))}
          </div>
        )}
      </ConfigCard>

      {character?.eidolons && character.eidolons.length > 0 && (
        <ConfigCard title="命座" subtitle="开启高命自动包含低命">
          <div className="eidolon-list">
            {character.eidolons.map((eidolon, index) => {
              const enabled = enabledEidolonIds.includes(eidolon.id);
              return (
                <button
                  key={eidolon.id}
                  className={`eidolon-card ${enabled ? 'active' : ''}`}
                  onClick={() => toggleEidolon(eidolon.id)}
                >
                  <span className="eidolon-index">{index + 1}</span>
                  <span>
                    <strong>{eidolon.name}</strong>
                    <small>{eidolon.description}</small>
                  </span>
                  <i>{enabled ? '已开启' : '关闭'}</i>
                </button>
              );
            })}
          </div>
        </ConfigCard>
      )}
    </div>
  );
}

function RelicConfig() {
  const dataIndex = useCalculatorStore((state) => state.dataIndex)!;
  const relicConfig = useCalculatorStore((state) => state.relicConfig);
  const setRelicConfig = useCalculatorStore((state) => state.setRelicConfig);
  const fourPieceSets = dataIndex.relic_sets.filter((set) => Boolean(set.four_piece));
  const twoPieceSets = dataIndex.relic_sets.filter(
    (set) => set.two_piece && set.id !== relicConfig.four_piece_set,
  );

  const setMainStat = (slot: RelicSlot, statType: string) => {
    const options = dataIndex.main_stat_options[SLOT_DATA_KEYS[slot]] ?? [];
    const selected = options.find((option) => option.stat_type === statType);
    const mainStats = { ...relicConfig.main_stats };
    if (selected) mainStats[slot] = selected;
    else delete mainStats[slot];
    setRelicConfig({ main_stats: mainStats });
  };

  return (
    <div className="config-stack">
      <ConfigCard title="套装组合" subtitle="四件套包含自身二件套效果">
        <label className="field-label" htmlFor="four-piece-select">四件套</label>
        <select
          id="four-piece-select"
          className="field-control"
          value={relicConfig.four_piece_set ?? ''}
          onChange={(event) => {
            const next = event.target.value || null;
            setRelicConfig({
              four_piece_set: next,
              two_piece_set: relicConfig.two_piece_set === next ? null : relicConfig.two_piece_set,
            });
          }}
        >
          <option value="">未选择</option>
          {fourPieceSets.map((set) => (
            <option key={set.id} value={set.id}>{set.name}</option>
          ))}
        </select>
        <RelicEffectSummary id={relicConfig.four_piece_set} fourPiece />

        <label className="field-label field-gap" htmlFor="two-piece-select">额外二件套</label>
        <select
          id="two-piece-select"
          className="field-control"
          value={relicConfig.two_piece_set ?? ''}
          onChange={(event) => setRelicConfig({ two_piece_set: event.target.value || null })}
        >
          <option value="">未选择</option>
          {twoPieceSets.map((set) => (
            <option key={set.id} value={set.id}>{set.name}</option>
          ))}
        </select>
        <RelicEffectSummary id={relicConfig.two_piece_set} />
      </ConfigCard>

      <ConfigCard title="主词条" subtitle="头部与手部使用固定满级数值">
        <div className="main-stat-list">
          {ALL_SLOTS.map((slot) => {
            const fixed = dataIndex.fixed_main_stats[SLOT_DATA_KEYS[slot]];
            const options = dataIndex.main_stat_options[SLOT_DATA_KEYS[slot]] ?? [];
            const selected = relicConfig.main_stats[slot];
            return (
              <div className="main-stat-row" key={slot}>
                <span>{SLOT_LABELS[slot]}</span>
                {fixed ? (
                  <strong>{formatMainStat(fixed.stat_type, fixed.value)}</strong>
                ) : (
                  <select
                    className="field-control small"
                    value={selected?.stat_type ?? ''}
                    onChange={(event) => setMainStat(slot, event.target.value)}
                  >
                    <option value="">未选择</option>
                    {options.map((option) => (
                      <option key={option.stat_type} value={option.stat_type}>
                        {formatMainStat(option.stat_type, option.value)}
                      </option>
                    ))}
                  </select>
                )}
              </div>
            );
          })}
        </div>
      </ConfigCard>
    </div>
  );
}

function RelicEffectSummary({ id, fourPiece = false }: { id?: string | null; fourPiece?: boolean }) {
  const set = useCalculatorStore((state) =>
    state.dataIndex?.relic_sets.find((item) => item.id === id),
  );
  if (!set) return null;
  return (
    <div className="selection-summary animate-in">
      <strong>{set.name}</strong>
      {set.two_piece && <span>{formatEffect(set.two_piece)}</span>}
      {fourPiece && set.four_piece?.map((effect, index) => (
        <span key={index}>{formatEffect(effect)}</span>
      ))}
      {fourPiece && set.conditional_four_piece?.map((conditional, index) => (
        <span key={`conditional-${index}`}>
          {formatRelicCondition(conditional.condition)}：{formatEffect(conditional.effect)}
        </span>
      ))}
    </div>
  );
}

function SubstatConfig() {
  const config = useCalculatorStore((state) => state.substatConfig);
  const setConfig = useCalculatorStore((state) => state.setSubstatConfig);

  return (
    <div className="config-stack">
      <ConfigCard title="有效词条" subtitle="原版配平算法优先补足暴击率">
        <div className="range-heading">
          <span>总词条数</span>
          <strong>{config.total_count}</strong>
        </div>
        <input
          className="range-control"
          type="range"
          min="0"
          max="50"
          value={config.total_count}
          onChange={(event) => setConfig({ total_count: Number(event.target.value) })}
        />
        <div className="chip-grid">
          {SUBSTAT_TYPES.map((type) => {
            const active = config.valid_types.includes(type);
            return (
              <button
                key={type}
                className={`choice-chip ${active ? 'active' : ''}`}
                onClick={() =>
                  setConfig({
                    valid_types: active
                      ? config.valid_types.filter((item) => item !== type)
                      : [...config.valid_types, type],
                  })
                }
              >
                {SUBSTAT_LABELS[type]}
              </button>
            );
          })}
        </div>
      </ConfigCard>

      <ConfigCard title="词条质量" subtitle="决定单条副属性的数值">
        <div className="segmented-control">
          {(['Average', 'High', 'Max'] as SubstatQuality[]).map((quality) => (
            <button
              key={quality}
              className={config.quality === quality ? 'active' : ''}
              onClick={() => setConfig({ quality })}
            >
              {QUALITY_LABELS[quality]}
            </button>
          ))}
        </div>
        <div className="quality-values">
          {config.valid_types.map((type) => (
            <span key={type}>{SUBSTAT_LABELS[type]}</span>
          ))}
        </div>
      </ConfigCard>
    </div>
  );
}

function BuffConfig() {
  const dataIndex = useCalculatorStore((state) => state.dataIndex)!;
  const enabledBuffIds = useCalculatorStore((state) => state.enabledBuffIds);
  const enabledSourceIds = useCalculatorStore((state) => state.enabledBuffSourceIds);
  const buffStacks = useCalculatorStore((state) => state.buffStacks);
  const selectedPoems = useCalculatorStore((state) => state.selectedPoems);
  const supportPanels = useCalculatorStore((state) => state.supportPanels);
  const toggleBuff = useCalculatorStore((state) => state.toggleBuff);
  const toggleSource = useCalculatorStore((state) => state.toggleBuffSource);
  const setBuffStack = useCalculatorStore((state) => state.setBuffStack);
  const togglePoem = useCalculatorStore((state) => state.togglePoem);
  const setSupportPanels = useCalculatorStore((state) => state.setSupportPanels);

  const [expandedSource, setExpandedSource] = useState<string | null>(null);
  const charSources = dataIndex.buff_sources.filter((source) => source.category === '角色辅助');
  const lightCones = dataIndex.buff_sources.filter((source) => source.category === '辅助光锥');
  const relic2p = dataIndex.buff_relics.filter((source) => source.category === '辅助遗器(二件套)');
  const relic4p = dataIndex.buff_relics.filter((source) => source.category === '辅助遗器(四件套)');

  const selectCharacterSource = (source: BuffSource) => {
    toggleSource(source.id);
    const poem = dataIndex.poems.find((item) => item.gold_spawn_ids?.includes(source.id));
    if (poem && !selectedPoems.includes(poem.id)) togglePoem(poem.id);
    if (
      source.buffs.some((buff) => usesSourcePanel(buff))
      && !supportPanels.some((panel) => panel.name === source.name)
    ) {
      setSupportPanels([
        ...supportPanels,
        { name: source.name, attack: 2500, crit_dmg: 200, max_hp: 6000, atmosphere: 0 },
      ]);
    }
  };

  const removeCharacterSource = (source: BuffSource) => {
    toggleSource(source.id);
    source.buffs.forEach((buff) => {
      if (enabledBuffIds.includes(buff.id)) toggleBuff(buff.id);
    });
    setSupportPanels(supportPanels.filter((panel) => panel.name !== source.name));
    if (expandedSource === source.id) setExpandedSource(null);
  };

  const toggleCharacterBuff = (source: BuffSource, buffId: string) => {
    const enabling = !enabledBuffIds.includes(buffId);
    toggleBuff(buffId);
    if (buffId === 'keli_nobility' && enabling && !enabledBuffIds.includes('keli_military_merit')) {
      toggleBuff('keli_military_merit');
    }
    if (buffId === 'keli_military_merit' && !enabling && enabledBuffIds.includes('keli_nobility')) {
      toggleBuff('keli_nobility');
    }

    const buff = source.buffs.find((item) => item.id === buffId);
    if (buff && usesSourcePanel(buff)) {
      if (enabling && !supportPanels.some((panel) => panel.name === source.name)) {
        setSupportPanels([
          ...supportPanels,
          { name: source.name, attack: 2500, crit_dmg: 200, max_hp: 6000, atmosphere: 0 },
        ]);
      } else if (!enabling) {
        const otherPanelUserActive = source.buffs.some(
          (item) =>
            item.id !== buffId && usesSourcePanel(item) && enabledBuffIds.includes(item.id),
        );
        if (!otherPanelUserActive) {
          setSupportPanels(supportPanels.filter((panel) => panel.name !== source.name));
        }
      }
    }
  };

  const totalLightCones = lightCones.reduce(
    (total, source) =>
      total + (enabledSourceIds.includes(source.id) ? buffStacks[`lc_${source.id}`] ?? 1 : 0),
    0,
  );

  const countRelics = (sources: BuffSource[]) =>
    sources.reduce((total, source) => {
      if (!enabledSourceIds.includes(source.id)) return total;
      const stackable = !source.buffs.some((buff) => buff.max_stack);
      return total + (stackable ? buffStacks[`relic_${source.id}`] ?? 1 : 1);
    }, 0);

  const relic2pCount = countRelics(relic2p);
  const relic4pCount = countRelics(relic4p);
  const sourcePanels = charSources.filter((source) =>
    source.buffs.some(
      (buff) => usesSourcePanel(buff) && enabledBuffIds.includes(buff.id),
    ),
  );

  const xilianPoemActive = charSources.some(
    (source) =>
      source.id === 'xilian'
      && source.buffs.some((buff) => enabledBuffIds.includes(buff.id)),
  );

  return (
    <div className="config-stack">
      <ConfigCard title="辅助角色" subtitle="添加角色后展开并勾选具体 Buff">
        {charSources
          .filter((source) => enabledSourceIds.includes(source.id))
          .map((source) => (
            <div className="support-card" key={source.id}>
              <button
                className="support-card-heading"
                onClick={() => setExpandedSource(expandedSource === source.id ? null : source.id)}
              >
                <span>
                  <strong>{source.name}</strong>
                  <small>
                    {source.buffs.filter((buff) => enabledBuffIds.includes(buff.id)).length}
                    /{source.buffs.length} 项生效
                  </small>
                </span>
                <i className={expandedSource === source.id ? 'expanded' : ''}>⌄</i>
              </button>
              <button
                className="remove-button"
                title={`移除${source.name}`}
                onClick={() => removeCharacterSource(source)}
              >
                ×
              </button>
              {expandedSource === source.id && (
                <div className="support-buff-list animate-expand">
                  {source.buffs.map((buff) => {
                    const active = enabledBuffIds.includes(buff.id);
                    return (
                      <label className={`buff-check ${active ? 'active' : ''}`} key={buff.id}>
                        <input
                          type="checkbox"
                          checked={active}
                          onChange={() => toggleCharacterBuff(source, buff.id)}
                        />
                        <span>
                          <strong>{buff.name}</strong>
                          <small>{buff.description}</small>
                          <em>
                            {buff.is_conditional ? '条件型' : '常规'}
                            {usesSourcePanel(buff) ? ' · 来源面板' : ''}
                            {buff.effects.some((effect) => effect.atmosphere_value != null) ? ' · 气氛值' : ''}
                          </em>
                        </span>
                      </label>
                    );
                  })}
                </div>
              )}
            </div>
          ))}
        <AddSourceSelect
          label="添加辅助角色"
          sources={charSources.filter((source) => !enabledSourceIds.includes(source.id))}
          onSelect={selectCharacterSource}
        />
      </ConfigCard>

      <ConfigCard title={`辅助光锥 ${totalLightCones}/3`} subtitle="同名光锥可叠加，队伍上限 3">
        {lightCones
          .filter((source) => enabledSourceIds.includes(source.id))
          .map((source) => (
            <StackSourceCard
              key={source.id}
              source={source}
              stack={buffStacks[`lc_${source.id}`] ?? 1}
              canIncrease={totalLightCones < 3}
              onChange={(count) => setBuffStack(`lc_${source.id}`, count)}
              onRemove={() => {
                toggleSource(source.id);
                setBuffStack(`lc_${source.id}`, 1);
              }}
            />
          ))}
        <AddSourceSelect
          label="添加辅助光锥"
          disabled={totalLightCones >= 3}
          sources={lightCones.filter((source) => !enabledSourceIds.includes(source.id))}
          onSelect={(source) => {
            toggleSource(source.id);
            setBuffStack(`lc_${source.id}`, 1);
          }}
        />
      </ConfigCard>

      <RelicSourceSection
        title={`辅助遗器 · 四件套 ${relic4pCount}/3`}
        sources={relic4p}
        total={relic4pCount}
        enabledSourceIds={enabledSourceIds}
        buffStacks={buffStacks}
        toggleSource={toggleSource}
        setBuffStack={setBuffStack}
      />

      <RelicSourceSection
        title={`辅助遗器 · 二件套 ${relic2pCount}/3`}
        sources={relic2p}
        total={relic2pCount}
        enabledSourceIds={enabledSourceIds}
        buffStacks={buffStacks}
        toggleSource={toggleSource}
        setBuffStack={setBuffStack}
      />

      {xilianPoemActive && <PoemSelector />}

      {sourcePanels.length > 0 && (
        <ConfigCard title="辅助面板" subtitle="用于来源属性 Buff 的数值换算">
          {sourcePanels.map((source) => {
            const panel = supportPanels.find((item) => item.name === source.name);
            if (!panel) return null;
            return (
              <SupportPanelInputs
                key={source.id}
                sourceName={source.name}
                panel={panel}
                atmosphereCap={atmosphereCap(source, enabledBuffIds)}
                onChange={(field, value) =>
                  setSupportPanels(
                    supportPanels.map((item) =>
                      item.name === source.name ? { ...item, [field]: value } : item,
                    ),
                  )
                }
              />
            );
          })}
        </ConfigCard>
      )}
    </div>
  );
}

function RelicSourceSection({
  title,
  sources,
  total,
  enabledSourceIds,
  buffStacks,
  toggleSource,
  setBuffStack,
}: {
  title: string;
  sources: BuffSource[];
  total: number;
  enabledSourceIds: string[];
  buffStacks: Record<string, number>;
  toggleSource: (id: string) => void;
  setBuffStack: (key: string, value: number) => void;
}) {
  return (
    <ConfigCard title={title} subtitle="可叠加套装使用数量控制">
      {sources
        .filter((source) => enabledSourceIds.includes(source.id))
        .map((source) => {
          const stackable = !source.buffs.some((buff) => buff.max_stack);
          return (
            <StackSourceCard
              key={source.id}
              source={source}
              stack={stackable ? buffStacks[`relic_${source.id}`] ?? 1 : 1}
              canIncrease={stackable && total < 3}
              stackable={stackable}
              onChange={(count) => setBuffStack(`relic_${source.id}`, count)}
              onRemove={() => {
                toggleSource(source.id);
                setBuffStack(`relic_${source.id}`, 1);
              }}
            />
          );
        })}
      <AddSourceSelect
        label="添加辅助遗器"
        disabled={total >= 3}
        sources={sources.filter((source) => !enabledSourceIds.includes(source.id))}
        onSelect={(source) => {
          toggleSource(source.id);
          setBuffStack(`relic_${source.id}`, 1);
        }}
      />
    </ConfigCard>
  );
}

function PoemSelector() {
  const dataIndex = useCalculatorStore((state) => state.dataIndex)!;
  const character = useCalculatorStore((state) => state.character);
  const enabledBuffIds = useCalculatorStore((state) => state.enabledBuffIds);
  const enabledSourceIds = useCalculatorStore((state) => state.enabledBuffSourceIds);
  const selectedPoems = useCalculatorStore((state) => state.selectedPoems);
  const togglePoem = useCalculatorStore((state) => state.togglePoem);
  const [expanded, setExpanded] = useState(false);

  if (!character) return null;
  const activeSupportIds = dataIndex.buff_sources
    .filter(
      (source) =>
        enabledSourceIds.includes(source.id)
        && source.buffs.some((buff) => enabledBuffIds.includes(buff.id)),
    )
    .map((source) => source.id);

  const autoPoems = dataIndex.poems.filter((poem) =>
    poem.gold_spawn_ids?.some((id) => activeSupportIds.includes(id)),
  );
  const shown = new Map<string, PoemConfig>();
  dataIndex.poems
    .filter(
      (poem) =>
        !poem.gold_spawn_ids?.length || poem.gold_spawn_ids.includes(character.id),
    )
    .forEach((poem) => shown.set(poem.id, poem));
  autoPoems.forEach((poem) => shown.set(poem.id, poem));

  const summary = Array.from(shown.values())
    .filter((poem) => selectedPoems.includes(poem.id) || autoPoems.some((item) => item.id === poem.id))
    .map((poem) => poem.name)
    .join('、') || '未选择';

  return (
    <ConfigCard title="昔涟诗篇" subtitle="输出角色与黄金裔辅助可自动匹配">
      <button className="poem-summary" onClick={() => setExpanded(!expanded)}>
        <span>{summary}</span>
        <i className={expanded ? 'expanded' : ''}>⌄</i>
      </button>
      {expanded && (
        <div className="poem-list animate-expand">
          {Array.from(shown.values()).map((poem) => {
            const automatic = autoPoems.some((item) => item.id === poem.id);
            const active = automatic || selectedPoems.includes(poem.id);
            return (
              <button
                key={poem.id}
                className={`poem-card ${active ? 'active' : ''}`}
                disabled={automatic}
                onClick={() => togglePoem(poem.id)}
              >
                <span>
                  <strong>{poem.name}</strong>
                  <small>{poem.effects.map(formatEffect).join(' · ') || '特殊机制效果'}</small>
                </span>
                <em>{automatic ? '自动' : active ? '已选' : ''}</em>
              </button>
            );
          })}
        </div>
      )}
    </ConfigCard>
  );
}

function EnemyConfig() {
  const enemy = useCalculatorStore((state) => state.enemyConfig);
  const setEnemy = useCalculatorStore((state) => state.setEnemyConfig);

  const toggleWeakness = (element: ElementType) => {
    const active = enemy.weaknesses.includes(element);
    setEnemy({
      weaknesses: active
        ? enemy.weaknesses.filter((item) => item !== element)
        : [...enemy.weaknesses, element],
      resistances: {
        ...enemy.resistances,
        [element]: active ? 0.2 : 0,
      },
    });
  };

  return (
    <div className="config-stack">
      <ConfigCard title="敌人参数" subtitle="等级与韧性状态进入公共乘区">
        <div className="two-field-grid">
          <label>
            <span className="field-label">等级</span>
            <input
              className="field-control"
              type="number"
              min="1"
              max="200"
              value={enemy.level}
              onChange={(event) => setEnemy({ level: Number(event.target.value) || 90 })}
            />
          </label>
          <label>
            <span className="field-label">韧性状态</span>
            <select
              className="field-control"
              value={enemy.toughness_state}
              onChange={(event) =>
                setEnemy({ toughness_state: event.target.value as 'Intact' | 'Broken' })
              }
            >
              <option value="Intact">未击破</option>
              <option value="Broken">已击破</option>
            </select>
          </label>
        </div>
      </ConfigCard>

      <ConfigCard title="属性弱点" subtitle="切换弱点时自动设为 0% / 20% 抗性">
        <div className="element-grid">
          {ELEMENTS.map((element) => {
            const active = enemy.weaknesses.includes(element);
            return (
              <button
                key={element}
                className={`element-choice ${ELEMENT_CLASS[element]} ${active ? 'active' : ''}`}
                onClick={() => toggleWeakness(element)}
              >
                {ELEMENT_LABELS[element]}
              </button>
            );
          })}
        </div>
      </ConfigCard>

      <ConfigCard title="属性抗性" subtitle="未填写属性按 20% 计算">
        <div className="resistance-list">
          {ELEMENTS.map((element) => (
            <label key={element} className="resistance-row">
              <span className={ELEMENT_CLASS[element]}>{ELEMENT_LABELS[element]}</span>
              <input
                className="field-control small"
                type="number"
                step="5"
                value={Math.round((enemy.resistances[element] ?? 0.2) * 100)}
                onChange={(event) =>
                  setEnemy({
                    resistances: {
                      ...enemy.resistances,
                      [element]: Number(event.target.value) / 100,
                    },
                  })
                }
              />
              <em>%</em>
            </label>
          ))}
        </div>
      </ConfigCard>
    </div>
  );
}

function ConfigCard({
  title,
  subtitle,
  children,
}: {
  title: string;
  subtitle?: string;
  children: React.ReactNode;
}) {
  return (
    <section className="config-card">
      <header>
        <span className="section-accent" />
        <span>
          <strong>{title}</strong>
          {subtitle && <small>{subtitle}</small>}
        </span>
      </header>
      <div className="config-card-body">{children}</div>
    </section>
  );
}

function AddSourceSelect({
  label,
  sources,
  disabled,
  onSelect,
}: {
  label: string;
  sources: BuffSource[];
  disabled?: boolean;
  onSelect: (source: BuffSource) => void;
}) {
  return (
    <select
      className="add-source-select"
      value=""
      disabled={disabled || sources.length === 0}
      onChange={(event) => {
        const source = sources.find((item) => item.id === event.target.value);
        if (source) onSelect(source);
      }}
    >
      <option value="">+ {label}</option>
      {sources.map((source) => (
        <option key={source.id} value={source.id}>{source.name}</option>
      ))}
    </select>
  );
}

function StackSourceCard({
  source,
  stack,
  canIncrease,
  stackable = true,
  onChange,
  onRemove,
}: {
  source: BuffSource;
  stack: number;
  canIncrease: boolean;
  stackable?: boolean;
  onChange: (count: number) => void;
  onRemove: () => void;
}) {
  return (
    <div className="stack-source-card">
      <span>
        <strong>{source.name}</strong>
        <small>{source.buffs.map((buff) => buff.description).join('；')}</small>
      </span>
      {stackable && (
        <div className="stepper">
          <button disabled={stack <= 1} onClick={() => onChange(stack - 1)}>−</button>
          <strong>{stack}</strong>
          <button disabled={!canIncrease} onClick={() => onChange(stack + 1)}>+</button>
        </div>
      )}
      <button className="inline-remove" onClick={onRemove}>×</button>
    </div>
  );
}

function SupportPanelInputs({
  sourceName,
  panel,
  atmosphereCap,
  onChange,
}: {
  sourceName: string;
  panel: SupportPanel;
  atmosphereCap?: number;
  onChange: (field: keyof SupportPanel, value: number) => void;
}) {
  return (
    <div className="support-panel-inputs">
      <strong>{sourceName}</strong>
      <div className="three-field-grid">
        <label>
          <span>攻击力</span>
          <input
            type="number"
            value={panel.attack}
            onChange={(event) => onChange('attack', Number(event.target.value))}
          />
        </label>
        <label>
          <span>爆伤%</span>
          <input
            type="number"
            value={panel.crit_dmg}
            onChange={(event) => onChange('crit_dmg', Number(event.target.value))}
          />
        </label>
        <label>
          <span>生命值</span>
          <input
            type="number"
            value={panel.max_hp}
            onChange={(event) => onChange('max_hp', Number(event.target.value))}
          />
        </label>
      </div>
      {atmosphereCap != null && atmosphereCap > 0 && (
        <div className="atmosphere-field">
          <label>
            <span>气氛值（上限 {atmosphereCap}）</span>
            <input
              type="range"
              min="0"
              max={atmosphereCap}
              step="1"
              value={Math.min(panel.atmosphere ?? 0, atmosphereCap)}
              onChange={(event) => onChange('atmosphere', Number(event.target.value))}
            />
            <strong>{Math.min(panel.atmosphere ?? 0, atmosphereCap)}</strong>
          </label>
        </div>
      )}
    </div>
  );
}
