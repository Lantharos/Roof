import type { ElementLayout, Surface, TaskbarOutline } from "@luft/extension-api";
import type { Playing } from "./media.ts";
import { after, command } from '../platform/native.ts';
import type { ApiContext } from '../api/v1/core/context.ts';

interface State {
  active: boolean;
  taskbar: (Surface & TaskbarOutline & { output: string })[];
  element: ElementLayout;
  apps: { id: string; name: string }[];
  players: Playing[];
  audio?: { monitor?: string | null; output: string; outputs: { name: string; description: string; percent: number; muted: boolean }[] };
  dark: boolean;
  accent: string;
  colors: Record<string, string>;
  squareCorners: boolean;
  banners: boolean;
  notices: { id: number; name: string }[];
  privacy: string[];
  onBattery: boolean;
  saving: boolean;
  screens: { name: string; id: number; width: number; height: number; main: boolean; scale: number }[];
}

interface Event {
  state?: State;
  control?: number;
  action?: string;
  value?: unknown;
}

type Entry = { render(): object; act(action: string, value: unknown): void };
const entries = new Map<number, Entry>();
const listeners = new Set<() => void>();
let next = 0;
let scheduled = 0;
let current: State;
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
    act: (action, value) => (action === 'search' || action === 'close' || action === 'hover' ? automatic : person)(action, value),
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
    ready.resolve();
    for (const listener of [...listeners]) listener();
  }
  if (control && action && current.active) entries.get(control)?.act(action, value);
  return [...entries.values()].map(entry => entry.render()).concat(actions.splice(0));
}

const actions: object[] = [];
export function quickAction(action: string, details: object) {
  actions.push({ kind: 'quickAction', control: ++next, request: { action, input: false, ...details } });
  refresh();
}
