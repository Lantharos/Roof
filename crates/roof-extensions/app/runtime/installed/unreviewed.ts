import { call } from '../../platform/dbus.ts';
import { join, readText } from '../../platform/files.ts';
import { onlySystemCanChangeFile, unreviewedSource } from './origins.ts';

const PACKAGES = 'com.lantharos.Packages1';
const PACKAGES_PATH = '/com/lantharos/Packages1';
const FOLDERS = '.folders.json';
const CALL_TIMEOUT = 60000;

export function approvedFolders(): Map<string, string> {
  const source = unreviewedSource();
  const record = join(source.folder, FOLDERS);
  if (source.heldBySystem && !onlySystemCanChangeFile(record)) return new Map();
  try {
    const folders = JSON.parse(readText(record) ?? '{}') as Record<string, unknown>;
    return new Map(Object.entries(folders).filter((entry): entry is [string, string] => typeof entry[1] === 'string'));
  } catch {
    return new Map();
  }
}

export async function removeUnreviewed(id: string): Promise<void> {
  await call('system', PACKAGES, PACKAGES_PATH, PACKAGES, 'RemoveUnreviewedExtension', 's', [id], { timeout: CALL_TIMEOUT });
}

export async function removeFromStoreFolder(id: string): Promise<void> {
  await call('system', PACKAGES, PACKAGES_PATH, PACKAGES, 'RemoveExtension', 's', [id], { timeout: CALL_TIMEOUT, interactive: true });
}
