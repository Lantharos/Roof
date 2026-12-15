import { sync } from './native.ts';

const env = (name: string) => sync<string | null>('env', name);
const home = env('HOME') ?? '/';

export const uid = sync<number>('uid');
export const dataDir = env('XDG_DATA_HOME') ?? `${home}/.local/share`;
export const stateDir = env('XDG_STATE_HOME') ?? `${home}/.local/state`;
export const getenv = env;

export const monotonicMs = () => sync<number>('now') / 1000;

export function language(): string {
  const chosen = env('LC_ALL') || env('LC_MESSAGES') || env('LANG') || 'en';
  const [tag] = chosen.split('.');
  return tag === 'C' || tag === 'POSIX' ? 'en' : tag!.replace('_', '-');
}

const fromBuild = sync<boolean>('development');

export const developmentPath = (name: string) => fromBuild ? env(name) || null : null;
