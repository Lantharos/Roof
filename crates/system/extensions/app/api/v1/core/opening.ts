import { sync } from '../../../platform/native.ts';
import { openUri } from '../../../platform/open.ts';
import type { ApiContext } from './context.ts';
import { confinedPath, reachableFolders } from './confined.ts';

const LINKS = new Set(['https', 'mailto', 'schelf']);

interface Looked {
  folder: boolean;
  file: boolean;
  executable: boolean;
  elf: boolean;
  script: boolean;
}

function refuseRunnable(path: string): void {
  const looked = sync<Looked | null>('mime', path);
  if (looked?.folder) return;
  if (!looked?.file || looked.executable || looked.elf || looked.script || /\.(desktop|appimage)$/i.test(path))
    throw new Error(`${path} is a program or launcher, which extensions can't open`);
}

function openable(context: ApiContext, uri: string): string {
  const scheme = /^([a-z][a-z0-9+.-]*):/i.exec(uri)?.[1]?.toLowerCase();
  if (scheme && LINKS.has(scheme)) return uri;
  if (scheme !== 'file') throw new Error(`${uri} isn't a web link, an email address or a file`);
  const path = decodeURIComponent(uri.replace(/^file:\/\/(localhost)?/i, ''));
  if (!path.startsWith('/')) throw new Error(`${uri} isn't a file`);
  const real = confinedPath(reachableFolders(context), path);
  refuseRunnable(real);
  return `file://${real.split('/').map(encodeURIComponent).join('/')}`;
}

export function opener(context: ApiContext): (uri: string) => void {
  return uri => {
    openUri(openable(context, uri));
  };
}
