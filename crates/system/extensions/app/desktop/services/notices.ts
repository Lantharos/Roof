import type { DoNotDisturb, Notifications } from '@luft/extension-api';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { call, subscribe, typed } from '../../platform/dbus.ts';
import { observe, register, state } from '../state.ts';

const service = 'org.freedesktop.Notifications';
const path = '/org/freedesktop/Notifications';
const holds = new Set<symbol>();
const changed = new Set<() => void>();
const holding = () => !state().banners || holds.size > 0;
const update = () => [...changed].forEach(listener => listener());

function watch(context: ApiContext, callback: () => void) {
  const listener = context.scope.guard(callback);
  changed.add(listener);
  const sub = observe(context, ['banners'], s => s.banners)(listener);
  return context.scope.disposable(() => { sub.dispose(); changed.delete(listener); });
}

export function doNotDisturb(context: ApiContext): DoNotDisturb {
  return {
    get holding() { return holding(); },
    onChanged: callback => watch(context, callback),
    hold() {
      const start = new Set(state().notices.map(n => n.id));
      const held = () => {
        const counts = new Map<string, number>();
        for (const n of state().notices) if (!start.has(n.id) && n.name !== context.name) counts.set(n.name, (counts.get(n.name) ?? 0) + 1);
        return [...counts].map(([app, count]) => ({ app, count })).sort((a, b) => b.count - a.count);
      };
      const token = Symbol();
      const control = register(context, 'hold', () => ({ name: context.name }), context.openSettings);
      const disposable = context.scope.disposable(() => { holds.delete(token); control.dispose(); update(); });
      holds.add(token);
      update();
      return {
        ...disposable,
        get held() { return held(); },
        release() { disposable.dispose(); return held(); },
        onHeld: observe(context, ['notices'], s => s.notices),
      };
    },
  };
}

export function notifications(context: ApiContext): Notifications {
  return {
    get heldBack() { return holding(); },
    onHeldBackChanged: callback => watch(context, callback),
    send(options) {
      const actions = new Map<string, () => void>();
      const buttons: string[] = [];
      if (options.onActivate) { actions.set('default', options.onActivate); buttons.push('default', ''); }
      for (const action of options.actions ?? []) {
        const key = String(actions.size);
        actions.set(key, action.onActivate);
        buttons.push(key, action.label);
      }
      let id: number | null = null;
      let closed = false;
      const match = { sender: service, interface: service, path };
      const invoked = subscribe('session', { ...match, member: 'ActionInvoked' }, ({ args }) => {
        const callback = actions.get(String(args[1]));
        if (args[0] === id && callback) context.fromPerson(callback)();
      });
      const dismissed = subscribe('session', { ...match, member: 'NotificationClosed' }, ({ args }) => {
        if (args[0] === id) { id = null; handle.dispose(); }
      });
      const close = (number: number) => void call('session', service, path, service, 'CloseNotification', 'u', [number]).catch(console.warn);
      const handle = context.scope.disposable(() => {
        closed = true;
        invoked(); dismissed();
        if (id !== null) close(id);
      });
      void call<[number]>('session', service, path, service, 'Notify', 'susssasa{sv}i',
        [context.name, 0, 'application-x-addon-symbolic', options.title, options.body ?? '', buttons, { urgency: typed('y', options.urgent ? 2 : 1) }, -1])
        .then(([number]) => { if (closed) close(number); else id = number; }, error => { console.warn(error); handle.dispose(); });
      return handle;
    },
  };
}
