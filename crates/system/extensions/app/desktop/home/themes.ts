import { folders, kindOf, makeFolder, readText, removeTree, writeText } from '../../platform/files.ts';
import { dataDir, getenv } from '../../platform/system.ts';

const userFolder = dataDir + '/luft/themes';
const systems = [...new Set((getenv('XDG_DATA_DIRS') || '/usr/local/share:/usr/share').split(':'))].map(path => path + '/luft/themes');

export type Values = Record<string, string | number | boolean | null | unknown[]>;
export interface Theme { id: string; user: boolean; name: string; settings: Values; }
export interface Action { action: 'create' | 'duplicate' | 'rename' | 'update' | 'delete'; id?: string; name: string; }

function keys(paths: Map<string, string>) {
  return [...paths].map(([key, path]) => {
    const last = path.lastIndexOf('/');
    return { key, schema: path.slice(1, last).replaceAll('/', '.'), property: path.slice(last + 1) };
  });
}

export function themes(paths: Map<string, string>): Theme[] {
  const results = new Map<string, Theme>();
  const groups = keys(paths);
  for (const dir of [...systems, userFolder]) {
    for (const id of folders(dir)) {
      if (results.has(id)) continue;
      const text = readText(dir + '/' + id + '/theme.json');
      if (!text) continue;
      let theme;
      try {
        theme = JSON.parse(text);
      } catch {
        continue;
      }
      if (!theme?.name || typeof theme.name !== 'string') continue;
      const settings: Values = {};
      for (const { key, schema, property } of groups) {
        settings[key] = theme.settings?.[schema]?.[property] ?? null;
      }
      results.set(id, { id, user: dir === userFolder, name: theme.name, settings });
    }
  }
  return [...results.values()].sort((a, b) => Number(a.user) - Number(b.user)
    || Number(a.id !== 'luft') - Number(b.id !== 'luft') || a.name.localeCompare(b.name));
}

function freeId(name: string, listed: Theme[]) {
  const slug = name.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().split(/[^a-z0-9]+/).filter(Boolean).join('-') || 'theme';
  const known = new Set(listed.map(theme => theme.id));
  let id = slug;
  for (let i = 2; known.has(id) || kindOf(userFolder + '/' + id); i++) id = slug + '-' + i;
  return id;
}

export async function saveTheme(chosen: Action, prefs: Values, listed: Theme[], paths: Map<string, string>) {
  const { action } = chosen;
  const source = listed.find(theme => theme.id === chosen.id);
  if (action !== 'create' && !source) return;
  const create = action === 'create' || action === 'duplicate';
  if (!create && !source?.user) return;
  const name = chosen.name.trim();
  if (!name || name.length > 80) return;
  const id = create ? freeId(name, listed) : source!.id;
  const directory = userFolder + '/' + id;
  const file = directory + '/theme.json';
  if (action === 'delete') {
    removeTree(file);
    return;
  }
  const values = action === 'duplicate' || action === 'rename' ? source!.settings : prefs;
  const settings: Record<string, Values> = {};
  for (const { key, schema, property } of keys(paths)) {
    if (values[key] == null || (key === 'wallpaper' && values['live-wallpaper']) ||
        (key === 'wallpaper-dark' && values['live-wallpaper-dark'])) continue;
    (settings[schema] ??= {})[property] = values[key];
  }
  makeFolder(directory);
  await writeText(file, JSON.stringify({ name, settings }, null, 2));
}
