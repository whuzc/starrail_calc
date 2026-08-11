import { useState } from 'react';
import { ConfigWorkspace } from './ConfigWorkspace';
import { PanelWorkspace } from './PanelWorkspace';
import { ResultWorkspace } from './ResultWorkspace';

type MobileTab = 'config' | 'panel' | 'result';

export function Workspace({ desktopRuntime }: { desktopRuntime: boolean }) {
  const [mobileTab, setMobileTab] = useState<MobileTab>('config');

  return (
    <div className="app-canvas">
      <div className="ambient-orb ambient-orb-one" />
      <div className="ambient-orb ambient-orb-two" />

      <header className="topbar glass-panel">
        <div className="brand">
          <span className="brand-leaf" aria-hidden="true">
            <svg viewBox="0 0 48 48">
              <path d="M39 8C23 9 11 17 8 34c9 1 18-2 23-9-4 2-8 3-12 3 8-3 14-8 20-20Z" />
              <path d="M11 39c5-11 13-20 25-27" />
            </svg>
          </span>
          <span>
            <strong>Starrail Calc</strong>
            <small>Rust damage workspace</small>
          </span>
        </div>

      </header>

      {!desktopRuntime && (
        <div className="preview-note">
          当前为浏览器界面预览，配置数据来自 Rust 导出；配平与伤害计算请在 Tauri 桌面应用中运行。
        </div>
      )}

      <nav className="mobile-nav glass-panel" aria-label="移动端工作区">
        <MobileNavButton active={mobileTab === 'config'} onClick={() => setMobileTab('config')}>
          配置
        </MobileNavButton>
        <MobileNavButton active={mobileTab === 'panel'} onClick={() => setMobileTab('panel')}>
          面板
        </MobileNavButton>
        <MobileNavButton active={mobileTab === 'result'} onClick={() => setMobileTab('result')}>
          伤害
        </MobileNavButton>
      </nav>

      <main className="workspace-grid">
        <section className={`workspace-column config-column ${mobileTab === 'config' ? 'mobile-active' : ''}`}>
          <ConfigWorkspace />
        </section>
        <section className={`workspace-column panel-column ${mobileTab === 'panel' ? 'mobile-active' : ''}`}>
          <PanelWorkspace desktopRuntime={desktopRuntime} />
        </section>
        <section className={`workspace-column result-column ${mobileTab === 'result' ? 'mobile-active' : ''}`}>
          <ResultWorkspace />
        </section>
      </main>
    </div>
  );
}

function MobileNavButton({
  active,
  children,
  onClick,
}: {
  active: boolean;
  children: string;
  onClick: () => void;
}) {
  return (
    <button className={active ? 'active' : ''} onClick={onClick}>
      {children}
    </button>
  );
}
