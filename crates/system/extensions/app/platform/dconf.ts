import { request, stream, sync } from './native.ts';

const listeners = new Set<() => void>();
let watching = false;

export function readKeys<Values extends Record<string, unknown>>(keys: string[]): { [Key in keyof Values]: Values[Key] | null } {
  return sync('dconf', keys);
}

export const writeKey = (key: string, value: unknown) => request<null>('writeDconf', [key, value]);

export function watchDconf(changed: () => void): () => void {
  if (!watching) {
    watching = true;
    stream('watchDconf', null, () => listeners.forEach(listener => listener()));
  }
  listeners.add(changed);
  return () => listeners.delete(changed);
}
