import type { Appearance } from '@luft/extension-api';
import type { ApiContext } from '../api/v1/core/context.ts';
import { readKeys, watchDconf } from '../platform/dconf.ts';
import { state, watch } from './state.ts';

const font = '/org/gnome/desktop/interface/font-name';
const scale = '/org/gnome/desktop/interface/text-scaling-factor';
const animations = '/org/gnome/desktop/interface/enable-animations';
const reduced = '/org/gnome/desktop/a11y/interface/reduced-motion';

function preferences() {
  const keys = readKeys<{ [font]: string; [scale]: number; [animations]: boolean; [reduced]: string }>([font, scale, animations, reduced]);
  return {
    font: (keys[font] ?? 'Open Runde').replace(/\s+\d+(?:\.\d+)?(?:px)?$/, '').replace(/(?:\s+(?:Bold|Italic|Regular|Semi-Bold|Oblique|Medium))+$/, ''),
    textScale: keys[scale] ?? 1,
    reducedMotion: keys[reduced] === 'reduce' || keys[animations] === false,
  };
}

const listeners = new Set<() => void>();
let settings: ReturnType<typeof preferences>;
let clients = 0;
let stop: () => void;
export const motionEnabled = () => !settings.reducedMotion;

function scheme() {
  const { accent, wallpaperAccent, colors, dark, squareCorners } = state();
  return JSON.stringify([accent, wallpaperAccent, colors, dark, squareCorners]);
}

function followAppearance() {
  settings = preferences();
  const unwatchDconf = watchDconf(() => {
    const next = preferences();
    if (next.font === settings.font && next.textScale === settings.textScale && next.reducedMotion === settings.reducedMotion) return;
    settings = next;
    for (const listener of listeners) listener();
  });
  let previous = scheme();
  const unwatch = watch(['accent', 'wallpaperAccent', 'colors', 'dark', 'squareCorners'], () => {
    const next = scheme();
    if (previous === next) return;
    previous = next;
    for (const listener of listeners) listener();
  });
  return () => { unwatchDconf(); unwatch(); };
}

export function appearance(context: ApiContext): Appearance {
  if (++clients === 1) stop = followAppearance();
  context.scope.disposable(() => { if (!--clients) stop(); });
  return {
    get accent() { return state().accent; },
    get wallpaperAccent() { return state().wallpaperAccent; },
    get dark() { return state().dark; },
    get colors() { return state().colors; },
    get squareCorners() { return state().squareCorners; },
    get font() { return settings.font; },
    get textScale() { return settings.textScale; },
    get reducedMotion() { return settings.reducedMotion; },
    onChanged(changed) {
      const listener = context.scope.guard(changed);
      listeners.add(listener);
      return context.scope.disposable(() => listeners.delete(listener));
    },
  };
}
