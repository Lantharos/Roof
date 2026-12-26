import type { EffectWindow, SurfaceDisplay } from '@luft/extension-api';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { sync } from '../../platform/native.ts';
import { state, watch } from '../state.ts';
import { send } from './renderer.ts';

export let screens: SurfaceDisplay[] = [];
export const changes = new Set<() => void>();
let subscribers = 0;
let ready = Promise.withResolvers<void>();

export function graphics(scope: ApiContext['scope']) {
  if (++subscribers === 1) send({ listen: true });
  scope.disposable(() => {
    if (--subscribers) return;
    send({ listen: false });
    screens = [];
    ready.resolve();
    ready = Promise.withResolvers<void>();
  });
  return ready.promise;
}

export const listening = () => subscribers > 0;

const appIds = new Map<string, string | null>();
let appsKnown = 0;
/** Kestrel names windows as their apps do, which isn't always how their desktop files do. */
function nameApps() {
  if (appsKnown !== state()?.apps.length) {
    appsKnown = state()?.apps.length ?? 0;
    appIds.clear();
  }
  for (const screen of screens) for (const window of screen.windows) {
    const { info } = window as typeof window & { info: EffectWindow };
    const raw = info.appId;
    if (!raw) continue;
    let id = appIds.get(raw);
    if (id === undefined) appIds.set(raw, id = sync<string | null>('appId', raw));
    info.appId = id;
  }
}

let lastTaskbar = '';
function taskbars() {
  if (!state()) return;
  lastTaskbar = JSON.stringify(state().taskbar);
  screens = screens.map(screen => ({ ...screen, taskbar: state().taskbar.filter(part => part.output === screen.id) }));
}
watch(['taskbar'], () => {
  if (!screens.length || JSON.stringify(state().taskbar) === lastTaskbar) return;
  taskbars();
  for (const change of [...changes]) change();
});

export function layOut(layout: SurfaceDisplay[]) {
  if (!subscribers || !layout.length) return;
  screens = layout;
  nameApps();
  taskbars();
  ready.resolve();
  for (const change of [...changes]) change();
}
