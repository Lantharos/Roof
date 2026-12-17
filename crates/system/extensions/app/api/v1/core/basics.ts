import type { Disposable, Session, Settings, Storage, Timers } from '@luft/extension-api';

import { after, cancel } from '../../../platform/native.ts';
import { clockChanges } from '../clock.ts';
import type { ApiContext } from './context.ts';

export function settingsApi({ values, scope }: ApiContext): Settings {
  return {
    get: key => values.get(key) as never,
    set: (key, value) => values.set(key, value),
    onChanged: changed => scope.disposable(values.watch(scope.guard(changed))),
  };
}

export function timer(scope: ApiContext['scope'], milliseconds: number, callback: () => void, repeat: boolean): Disposable {
  let id = 0;
  const handle = scope.disposable(() => cancel(id));
  const arm = () => {
    id = after(Math.max(0, milliseconds), () => {
      if (repeat) arm();
      else handle.dispose();
      scope.run(callback);
    });
  };
  arm();
  return handle;
}

export function timersApi({ scope }: ApiContext): Timers {
  return {
    timeout: (milliseconds, callback) => timer(scope, milliseconds, callback, false),
    interval: (milliseconds, callback) => timer(scope, milliseconds, callback, true),
    onClockChanged: changed => scope.disposable(clockChanges.watch(scope.guard(changed))),
  };
}

export function sessionApi({ desktop, scope }: ApiContext): Session {
  return {
    get active() {
      return desktop.active;
    },
    onChanged: changed => {
      const guarded = scope.guard(changed);
      let active = desktop.active;
      return scope.disposable(desktop.watch(() => {
        if (desktop.active === active) return;
        active = desktop.active;
        guarded();
      }));
    },
  };
}

export function storageApi({ stored }: ApiContext): Storage {
  return {
    get: key => stored.get(key) as never,
    set: (key, value) => stored.set(key, value),
    delete: key => stored.delete(key),
    keys: () => stored.keys(),
  };
}
