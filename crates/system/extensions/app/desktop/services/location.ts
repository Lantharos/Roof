import type { Coordinates, Location } from '@luft/extension-api';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { call, property, subscribe, typed } from '../../platform/dbus.ts';
import { readKeys, watchDconf } from '../../platform/dconf.ts';
import { after, cancel } from '../../platform/native.ts';
import { monotonicMs } from '../../platform/system.ts';

const geoclue = 'org.freedesktop.GeoClue2';
const client = geoclue + '.Client';
const enabled = '/org/gnome/system/location/enabled';
const maximum = '/org/gnome/system/location/max-accuracy-level';
const interval = 10 * 60 * 1000;
const cityAccuracy = 4;
const movedKm = 5;
const earthRadiusKm = 6371;

export function locationAllowed() {
  const settings = readKeys([enabled, maximum]);
  return settings[enabled] === true && settings[maximum] !== 'none';
}

async function locate(): Promise<Coordinates | null> {
  const [path] = await call<[string]>('system', geoclue, '/org/freedesktop/GeoClue2/Manager', geoclue + '.Manager', 'GetClient');
  const set = (key: string, type: string, value: unknown) =>
    call('system', geoclue, path, 'org.freedesktop.DBus.Properties', 'Set', 'ssv', [client, key, typed(type, value)]);
  await set('DesktopId', 's', 'com.lantharos.Roof.Extensions');
  await set('RequestedAccuracyLevel', 'u', cityAccuracy);
  if (!locationAllowed()) return null;
  const found = Promise.withResolvers<string | null>();
  const timer = after(30000, () => found.resolve(null));
  const unwatch = subscribe('system', { sender: geoclue, path, interface: client, member: 'LocationUpdated' },
    ({ args }) => found.resolve(String(args[1])));
  const revoke = watchDconf(() => { if (!locationAllowed()) found.resolve(null); });
  try {
    await call('system', geoclue, path, client, 'Start');
    const initial = await property<string>('system', geoclue, path, client, 'Location');
    if (initial !== '/') found.resolve(initial);
    const point = await found.promise;
    if (!point || !locationAllowed()) return null;
    const read = (name: string) => property<number>('system', geoclue, point, geoclue + '.Location', name);
    const [latitude, longitude, accuracy] = await Promise.all([read('Latitude'), read('Longitude'), read('Accuracy')]);
    if (Math.abs(latitude) > 90 || Math.abs(longitude) > 180 || accuracy < 0) return null;
    return { latitude, longitude, accuracy };
  } finally {
    cancel(timer);
    unwatch();
    revoke();
    await call('system', geoclue, path, client, 'Stop');
  }
}

let cached: Coordinates | null = null;
let at = 0;
let pending: Promise<Coordinates | null> | null = null;
let last: Coordinates | null = null;
let timer = 0;
const listeners = new Set<(point: Coordinates) => void>();

export async function whereabouts() {
  if (!locationAllowed()) return null;
  if (cached && monotonicMs() - at < interval) return cached;
  return pending ??= locate().catch(() => null).then(point => {
    pending = null;
    if (!point || !locationAllowed()) return null;
    at = monotonicMs();
    cached = point;
    return point;
  });
}

function kilometresBetween(a: Coordinates, b: Coordinates): number {
  const radians = (degrees: number) => degrees * Math.PI / 180;
  const latitude = radians(b.latitude - a.latitude);
  const longitude = radians(b.longitude - a.longitude);
  const h = Math.sin(latitude / 2) ** 2 + Math.cos(radians(a.latitude)) * Math.cos(radians(b.latitude)) * Math.sin(longitude / 2) ** 2;
  return 2 * earthRadiusKm * Math.asin(Math.sqrt(h));
}

async function check() {
  const now = await whereabouts();
  if (!listeners.size || !locationAllowed()) return;
  if (!timer) timer = after(interval, () => { timer = 0; void check(); });
  if (!now) return;
  if (!last) last = now;
  else if (kilometresBetween(last, now) >= movedKm) {
    last = now;
    for (const notify of listeners) notify({ ...now });
  }
}

watchDconf(() => {
  if (!cached && !listeners.size) return;
  if (!locationAllowed()) {
    cached = last = null;
    if (timer) cancel(timer);
    timer = 0;
  } else if (listeners.size && !timer && !pending) void check();
});

export function location({ scope }: ApiContext): Location {
  return {
    async current() {
      const point = await whereabouts();
      return point && scope.open ? { ...point } : null;
    },
    onChanged(changed) {
      const notify = scope.guard(changed);
      listeners.add(notify);
      if (listeners.size === 1) void check();
      return scope.disposable(() => {
        listeners.delete(notify);
        if (listeners.size) return;
        if (timer) cancel(timer);
        last = null;
        timer = 0;
      });
    },
  };
}
