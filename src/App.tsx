import { useEffect } from 'react';
import { isDesktopRuntime } from './api';
import { Workspace } from './components/Workspace';
import { useCalculatorStore } from './store';

export default function App() {
  const dataLoaded = useCalculatorStore((state) => state.dataLoaded);
  const loadError = useCalculatorStore((state) => state.loadError);
  const loadData = useCalculatorStore((state) => state.loadData);

  useEffect(() => {
    void loadData();
  }, [loadData]);

  if (loadError) {
    return (
      <main className="state-page">
        <div className="state-card">
          <span className="state-mark">!</span>
          <h1>数据加载失败</h1>
          <p>{loadError}</p>
          <button className="primary-button" onClick={() => void loadData()}>
            重新加载
          </button>
        </div>
      </main>
    );
  }

  if (!dataLoaded) {
    return (
      <main className="state-page">
        <div className="state-card loading-card">
          <span className="loading-orbit" />
          <h1>正在读取 Rust 数据</h1>
          <p>角色、遗器与计算规则正在初始化</p>
        </div>
      </main>
    );
  }

  return <Workspace desktopRuntime={isDesktopRuntime()} />;
}
