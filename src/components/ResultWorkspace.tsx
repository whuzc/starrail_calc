import { useMemo, useState } from 'react';
import {
  DAMAGE_LABELS,
  EFFECT_LABELS,
  SKILL_LABELS,
  formatEffect,
} from '../labels';
import { useCalculatorStore } from '../store';
import type { BuffEntry, MultiplierBreakdown } from '../types';

export function ResultWorkspace() {
  const character = useCalculatorStore((state) => state.character);
  const result = useCalculatorStore((state) => state.calculationResult);
  const dataIndex = useCalculatorStore((state) => state.dataIndex)!;
  const enabledBuffIds = useCalculatorStore((state) => state.enabledBuffIds);
  const enabledSourceIds = useCalculatorStore((state) => state.enabledBuffSourceIds);
  const [expandedSkill, setExpandedSkill] = useState<string | null>(null);

  const activeBuffs = useMemo(() => {
    const characterBuffs = dataIndex.buff_sources
      .filter((source) => source.category === '角色辅助')
      .flatMap((source) =>
        source.buffs
          .filter((buff) => enabledBuffIds.includes(buff.id))
          .map((buff) => ({ ...buff, source_name: source.name })),
      );
    const sourceBuffs = [...dataIndex.buff_sources, ...dataIndex.buff_relics]
      .filter(
        (source) =>
          source.category !== '角色辅助' && enabledSourceIds.includes(source.id),
      )
      .flatMap((source) =>
        source.buffs.map((buff) => ({ ...buff, source_name: source.name })),
      );
    return [...characterBuffs, ...sourceBuffs];
  }, [dataIndex, enabledBuffIds, enabledSourceIds]);

  return (
    <div className="column-shell glass-panel">
      <div className="column-heading">
        <span>
          <small>DAMAGE REPORT</small>
          <strong>伤害结果</strong>
        </span>
        {result && <span className="result-count">{result.skill_results.length} 项</span>}
      </div>

      <div className="column-scroll result-scroll">
        {!character || !result ? (
          <div className="result-empty">
            <span>✦</span>
            <h2>{character ? '等待伤害计算' : '尚未选择角色'}</h2>
            <p>
              {character
                ? '完成词条配平后点击计算伤害，技能卡片与乘区明细会显示在这里。'
                : '从左侧选择角色并完成配置。'}
            </p>
          </div>
        ) : (
          <>
            <section className="result-summary">
              <span>
                <small>最终攻击</small>
                <strong>{Math.round(result.final_panel.attack).toLocaleString('zh-CN')}</strong>
              </span>
              <span>
                <small>暴击率</small>
                <strong>{(result.final_panel.crit_rate * 100).toFixed(1)}%</strong>
              </span>
              <span>
                <small>暴击伤害</small>
                <strong>{(result.final_panel.crit_dmg * 100).toFixed(1)}%</strong>
              </span>
            </section>

            <div className="damage-list">
              {result.skill_results.map((skill) => {
                const isQixi = skill.skill_id.startsWith('qixi_');
                const baseSkillId = isQixi ? skill.skill_id.slice(5) : skill.skill_id;
                const characterSkill = character.skills.find((item) => item.id === baseSkillId);
                const matchingBuffs = characterSkill
                  ? activeBuffs.filter(
                      (buff) =>
                        (buff.tags.includes(characterSkill.tag) || buff.tags.includes('AllDamage'))
                        && characterSkill.hits.some((hit) =>
                          buff.damage_types.includes(hit.damage_type),
                        ),
                    )
                  : [];
                const expanded = expandedSkill === skill.skill_id;

                return (
                  <article
                    key={skill.skill_id}
                    className={`damage-card ${isQixi ? 'qixi' : ''} ${expanded ? 'expanded' : ''}`}
                  >
                    <button
                      className="damage-card-heading"
                      onClick={() => setExpandedSkill(expanded ? null : skill.skill_id)}
                    >
                      <span>
                        <strong>{skill.skill_name}</strong>
                        <small>
                          {isQixi
                            ? '刻律德菈 · 奇袭'
                            : characterSkill
                              ? SKILL_LABELS[characterSkill.tag]
                              : '附加伤害'}
                        </small>
                      </span>
                      <span>
                        <strong>{formatDamage(skill.total_damage)}</strong>
                        <i>⌄</i>
                      </span>
                    </button>

                    {expanded && (
                      <div className="damage-card-body animate-expand">
                        <ResultSection title="伤害明细">
                          <div className="hit-list">
                            {skill.hit_results.map((hit) => {
                              const rawHit = characterSkill?.hits.find(
                                (item) =>
                                  item.id === hit.hit_id
                                  || `qixi_${item.id}` === hit.hit_id,
                              );
                              return (
                                <div key={hit.hit_id}>
                                  <span>
                                    <strong>{hit.label}</strong>
                                    <small>
                                      {rawHit ? DAMAGE_LABELS[rawHit.damage_type] : '附加伤害'}
                                    </small>
                                  </span>
                                  <span>
                                    <strong>{formatDamage(hit.damage)}</strong>
                                    {hit.hits > 1 && (
                                      <small>× {hit.hits} = {formatDamage(hit.total_damage)}</small>
                                    )}
                                  </span>
                                </div>
                              );
                            })}
                          </div>
                        </ResultSection>

                        <ResultSection title="乘区明细">
                          {skill.hit_results.map(
                            (hit) =>
                              hit.multiplier_breakdown && (
                                <BreakdownCard
                                  key={`${hit.hit_id}-breakdown`}
                                  label={hit.label}
                                  data={hit.multiplier_breakdown}
                                />
                              ),
                          )}
                        </ResultSection>

                        <ResultSection title={`生效 Buff · ${matchingBuffs.length}`}>
                          {matchingBuffs.length === 0 ? (
                            <p className="muted-copy">没有匹配当前技能的外部 Buff</p>
                          ) : (
                            <div className="active-buff-list">
                              {matchingBuffs.map((buff) => (
                                <ActiveBuff key={`${buff.source_name}-${buff.id}`} buff={buff} />
                              ))}
                            </div>
                          )}
                        </ResultSection>
                      </div>
                    )}
                  </article>
                );
              })}
            </div>
          </>
        )}
      </div>
    </div>
  );
}

function BreakdownCard({ label, data }: { label: string; data: MultiplierBreakdown }) {
  const rows: Array<[string, string]> = [
    ['攻击力', Math.round(data.base_attack).toLocaleString('zh-CN')],
    ['技能倍率', `${data.multiplier_pct}%`],
    ['增伤区', `×${data.damage_bonus.toFixed(4)}`],
    ['暴击率 / 爆伤', `${(data.crit_rate * 100).toFixed(1)}% / ${(data.crit_dmg * 100).toFixed(1)}%`],
    ['防御区', `×${data.defense_multiplier.toFixed(4)}`],
    ['抗性区', `×${data.resistance_multiplier.toFixed(4)}`],
    ['韧性区', `×${data.toughness_multiplier.toFixed(2)}`],
    ['易伤区', `×${data.vulnerability_multiplier.toFixed(4)}`],
    ['真实伤害区', `×${data.real_damage_multiplier.toFixed(4)}`],
  ];
  if (data.final_multiplier !== 1) {
    rows.push(['独立乘区', `×${data.final_multiplier.toFixed(2)}`]);
  }
  if (data.level_coefficient) {
    rows.push(['等级系数', data.level_coefficient.toLocaleString('zh-CN')]);
  }
  if (data.break_effect !== undefined && data.break_effect !== null) {
    rows.push(['击破特攻区', `×${data.break_effect.toFixed(4)}`]);
  }

  return (
    <div className="breakdown-card">
      <strong>{label}</strong>
      <dl>
        {rows.map(([name, value]) => (
          <div key={name}>
            <dt>{name}</dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
    </div>
  );
}

function ActiveBuff({ buff }: { buff: BuffEntry }) {
  return (
    <div className="active-buff">
      <span>
        <strong>{buff.name}</strong>
        <small>{buff.source_name}</small>
      </span>
      <p>{buff.description}</p>
      <div>
        {buff.effects.map((effect, index) => (
          <em key={`${effect.effect_type}-${index}`}>
            {effect.value === 0 && buff.source_based
              ? `${EFFECT_LABELS[effect.effect_type]} · 来源换算`
              : formatEffect(effect)}
          </em>
        ))}
      </div>
    </div>
  );
}

function ResultSection({
  title,
  children,
}: {
  title: string;
  children: React.ReactNode;
}) {
  return (
    <section className="result-section">
      <h3>{title}</h3>
      {children}
    </section>
  );
}

function formatDamage(value: number): string {
  return Math.round(value).toLocaleString('zh-CN');
}
