import { command, endStream, request, stream, sync } from './native.ts';

export type Kind = 'folder' | 'file' | 'link' | 'other';

export const readText = (path: string) => sync<string | null>('read', path);
export const readToml = (path: string) => sync<{ document?: Record<string, unknown>; error?: string }>('toml', path);
export const kindOf = (path: string) => sync<Kind | null>('kind', path);
export const folders = (path: string) => sync<string[]>('folders', path);
export const filesEnding = (path: string, ending: string) => sync<string[]>('files', [path, ending]);
export const systemOnly = (path: string, file = false) => sync<boolean>('systemOnly', [path, file]);
export const resolve = (path: string) => sync<string | null>('resolve', path);
export const makeFolder = (path: string) => sync<null>('makeFolder', path);
export const removeTree = (path: string) => sync<null>('remove', path);
export const copyFile = (from: string, to: string) => sync<null>('copy', [from, to]);
export const writeNow = (path: string, text: string) => sync<null>('writeNow', [path, text]);
export const writeText = (path: string, text: string) => request<null>('write', [path, text]);

export const join = (...parts: string[]) => parts.join('/').replace(/\/+/g, '/');
export const parent = (path: string) => path.replace(/\/[^/]*\/?$/, '') || '/';
export const baseName = (path: string) => path.replace(/\/$/, '').split('/').at(-1) ?? '';

export function watchFile(path: string, changed: () => void): () => void {
  const id = stream('watchFile', path, changed);
  return () => {
    endStream(id);
    command('unwatchFile', id);
  };
}
