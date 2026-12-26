import type { Manifest } from '@luft/extension-api';

import { canonical, claimable, reservedAccelerators } from '../desktop/controls/accelerators.ts';
import { readKeys } from '../platform/dconf.ts';
import type { ExtensionStore } from './store.ts';

export interface GrabbedShortcuts {
  readonly accelerators: Record<string, string[]>;
}

const APP_SHORTCUTS = '/com/lantharos/luft/global-shortcuts';

function appShortcuts(): string[] {
  const json = readKeys<Record<string, string>>([APP_SHORTCUTS])[APP_SHORTCUTS];
  const registered: Record<string, Record<string, { shortcuts: string[] }>> = JSON.parse(json || '{}');
  return Object.values(registered).flatMap(shortcuts => Object.values(shortcuts).flatMap(shortcut => shortcut.shortcuts));
}

export function chosenShortcuts(id: string, manifest: Manifest, store: ExtensionStore): Record<string, string[]> {
  const choices = store.shortcutChoices;
  const taken = new Set([
    ...reservedAccelerators(), ...appShortcuts().map(canonical),
    ...Object.entries(choices).filter(([other]) => other !== id).flatMap(([, keys]) => Object.values(keys).flat().map(canonical)),
    ...Object.values(choices[id] ?? {}).flat().map(canonical),
  ]);
  return Object.fromEntries((manifest.shortcuts ?? []).map(shortcut => {
    const chosen = choices[id]?.[shortcut.key];
    if (chosen) return [shortcut.key, chosen];
    const fallback = shortcut.default;
    const free = !!fallback && claimable(fallback) && !taken.has(canonical(fallback));
    if (free) taken.add(canonical(fallback));
    return [shortcut.key, free ? [fallback] : []];
  }));
}
