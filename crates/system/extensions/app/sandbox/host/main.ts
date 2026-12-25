import '../../platform/globals.ts';
import { natives, command } from '../../platform/native.ts';
import { readText } from '../../platform/files.ts';

import { helperApi } from '../../api/v1/core/helper.ts';
import { capabilityProperty, grantedCapabilities } from '../../api/v1/core/granted.ts';
import type { Capability, SettingValue } from '@luft/extension-api';
import { MODULE } from '../../runtime/layout.ts';
import { Scope } from '../../runtime/scope.ts';
import { Translations } from '../../runtime/translations.ts';
import type { Init } from '../protocol.ts';
import { basicsApi, type HostContext, SettingsMirror } from './basics.ts';
import { Link } from './link.ts';
import { calendarApi, clipboardApi, doNotDisturbApi, locationApi, networkApi, shortcutsApi, weatherApi } from './services.ts';
import { callsApi, inputSoundsApi, lockedSoundsApi, mediaApi, soundsApi } from './sound.ts';
import { notificationsApi, popupsApi, quickSettingsApi, searchApi, taskbarApi } from './surfaces.ts';

type Part = (context: HostContext) => unknown;

const PARTS: Partial<Record<Capability, Part>> = {
  'quick-settings': quickSettingsApi,
  'taskbar': taskbarApi,
  'search': searchApi,
  'notifications': notificationsApi,
  'weather': weatherApi,
  'location': locationApi,
  'media': mediaApi,
  'popups': popupsApi,
  'sounds': soundsApi,
  'calls': callsApi,
  'locked-sounds': lockedSoundsApi,
  'input-sounds': inputSoundsApi,
  'do-not-disturb': doNotDisturbApi,
  'clipboard': clipboardApi,
  'calendar': calendarApi,
  'helper': helperApi,
  'shortcuts': shortcutsApi,
  'network': networkApi,
};


let scope: Scope | null = null;
let settings: SettingsMirror | null = null;
const writing = new Set<Promise<unknown>>();

Object.assign(globalThis, { print: (...args: unknown[]) => console.log(...args) });

async function enable(init: Init): Promise<void> {
  const running = scope = new Scope(init.manifest.id, error => link.failed(error));
  const context: HostContext = {
    link, scope: running, manifest: init.manifest, path: init.path, dataPath: init.dataPath, translations: new Translations(init.path), writing, helpers: new Set(),
  };
  settings = new SettingsMirror(context, new Map(Object.entries(init.settings)));
  const extension: Record<string, unknown> = basicsApi(context, init, settings) as never;
  for (const capability of grantedCapabilities(init.manifest)) {
    const part = PARTS[capability];
    if (!part) throw new Error(`${capability} isn't available to extensions from your own folder`);
    extension[capabilityProperty(capability)] = part(context);
  }
  const path = `${init.path}/${MODULE}`;
  const source = readText(path);
  if (source === null) throw new Error(`cannot read ${path}`);
  const [loaded, module] = natives.load(source, `file://${path}`);
  await loaded;
  if (typeof module.default !== 'function') throw new Error(`${MODULE} has no default export to call`);
  await (module.default as (extension: object) => unknown)(Object.freeze(extension));
}

async function disable(): Promise<void> {
  scope?.dispose();
  scope = null;
  await Promise.allSettled([...writing]);
  command('quit', 0);
}

const link = new Link({
  init: init => enable(init).then(() => link.ready(), error => link.failed(error)),
  setting: (key, value) => settings?.changed(key, value as SettingValue),
  disable: () => void disable(),
});
