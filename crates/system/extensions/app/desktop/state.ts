import type { ElementLayout, Surface, TaskbarOutline } from "@luft/extension-api";
import type { Playing } from "./media.ts";
import { after, command } from '../platform/native.ts';
import type { ApiContext } from '../api/v1/core/context.ts';

interface State {
  active: boolean;
  wallpaperVisible: boolean;
  canType: boolean;
  taskbar: (Surface & TaskbarOutline & { output: string })[];
  panels: { kind: "quick-settings" | "gust" | "notifications"; width: number; height: number; output: string; radius: number }[];
  element: ElementLayout;
  vertical: string[];
  barElements: string[];
  apps: { id: string; name: string; icon: string }[];
  players: Playing[];
  audio?: { monitor?: string | null; output: string; outputs: { name: string; description: string; percent: number; muted: boolean }[] };
  dark: boolean;
  accent: string;
  wallpaperAccent: string;
  colors: Record<string, string>;
  squareCorners: boolean;
  banners: boolean;
  notices: { id: number; name: string }[];
  privacy: string[];
  onBattery: boolean;
  saving: boolean;
  screens: { name: string; id: number; width: number; height: number; main: boolean; scale: number; work: { x: number; y: number; width: number; height: number } }[];
}

interface Event {
  state?: State;
  control?: number;
  action?: string;
  value?: unknown;
}

type Entry = { render(): object; act(action: string, value: unknown): void };
const entries = new Map<number, Entry>();
const automaticActions = new Set(['search', 'close', 'hover', 'visible', 'preview']);
const listeners = new Set<() => void>();
let next = 0;
let scheduled = 0;
let current: State;
const artwork = new Set<string>();
export const playerArtwork = (path: string) => artwork.has(path);
export const ready = Promise.withResolvers<void>();
export const state = () => current;

export function watch(listener: () => void) {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

export function observe(context: ApiContext, read: (value: State) => unknown) {
  return (changed: () => void) => {
    let previous = JSON.stringify(read(current));
    const guarded = context.scope.guard(changed);
    return context.scope.disposable(watch(() => {
      const value = JSON.stringify(read(current));
      if (previous === value) return;
      previous = value;
      guarded();
    }));
  };
}

export function refresh() {
  scheduled ||= after(0, () => {
    scheduled = 0;
    command('emit', 0, { signal: 'ViewsChanged' });
  });
}

export function register(context: ApiContext, kind: string, render: () => object, act: Entry['act']) {
  const control = ++next;
  const automatic = context.scope.guard(act);
  const person = context.fromPerson(act);
  entries.set(control, {
    render: () => ({ control, kind, extension: context.manifest.id, ...context.scope.run(render) }),
    act: (action, value) => (automaticActions.has(action) ? automatic : person)(action, value),
  });
  refresh();
  return context.scope.disposable(() => {
    entries.delete(control);
    refresh();
  });
}

export function event({ state, control, action, value }: Event) {
  if (state) {
    current = state;
    for (const { cover } of state.players) {
      if (!cover) continue;
      artwork.delete(cover);
      artwork.add(cover);
    }
    while (artwork.size > 64) artwork.delete(artwork.values().next().value!);
    ready.resolve();
    for (const listener of [...listeners]) if (listeners.has(listener)) listener();
  }
  if (control && action && current.active) entries.get(control)?.act(action, value);
  return [...entries.values()].map(entry => entry.render()).concat(actions.splice(0));
}

const actions: object[] = [];
export function quickAction(action: string, details: object) {
  actions.push({ kind: 'quickAction', control: ++next, request: { action, input: false, ...details } });
  refresh();
}

export function builtIn(kind: string, render: () => object, act: Entry['act']) {
  const control = ++next;
  entries.set(control, { render: () => ({ control, kind, ...render() }), act });
  refresh();
  return () => {
    entries.delete(control);
    refresh();
  };
}
