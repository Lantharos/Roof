import { readKeys, watchDconf, writeKey } from '../../platform/dconf.ts';
import { watchFile } from '../../platform/files.ts';
import { after, request } from '../../platform/native.ts';
import { builtIn, state } from '../state.ts';
import { catalog } from './widgets.ts';

const root = '/com/lantharos/luft/';
type Values = Record<string, boolean | string | null>;
const keys = ['icons', 'arrangement', 'size', 'sort', 'home', 'trash', 'drives', 'network', 'places'];
const paths = new Map(keys.map(key => ['desktop/' + key, root + 'desktop/' + key]));

function preferences() {
  const stored = readKeys<Values>([...paths.values()]);
  return Object.fromEntries([...paths].map(([key, path]) => [key, stored[path]]));
}

export function startHome() {
  catalog();
  let prefs = preferences();
  let queue = Promise.resolve();
  let pending = 0;
  let files: object | undefined;
  let watching: (() => void)[] = [];
  let requestId = 0;
  let scheduled = 0;

  async function list() {
    const id = ++requestId;
    const { watch: folders, ...next } = await request<{watch: string[]}>('desktopFiles', prefs['desktop/icons'] ? 'enabled' : '');
    if (id !== requestId) return;
    files = next;
    watching.forEach(stop => stop());
    watching = folders.map(path => watchFile(path, () => {
      scheduled ||= after(100, () => {
        scheduled = 0;
        void list();
      });
    }));
    home.refresh();
  }
  void list();

  function update(next: Values) {
    const icons = prefs['desktop/icons'];
    prefs = next;
    if (prefs['desktop/icons'] !== icons) void list();
    home.refresh();
  }
  function sync() {
    if (pending) return;
    const next = preferences();
    if (JSON.stringify(next) !== JSON.stringify(prefs)) update(next);
  }
  watchDconf(sync);

  function apply(changes: Values) {
    const entries = Object.entries(changes).filter(([key, value]) => paths.has(key) && prefs[key] !== value);
    if (!entries.length) return;
    update({ ...prefs, ...Object.fromEntries(entries) });
    pending++;
    queue = queue.then(async () => {
      for (const [key, value] of entries) await writeKey(paths.get(key)!, value);
    }).catch(error => {
      console.warn('Could not save desktop settings: ' + error);
    }).finally(() => {
      pending--;
      sync();
    });
  }

  const home = builtIn('home', () => ({ prefs, files, screens: state().screens }), (action, value) => {
    if (action === 'set') apply(value as Values);
  });
}
