import type { ClockChange } from '@luft/extension-api';

import { subscribe } from '../../platform/dbus.ts';
import { watchFile } from '../../platform/files.ts';
import { natives, stream } from '../../platform/native.ts';

export const ZONE_FILE = '/etc/localtime';
const listeners = new Set<(cause: ClockChange) => void>();
let started = false;

const announce = (cause: ClockChange) => [...listeners].forEach(listener => listener(cause));

function start(): void {
  started = true;
  stream('watchClock', null, () => announce('clock'));
  watchFile(ZONE_FILE, () => {
    natives.zoneChanged();
    announce('time-zone');
  });
  subscribe('system', { interface: 'org.freedesktop.login1.Manager', member: 'PrepareForSleep', path: '/org/freedesktop/login1' }, ({ args: [sleeping] }) => {
    if (!sleeping) announce('wake');
  });
}

export const clockChanges = {
  watch(listener: (cause: ClockChange) => void): () => void {
    if (!started) start();
    listeners.add(listener);
    return () => listeners.delete(listener);
  },
};
