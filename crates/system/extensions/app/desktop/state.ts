import type { ElementLayout, Surface, TaskbarOutline } from "@luft/extension-api";
import type { Playing } from "./services/media.ts";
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
  audio: { monitor?: string | null; output: string; outputs: { name: string; description: string; percent: number; muted: boolean }[] } | null;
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

type Part = keyof State;

interface Event {
  state?: State;
  changes?: Partial<State>;
  control?: number;
  action?: string;
  value?: unknown;
  whole?: boolean;
}

type Entry = { owner: object; render(): object; act(action: string, value: unknown): void };
const entries = new Map<number, Entry>();
const dirty = new Set<number>();
const sent = new Map<number, string>();
const automaticActions = new Set(['search', 'close', 'hover', 'visible', 'preview']);
const listeners = new Map<() => void, readonly Part[]>();
let next = 0;
let scheduled = 0;
let current: State;
const artwork = new Set<string>();
export const playerArtwork = (path: string) => artwork.has(path);
export const ready = Promise.withResolvers<void>();
export const state = () => current;

export function watch(parts: readonly Part[], listener: () => void) {
  listeners.set(listener, parts);
  return () => { listeners.delete(listener); };
}

export function observe<P extends Part>(context: ApiContext, parts: readonly P[], read: (value: Pick<State, P>) => unknown) {
  return (changed: () => void) => {
    let previous = JSON.stringify(read(current));
    const guarded = context.scope.guard(changed);
    return context.scope.disposable(watch(parts, () => {
      const value = JSON.stringify(read(current));
      if (previous === value) return;
      previous = value;
      guarded();
    }));
  };
}

function announce() {
  scheduled ||= after(0, () => {
    scheduled = 0;
    command('emit', 0, { signal: 'ViewsChanged' });
  });
}

function mark(owner: object) {
  for (const [control, entry] of entries) if (entry.owner === owner) dirty.add(control);
}

export function refresh(owner: object) {
  mark(owner);
  announce();
}

function place(control: number, entry: Entry) {
  entries.set(control, entry);
  dirty.add(control);
  announce();
}

function remove(control: number) {
  entries.delete(control);
  dirty.add(control);
  announce();
}

export function register(context: ApiContext, kind: string, render: () => object, act: Entry['act']) {
  const control = ++next;
  const automatic = context.scope.guard(act);
  const person = context.fromPerson(act);
  place(control, {
    owner: context,
    render: () => ({ control, kind, extension: context.manifest.id, ...context.scope.run(render) }),
    act: (action, value) => (automaticActions.has(action) ? automatic : person)(action, value),
  });
  return context.scope.disposable(() => remove(control));
}

function follow(changes: Partial<State>) {
  for (const { cover } of changes.players ?? []) {
    if (!cover) continue;
    artwork.delete(cover);
    artwork.add(cover);
  }
  while (artwork.size > 64) artwork.delete(artwork.values().next().value!);
  for (const [listener, parts] of [...listeners]) if (listeners.has(listener) && parts.some(part => part in changes)) listener();
}

function views(whole: boolean) {
  if (whole) {
    sent.clear();
    for (const control of entries.keys()) dirty.add(control);
  }
  const changed: object[] = [];
  const removed: number[] = [];
  const marked = [...dirty].sort((a, b) => a - b);
  dirty.clear();
  for (const control of marked) {
    const entry = entries.get(control);
    if (!entry) {
      if (sent.delete(control)) removed.push(control);
      continue;
    }
    const view = entry.render();
    const text = JSON.stringify(view);
    if (sent.get(control) === text) continue;
    sent.set(control, text);
    changed.push(view);
  }
  if (!whole && !changed.length && !removed.length && !actions.length) return null;
  return { whole, changed, removed, actions: actions.splice(0) };
}

export function event({ state, changes, control, action, value, whole = false }: Event) {
  if (state || changes) for (const shown of entries.keys()) dirty.add(shown);
  if (state) {
    current = state;
    ready.resolve();
    follow(state);
  } else if (changes && current) {
    current = { ...current, ...changes };
    follow(changes);
  }
  const entry = control && entries.get(control);
  if (entry && action && current.active) {
    entry.act(action, value);
    mark(entry.owner);
  }
  return views(whole);
}

const actions: object[] = [];
export function quickAction(action: string, details: object) {
  actions.push({ action, input: false, ...details });
  announce();
}

export function builtIn(kind: string, render: () => object, act: Entry['act']) {
  const control = ++next;
  const handle = { refresh: () => refresh(handle), dispose: () => remove(control) };
  place(control, { owner: handle, render: () => ({ control, kind, ...render() }), act });
  return handle;
}
