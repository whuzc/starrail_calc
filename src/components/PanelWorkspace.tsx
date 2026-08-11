import { EFFECT_LABELS, SUBSTAT_LABELS, formatEffect } from '../labels';
import { useCalculatorStore } from '../store';
import type { FinalPanel } from '../types';

export function PanelWorkspace({ desktopRuntime }: { desktopRuntime: boolean }) {
  const character = useCalculatorStore((state) => state.character);
  const lightCone = useCalculatorStore((state) => state.lightCone);
  const balanceResult = useCalculatorStore((state) => state.balanceResult);
  const calculationResult = useCalculatorStore((state) => state.calculationResult);
  const isCalculating = useCalculatorStore((state) => state.isCalculating);
  const actionError = useCalculatorStore((state) => state.actionError);
  const clearActionError = useCalculatorStore((state) => state.clearActionError);
  const balance = useCalculatorStore((state) => state.balance);
  const calculate = useCalculatorStore((state) => state.calculate);

  const panel = balanceResult?.final_panel ?? null;

  return (
    <div className="column-shell center-shell">
      <div className="column-heading center-heading">
        <span>
          <small>PANEL PREVIEW</small>
          <strong>面板预览</strong>
        </span>
        <span className="panel-status">
          {calculationResult ? '已完成计算' : balanceResult ? '已完成配平' : '等待配置'}
        </span>
      </div>

      <div className="column-scroll panel-scroll">
        {!character ? (
          <EmptyState
            title="选择一名输出角色"
            copy="角色、光锥、遗器与词条配置会在这里汇总。"
          />
        ) : (
          <>
            <section className="hero-panel glass-panel">
              <div className="hero-panel-copy">
                <small>FINAL ATTRIBUTES</small>
                <h2>{character.name}</h2>
                <p>{lightCone ? `装备 ${lightCone.name}` : '未装备光锥'}</p>
              </div>
              <div className="hero-emblem" aria-hidden="true">
                <span>{character.name.slice(0, 1)}</span>
              </div>
              <div className="stat-grid">
                <Stat label="攻击力" value={panel?.attack} />
                <Stat label="生命值" value={panel?.hp} />
                <Stat label="防御力" value={panel?.def} />
                <Stat label="速度" value={panel?.speed} />
                <Stat label="暴击率" value={panel?.crit_rate} percent />
                <Stat label="暴击伤害" value={panel?.crit_dmg} percent />
                <Stat label="属性增伤" value={panel?.damage_bonus} percent />
                <Stat label="抗性穿透" value={panel?.resist_penetration} percent />
                <Stat label="抗性降低" value={panel?.resistance_reduction} percent />
                <Stat label="防御减免" value={panel?.def_reduction} percent />
                <Stat label="无视防御" value={panel?.def_ignore} percent />
                <Stat label="易伤" value={panel?.vulnerability} percent />
                <Stat label="真实伤害" value={panel?.real_damage} percent />
                <Stat label="击破特攻" value={panel?.break_effect} percent />
                <Stat label="超击破倍率" value={panel?.super_break_multiplier} percent />
              </div>
              {!panel && (
                <div className="panel-placeholder">
                  点击“配平词条”后显示完整面板
                </div>
              )}
            </section>

            {balanceResult?.allocations && balanceResult.allocations.length > 0 && (
              <section className="info-card glass-panel animate-in">
                <SectionTitle title="词条分配" subtitle={balanceResult.details || '最优分配结果'} />
                <div className="allocation-list">
                  {balanceResult.allocations.map((allocation) => (
                    <div key={allocation.substat_type}>
                      <span>{SUBSTAT_LABELS[allocation.substat_type]}</span>
                      <strong>
                        {allocation.count} 条
                        <small>
                          × {allocation.value_per_roll}
                          {allocation.substat_type === 'Speed' ? '' : '%'}
                        </small>
                      </strong>
                    </div>
                  ))}
                </div>
                {balanceResult.remaining_substats > 0 && (
                  <p className="remaining-copy">
                    剩余 {balanceResult.remaining_substats} 个未分配词条
                  </p>
                )}
              </section>
            )}

            <div className="effect-card-grid">
              {character.self_buffs.length > 0 && (
                <section className="info-card glass-panel">
                  <SectionTitle title="角色自拐" subtitle="常驻效果已计入配平面板" />
                  <div className="effect-list">
                    {character.self_buffs.map((effect, index) => (
                      <div key={`${effect.effect_type}-${index}`}>
                        <span>{EFFECT_LABELS[effect.effect_type]}</span>
                        <strong>{formatEffect(effect).split(' +')[1]}</strong>
                      </div>
                    ))}
                  </div>
                </section>
              )}

              {lightCone && lightCone.effects.length > 0 && (
                <section className="info-card glass-panel">
                  <SectionTitle title="光锥效果" subtitle={lightCone.name} />
                  <div className="effect-list">
                    {lightCone.effects.map((effect, index) => (
                      <div key={`${effect.effect_type}-${index}`}>
                        <span>{EFFECT_LABELS[effect.effect_type]}</span>
                        <strong>{formatEffect(effect).split(' +')[1]}</strong>
                      </div>
                    ))}
                  </div>
                </section>
              )}
            </div>
          </>
        )}
      </div>

      <div className="calculation-dock glass-panel">
        {actionError && (
          <button className="error-toast" onClick={clearActionError}>
            {desktopRuntime ? actionError : '浏览器预览未连接 Rust 桌面引擎'}
            <span>×</span>
          </button>
        )}
        <button
          className="secondary-button"
          disabled={!character || isCalculating || !desktopRuntime}
          onClick={() => void balance()}
        >
          {isCalculating ? '处理中…' : '配平词条'}
        </button>
        <button
          className="primary-button"
          disabled={!character || !balanceResult || isCalculating || !desktopRuntime}
          onClick={() => void calculate()}
        >
          {isCalculating ? '计算中…' : '计算伤害'}
        </button>
      </div>
    </div>
  );
}

function Stat({
  label,
  value,
  percent,
}: {
  label: string;
  value?: number;
  percent?: boolean;
}) {
  const display = value === undefined
    ? '—'
    : percent
      ? `${(value * 100).toFixed(1)}%`
      : Math.round(value).toLocaleString('zh-CN');
  return (
    <div className="stat-cell">
      <span>{label}</span>
      <strong className={percent && value ? 'accent' : ''}>{display}</strong>
    </div>
  );
}

function SectionTitle({ title, subtitle }: { title: string; subtitle?: string }) {
  return (
    <header className="section-title">
      <span className="section-accent" />
      <span>
        <strong>{title}</strong>
        {subtitle && <small>{subtitle}</small>}
      </span>
    </header>
  );
}

function EmptyState({ title, copy }: { title: string; copy: string }) {
  return (
    <div className="empty-state glass-panel">
      <span className="empty-leaf">
        <svg viewBox="0 0 64 64">
          <path d="M52 10C30 11 14 22 10 47c13 1 26-5 33-16-6 3-12 5-18 5 11-5 20-13 27-26Z" />
          <path d="M13 55c7-16 18-29 35-39" />
        </svg>
      </span>
      <h2>{title}</h2>
      <p>{copy}</p>
    </div>
  );
}
