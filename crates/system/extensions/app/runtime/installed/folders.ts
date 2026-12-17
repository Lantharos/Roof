import type { Manifest } from '@luft/extension-api';

import { folders, join, kindOf, readToml } from '../../platform/files.ts';
import { dataDir, stateDir } from '../../platform/system.ts';
import { MANIFEST } from '../layout.ts';
import { ID, parseManifest } from '../manifest.ts';
import { onlySystemCanChange, sources, unreviewed, vouchedFor, type Origin, type Source } from './origins.ts';
import { approvedFolders } from './unreviewed.ts';

export interface Installed {
  id: string;
  path: string;
  origin: Origin;
  systemOwned: boolean;
  inShell: boolean;
  manifest: Manifest | null;
  problem: string | null;
  ignored: string[];
}

interface Looking {
  folders: Map<string, string>;
  unreviewedInShell: boolean;
}

function originOf(id: string, path: string, source: Source, systemOwned: boolean, approved: Map<string, string>): Origin {
  if (source.heldBySystem && !systemOwned) return 'own';
  if (source.origin === 'own' && approved.get(id) === path) return 'folder';
  return source.origin;
}

function read(id: string, source: Source, { folders: approved, unreviewedInShell }: Looking): Installed {
  const path = join(source.folder, id);
  const systemOwned = source.heldBySystem && onlySystemCanChange(path);
  const origin = originOf(id, path, source, systemOwned, approved);
  const inShell = unreviewed(origin) ? unreviewedInShell : vouchedFor(origin);
  const found: Installed = { id, path, origin, systemOwned, inShell, manifest: null, problem: null, ignored: [] };
  const { document, error } = readToml(join(path, MANIFEST));
  try {
    if (!document) throw new Error(`${MANIFEST} can't be read: ${error}`);
    const manifest = parseManifest(document);
    if (manifest.id !== id) found.problem = `its manifest names ${manifest.id}, not its folder's name`;
    else found.manifest = manifest;
  } catch (failure) {
    found.problem = (failure as Error).message;
  }
  return found;
}

function collect(found: Map<string, Installed>, id: string, source: Source, looking: Looking): void {
  const earlier = found.get(id);
  if (earlier) earlier.ignored.push(join(source.folder, id));
  else found.set(id, read(id, source, looking));
}

export function findOne(id: string, unreviewedInShell: boolean): Installed | null {
  if (!ID.test(id)) throw new Error("Invalid extension ID");
  const found = new Map<string, Installed>();
  const looking = { folders: approvedFolders(), unreviewedInShell };
  for (const source of sources())
    if (kindOf(join(source.folder, id)) === 'folder') collect(found, id, source, looking);
  return found.get(id) ?? null;
}

export function discover(unreviewedInShell: boolean): Installed[] {
  const found = new Map<string, Installed>();
  const looking = { folders: approvedFolders(), unreviewedInShell };
  for (const source of sources())
    for (const id of folders(source.folder)) collect(found, id, source, looking);
  return [...found.values()].sort((a, b) => a.id.localeCompare(b.id));
}

export const dataFolder = (id: string) => join(dataDir, 'luft', 'extension-data', id);

export const storageFile = (id: string) => join(stateDir, 'luft', 'extension-storage', `${id}.json`);
