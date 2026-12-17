import { subscribe } from '../../platform/dbus.ts';
import { readKeys, watchDconf } from '../../platform/dconf.ts';
import { saveTheme, themes, type Action, type Values } from './themes.ts';
import { watchFile } from '../../platform/files.ts';
import { after, request } from '../../platform/native.ts';
import { builtIn, refresh, state, watch } from '../state.ts';
import { rememberWidgets } from '../widgets/board.ts';
import { catalog } from './widgets.ts';

const root = '/com/lantharos/kestrel/';
const interfacePath = '/org/gnome/desktop/interface/';
const background = '/org/gnome/desktop/background/';
const appearance = 'com.lantharos.Roof.Appearance';
const keys = [
  'desktop/icons', 'desktop/arrangement', 'desktop/size', 'desktop/sort',
  'accent', 'accent-color', 'pure-black', 'rounded-window-corners',
  'taskbar-look', 'taskbar-style', 'taskbar-size', 'taskbar-arrangement',
  'app-icon-style', 'app-icon-tint', 'theme-apps', 'gust-look',
  'glass/taskbar', 'glass/surfaces', 'glass/windows', 'glass/see-through', 'glass/widgets', 'glass/blurs', 'glass/rina-frost',
  'lock-screen-clock', 'lock-screen-clock-size', 'lock-screen-clock-place', 'lock-screen-date', 'lock-screen-material',
  'lock-screen-clock-color', 'lock-screen-widgets-place', 'lock-screen-sign-in-place', 'lock-screen-transition',
  'live-wallpaper', 'live-wallpaper-dark', 'wallpaper-focus', 'wallpaper-focus-dark', 'wallpaper-shuffle', 'wallpaper-shuffle-every',
  'dark-schedule', 'dark-schedule-from', 'dark-schedule-to',
];
const paths = new Map(keys.map(key => [key, root + key]));
paths.set('scheme', interfacePath + 'color-scheme');
paths.set('wallpaper', background + 'picture-uri');
paths.set('wallpaper-dark', background + 'picture-uri-dark');
paths.set('picture-options', background + 'picture-options');
for (const key of ['font-name', 'document-font-name', 'monospace-font-name', 'cursor-theme']) paths.set(key, interfacePath + key);
const themePaths = new Map(paths);
for (const key of ['desktop/home', 'desktop/trash', 'desktop/drives', 'desktop/network', 'desktop/places', 'taskbar-show-pinned', 'taskbar-auto-hide', 'taskbar-badges', 'taskbar-displays', 'gust-pin-new-apps']) paths.set(key, root + key);

function preferences() {
  const stored = readKeys<Values>([...paths.values()]);
  return Object.fromEntries([...paths].map(([key, path]) => [key, stored[path]]));
}

export function startHome() {
  catalog();
  let looks: ReturnType<typeof themes> | undefined;
  let themeSaving = false;
  let themeError = false;
  let prefs = preferences();
  async function save(action: Action) {
    if (!looks || themeSaving) return;
    themeSaving = true;
    themeError = false;
    refresh();
    try {
      await saveTheme(action, prefs, looks, themePaths);
      looks = themes(themePaths);
    } catch (error) {
      console.warn('Could not save a theme: ' + error);
      themeError = true;
    } finally {
      themeSaving = false;
      refresh();
    }
  }
  let part = '';
  let before: Values = {};
  let restore: (() => void) | undefined;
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
    refresh();
  }
  void list();

  function update(next: Values) {
    const icons = prefs['desktop/icons'];
    prefs = next;
    if (prefs['desktop/icons'] !== icons) void list();
    refresh();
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
    if (part) for (const [key] of entries) if (!(key in before)) before[key] = prefs[key];
    const values = Object.fromEntries(entries.map(([key, value]) => [paths.get(key), value]));
    update({ ...prefs, ...Object.fromEntries(entries) });
    pending++;
    queue = queue.then(() => request<void>('desktopLook', values)).catch(error => {
      console.warn('Could not save desktop settings: ' + error);
    }).finally(() => {
      pending--;
      sync();
    });
  }
  function edit(section: string) {
    if (!state().active) return;
    restore ??= rememberWidgets();
    part = section || 'wallpaper';
    if (part === 'themes') looks = themes(themePaths);
    refresh();
  }
  function finish(cancel: boolean) {
    part = '';
    if (cancel) {
      apply(before);
      restore?.();
    }
    before = {};
    restore = undefined;
    refresh();
  }
  watch(() => { if (part && !state().active) finish(true); });
  subscribe('session', {
    sender: appearance, path: '/com/lantharos/Roof/Appearance', interface: appearance, member: 'CustomiseRequested',
  }, ({ args }) => edit(String(args[0])));

  builtIn('home', () => ({ prefs, part, files, themeSaving, themeError, themes: part === 'themes' ? looks : undefined, screens: state().screens }), (action, value) => {
    if (action === 'edit') edit(String(value));
    if (action === 'theme' && part === 'themes') void save(value as Action);
    if (action === 'set') apply(value as Values);
    if (action === 'done' || action === 'cancel') finish(action === 'cancel');
  });
}
