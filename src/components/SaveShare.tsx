import { useRef, useState } from 'react';
import type { SavedPlan } from '../types';
import { useCalculatorStore } from '../store';

const STORAGE_KEY = 'starrail-calc-v2-latest';

export function SaveShare() {
  const inputRef = useRef<HTMLInputElement>(null);
  const [message, setMessage] = useState('');
  const createPlan = useCalculatorStore((state) => state.createPlan);
  const restorePlan = useCalculatorStore((state) => state.restorePlan);

  const notify = (text: string) => {
    setMessage(text);
    window.setTimeout(() => setMessage(''), 2200);
  };

  const save = () => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(createPlan()));
    notify('方案已保存到本机');
  };

  const load = () => {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) {
      notify('没有找到本机方案');
      return;
    }
    try {
      restorePlan(JSON.parse(raw) as SavedPlan);
      notify('方案已载入');
    } catch {
      notify('本机方案格式无效');
    }
  };

  const exportPlan = () => {
    const blob = new Blob([JSON.stringify(createPlan(), null, 2)], {
      type: 'application/json',
    });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement('a');
    anchor.href = url;
    anchor.download = `starrail-build-${Date.now()}.json`;
    anchor.click();
    URL.revokeObjectURL(url);
    notify('方案已导出');
  };

  const importPlan = async (file: File | undefined) => {
    if (!file) return;
    try {
      restorePlan(JSON.parse(await file.text()) as SavedPlan);
      notify('方案已导入');
    } catch {
      notify('导入失败：JSON 格式无效');
    } finally {
      if (inputRef.current) inputRef.current.value = '';
    }
  };

  return (
    <div className="save-share">
      <input
        ref={inputRef}
        hidden
        type="file"
        accept=".json,application/json"
        onChange={(event) => void importPlan(event.target.files?.[0])}
      />
      <div className="save-actions">
        <button onClick={save}>保存</button>
        <button onClick={load}>载入</button>
        <button onClick={exportPlan}>导出</button>
        <button onClick={() => inputRef.current?.click()}>导入</button>
      </div>
      <span className={`save-message ${message ? 'show' : ''}`}>{message}</span>
    </div>
  );
}
