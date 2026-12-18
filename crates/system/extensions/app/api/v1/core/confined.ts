import { join, kindOf } from '../../../platform/files.ts';
import { sync } from '../../../platform/native.ts';

const MAX_LINKS = 40;

function normalized(path: string, base = '/'): string[] {
  const parts: string[] = [];
  for (const part of (path.startsWith('/') ? path : `${base}/${path}`).split('/')) {
    if (!part || part === '.') continue;
    if (part === '..') parts.pop();
    else parts.push(part);
  }
  return parts;
}

export function realPath(path: string): string {
  const pending = normalized(path);
  let resolved = '/';
  for (let links = 0; pending.length;) {
    const next = join(resolved, pending.shift()!);
    if (kindOf(next) !== 'link') {
      resolved = next;
      continue;
    }
    if (++links > MAX_LINKS) throw new Error(`${path} goes through too many links`);
    const target = sync<string | null>('link', next);
    if (target === null) throw new Error(`${path} cannot be resolved`);
    pending.unshift(...normalized(target, resolved));
    resolved = '/';
  }
  return resolved;
}

const within = (path: string, folder: string) => path === folder || path.startsWith(folder.endsWith('/') ? folder : `${folder}/`);

export function confinedPath(folders: readonly string[], path: string): string {
  const real = realPath(path.startsWith('/') ? path : join(folders[0]!, path));
  if (!folders.some(folder => within(real, realPath(folder)))) throw new Error(`${path} is outside the extension's folders`);
  return real;
}

export function reachableFolders({ path, dataPath, chosen }: { path: string; dataPath: string; chosen: ReadonlySet<string> }): string[] {
  return [path, dataPath, ...chosen];
}
