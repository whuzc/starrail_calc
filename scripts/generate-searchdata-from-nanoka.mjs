import fs from 'node:fs/promises';
import path from 'node:path';

const VERSION = '4.3.55';
const STATIC_BASE = `https://static.nanoka.cc/hsr/${VERSION}`;
const ROOT = process.cwd();
const DATABASE_DIR = path.join(ROOT, 'database');
const OUTPUT_DIR = path.join(ROOT, 'searchdata');

const TYPE_MAP = {
  Knight: '存护',
  Mage: '智识',
  Priest: '丰饶',
  Rogue: '巡猎',
  Shaman: '同谐',
  Warlock: '虚无',
  Warrior: '毁灭',
  Memory: '记忆',
  Elation: '欢愉',
};

const ELEMENT_MAP = {
  Physical: '物理',
  Fire: '火',
  Ice: '冰',
  Thunder: '雷',
  Wind: '风',
  Quantum: '量子',
  Imaginary: '虚数',
};

async function fetchJson(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`Failed to fetch ${url}: ${response.status}`);
  return response.json();
}

function cleanText(value) {
  if (value == null) return '';
  return String(value)
    .replace(/\\n/g, '\n')
    .replace(/<color=[^>]+>/g, '')
    .replace(/<\/color>/g, '')
    .replace(/<unbreak>/g, '')
    .replace(/<\/unbreak>/g, '')
    .replace(/<u>/g, '')
    .replace(/<\/u>/g, '')
    .replace(/<i>/g, '')
    .replace(/<\/i>/g, '')
    .replace(/\{RUBY_B#[^}]+}/g, '')
    .replace(/\{RUBY_E#}/g, '')
    .replace(/<br\s*\/?>/g, '\n')
    .replace(/\r\n/g, '\n')
    .trim();
}

function formatRaw(value) {
  if (typeof value !== 'number') return String(value);
  return String(Number(value.toFixed(3)));
}

function formatPercent(value) {
  if (typeof value !== 'number') return String(value);
  return `${Number((value * 100).toFixed(3))}%`;
}

function applyParams(template, params = []) {
  let text = cleanText(template);
  params.forEach((param, index) => {
    const n = index + 1;
    text = text
      .replaceAll(`#${n}[i]%`, formatPercent(param))
      .replaceAll(`#${n}[f1]%`, formatPercent(param))
      .replaceAll(`#${n}[f2]%`, formatPercent(param))
      .replaceAll(`#${n}[i]`, formatRaw(param))
      .replaceAll(`#${n}[f1]`, formatRaw(param))
      .replaceAll(`#${n}[f2]`, formatRaw(param));
  });
  return text;
}

function safeFileName(name) {
  return cleanText(name).replace(/[<>:"/\\|?*\u0000-\u001f]/g, '，').replace(/\s+/g, ' ').trim();
}

const outputNamesByDir = new Map();

function uniqueRelativePath(relativeDir, name, id) {
  const safeName = safeFileName(name) || `unknown-${id}`;
  const key = relativeDir.toLowerCase();
  const seen = outputNamesByDir.get(key) ?? new Set();
  outputNamesByDir.set(key, seen);

  let fileName = `${safeName}.md`;
  if (seen.has(fileName.toLowerCase())) fileName = `${safeName}-${id}.md`;
  seen.add(fileName.toLowerCase());
  return path.join(relativeDir, fileName);
}

async function ensureDir(dir) {
  await fs.mkdir(dir, { recursive: true });
}

async function existingNames(relativeDir) {
  const dir = path.join(DATABASE_DIR, relativeDir);
  try {
    const entries = await fs.readdir(dir, { withFileTypes: true });
    return new Set(entries.filter((entry) => entry.isFile()).map((entry) => path.parse(entry.name).name));
  } catch {
    return new Set();
  }
}

function highestLevel(skill) {
  const levels = Object.values(skill.level ?? {});
  if (levels.length === 0) return { level: null, param_list: [] };
  return levels.reduce((best, current) => (Number(current.level) > Number(best.level) ? current : best));
}

function finalCharacterStats(detail) {
  const stats = detail.stats?.['6'];
  if (!stats) return null;
  const levelOffset = 79;
  return {
    hp: stats.hp_base + stats.hp_add * levelOffset,
    attack: stats.attack_base + stats.attack_add * levelOffset,
    defence: stats.defence_base + stats.defence_add * levelOffset,
    speed: stats.speed_base,
  };
}

function finalLightconeStats(detail) {
  const stats = Array.isArray(detail.stats)
    ? detail.stats.find((entry) => Number(entry.promotion) === 6) ?? detail.stats.at(-1)
    : null;
  if (!stats) return null;
  const levelOffset = 79;
  return {
    hp: stats.base_hp + stats.base_hp_add * levelOffset,
    attack: stats.base_attack + stats.base_attack_add * levelOffset,
    defence: stats.base_defence + stats.base_defence_add * levelOffset,
  };
}

function characterMarkdown(id, summary, detail) {
  const lines = [
    `角色：${detail.name ?? summary.zh}`,
    `属性：${ELEMENT_MAP[summary.damageType] ?? summary.damageType ?? '未知'}`,
    `命途：${TYPE_MAP[summary.baseType] ?? summary.baseType ?? '未知'}`,
    `稀有度：${String(summary.rank ?? detail.rarity ?? '').replace('CombatPowerAvatarRarityType', '')}星`,
    `来源：https://static.nanoka.cc/hsr/${VERSION}/zh/character/${id}.json`,
    '',
  ];

  const stats = finalCharacterStats(detail);
  if (stats) {
    lines.push(
      `基础生命值：${Math.round(stats.hp)}`,
      `基础攻击力：${Math.round(stats.attack)}`,
      `基础防御力：${Math.round(stats.defence)}`,
      `基础速度：${formatRaw(stats.speed)}`,
      '',
    );
  }

  const desc = cleanText(detail.desc ?? summary.desc);
  if (desc) lines.push('简介：', ...desc.split('\n').map((line) => `    ${line}`), '');

  const skills = Object.values(detail.skills ?? {})
    .filter((skill) => skill.type_name && skill.type_name !== '')
    .sort((a, b) => Number(a.id) - Number(b.id));
  if (skills.length > 0) {
    lines.push('主要技能：');
    skills.forEach((skill, index) => {
      const level = highestLevel(skill);
      const descText = applyParams(skill.desc ?? skill.simple_desc ?? '', level.param_list);
      lines.push(`    ${index + 1}.${skill.name}（${skill.type_name}${skill.tag ? `，${skill.tag}` : ''}）：${descText}`);
    });
    lines.push('');
  }

  const ranks = Object.entries(detail.ranks ?? {}).sort(([a], [b]) => Number(a) - Number(b));
  if (ranks.length > 0) {
    lines.push('命座：');
    ranks.forEach(([rank, info]) => {
      lines.push(`    ${rank}.${info.name}：${applyParams(info.desc, info.param_list)}`);
    });
    lines.push('');
  }

  lines.push(`数据版本：nanoka hsr ${VERSION}`);
  return `${lines.join('\n')}\n`;
}

function lightconeMarkdown(id, lightcone, detail) {
  const stats = finalLightconeStats(detail);
  const refinement = detail?.refinements;
  const level = refinement?.level?.['1'] ?? Object.values(refinement?.level ?? {})[0];
  const lines = [
    `光锥名：${detail?.name ?? lightcone.zh}`,
    `命途：${TYPE_MAP[lightcone.baseType ?? detail?.base_type] ?? lightcone.baseType ?? detail?.base_type ?? '未知'}`,
    `稀有度：${String(lightcone.rank ?? detail?.rarity ?? '').replace('CombatPowerLightconeRarity', '')}星`,
    `基础生命值：${stats ? Math.round(stats.hp) : '未知'}`,
    `基础攻击力：${stats ? Math.round(stats.attack) : lightcone.atk ?? '未知'}`,
    `基础防御力：${stats ? Math.round(stats.defence) : '未知'}`,
    `来源：https://static.nanoka.cc/hsr/${VERSION}/zh/lightcone/${id}.json`,
  ];
  const desc = refinement ? `${refinement.name}：${applyParams(refinement.desc, level?.param_list ?? [])}` : cleanText(lightcone.desc);
  if (desc) {
    lines.push('光锥buff：');
    lines.push(`    ${desc}`);
  } else {
    lines.push('光锥buff：');
    lines.push('    nanoka lightcone.json 未提供技能描述。');
  }
  lines.push(`数据版本：nanoka hsr ${VERSION}`);
  return `${lines.join('\n')}\n`;
}

function relicMarkdown(id, relic, piece) {
  const set = relic.set?.[piece];
  const desc = applyParams(set?.zh ?? '', set?.ParamList ?? []);
  return [
    `遗器名：${relic.zh}`,
    '遗器buff:',
    `    1.${desc || `nanoka relicset.json 未提供 ${piece} 件套描述。`}`,
    `来源：https://static.nanoka.cc/hsr/${VERSION}/relicset.json#${id}`,
    `数据版本：nanoka hsr ${VERSION}`,
    '',
  ].join('\n');
}

async function writeFile(relativePath, content) {
  const fullPath = path.join(OUTPUT_DIR, relativePath);
  await ensureDir(path.dirname(fullPath));
  await fs.writeFile(fullPath, content, 'utf8');
}

await fs.rm(OUTPUT_DIR, { recursive: true, force: true });

const [characterMap, lightconeMap, relicsetMap] = await Promise.all([
  fetchJson(`${STATIC_BASE}/character.json`),
  fetchJson(`${STATIC_BASE}/lightcone.json`),
  fetchJson(`${STATIC_BASE}/relicset.json`),
]);

const existing = {
  characters: await existingNames('charactors'),
  lightcones: await existingNames('lightcones'),
  relic4: await existingNames(path.join('relics', '四件套')),
  relic2: await existingNames(path.join('relics', '二件套')),
};

const written = {
  characters: 0,
  lightcones: 0,
  relic4: 0,
  relic2: 0,
};

for (const [id, summary] of Object.entries(characterMap)) {
  const name = cleanText(summary.zh);
  if (!name || existing.characters.has(name)) continue;
  try {
    const detail = await fetchJson(`${STATIC_BASE}/zh/character/${id}.json`);
    await writeFile(uniqueRelativePath('charactors', name, id), characterMarkdown(id, summary, detail));
    written.characters += 1;
  } catch (error) {
    await writeFile(uniqueRelativePath('charactors', name, id), [
      `角色：${name}`,
      `属性：${ELEMENT_MAP[summary.damageType] ?? summary.damageType ?? '未知'}`,
      `命途：${TYPE_MAP[summary.baseType] ?? summary.baseType ?? '未知'}`,
      `来源：https://static.nanoka.cc/hsr/${VERSION}/character.json#${id}`,
      `备注：详情接口抓取失败，原因：${error instanceof Error ? error.message : String(error)}`,
      '',
    ].join('\n'));
    written.characters += 1;
  }
}

for (const [id, lightcone] of Object.entries(lightconeMap)) {
  const name = cleanText(lightcone.zh);
  if (!name || existing.lightcones.has(name)) continue;
  let detail = null;
  try {
    detail = await fetchJson(`${STATIC_BASE}/zh/lightcone/${id}.json`);
  } catch {}
  await writeFile(uniqueRelativePath('lightcones', name, id), lightconeMarkdown(id, lightcone, detail));
  written.lightcones += 1;
}

for (const [id, relic] of Object.entries(relicsetMap)) {
  const name = cleanText(relic.zh);
  if (!name) continue;
  if (relic.set?.['4'] && !existing.relic4.has(name)) {
    await writeFile(uniqueRelativePath(path.join('relics', '四件套'), name, id), relicMarkdown(id, relic, '4'));
    written.relic4 += 1;
  }
  if (relic.set?.['2'] && !existing.relic2.has(name)) {
    await writeFile(uniqueRelativePath(path.join('relics', '二件套'), name, id), relicMarkdown(id, relic, '2'));
    written.relic2 += 1;
  }
}

await writeFile('README.md', [
  '# searchdata',
  '',
  `数据来源：nanoka hsr ${VERSION}`,
  '',
  '- 首页：https://hsr.nanoka.cc/',
  `- 角色索引：${STATIC_BASE}/character.json`,
  `- 角色详情：${STATIC_BASE}/zh/character/{id}.json`,
  `- 光锥索引：${STATIC_BASE}/lightcone.json`,
  `- 遗器套装：${STATIC_BASE}/relicset.json`,
  '',
  '说明：',
  '- 本目录只包含当前 `database` 没有同名 Markdown 文件的条目。',
  '- 未写入 `database`，供人工复核后再迁移。',
  '- 角色基础生命/攻击/防御按详情接口 `stats[6]` 的 80 级数值计算：`base + add × 79`。',
  '- 光锥基础生命/攻击/防御按详情接口 promotion 6 的 80 级数值计算：`base + add × 79`。',
  '- 个别同名或占位名角色会在文件名后追加 nanoka ID，避免覆盖。',
  '',
  '生成数量：',
  `- 角色：${written.characters}`,
  `- 光锥：${written.lightcones}`,
  `- 遗器四件套：${written.relic4}`,
  `- 遗器二件套：${written.relic2}`,
  '',
].join('\n'));

console.log(JSON.stringify(written, null, 2));
