import type { Manifest } from '@luft/extension-api';

import type { Desktop } from '../../../desktop/desktop.ts';
import type { Running } from '../../../platform/process.ts';
import type { Gestures } from '../../../runtime/gestures.ts';
import type { ExtensionPage } from '../../../runtime/page.ts';
import type { Scope } from '../../../runtime/scope.ts';
import type { GrabbedShortcuts } from '../../../runtime/shortcuts.ts';
import type { ExtensionStore } from '../../../runtime/store.ts';
import type { StoredValues } from '../../../runtime/storage.ts';
import type { Translations } from '../../../runtime/translations.ts';
import type { SettingValues } from '../../../runtime/values.ts';

export interface ApiContext {
  readonly manifest: Manifest;
  readonly name: string;
  readonly path: string;
  readonly dataPath: string;
  readonly desktop: Desktop;
  readonly scope: Scope;
  readonly translations: Translations;
  readonly values: SettingValues;
  readonly stored: StoredValues;
  readonly store: ExtensionStore;
  readonly page: ExtensionPage;
  readonly shortcuts: { current: GrabbedShortcuts | null };
  readonly gestures: Gestures;
  readonly helpers: Set<Running>;
  readonly chosen: Set<string>;
  readonly inShell: boolean;
  openSettings(): void;
  fromPerson<Args extends unknown[], Result>(callback: (...args: Args) => Result): (...args: Args) => Result | undefined;
}
