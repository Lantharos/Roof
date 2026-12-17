import type { Manifest } from '@luft/extension-api';

import { sync } from '../platform/native.ts';

const excluded = new Set(sync<string[]>('sandboxLeavesOut'));

export function unsupportedInSandbox(manifest: Manifest): string | null {
  const missing: string[] = (manifest.permissions ?? []).filter(permission => excluded.has(permission));
  if (manifest.network?.listen?.length) missing.push('network listen');
  if (!missing.length) return null;
  return `${new Intl.ListFormat('en').format(missing)} requires approval to run inside the desktop`;
}
