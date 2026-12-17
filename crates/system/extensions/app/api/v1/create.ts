import type { Basics } from '@luft/extension-api';

import { makeFolder } from '../../platform/files.ts';
import { sessionApi, settingsApi, storageApi, timersApi } from './core/basics.ts';
import type { ApiContext } from './core/context.ts';
import { deleteFile, readText, writeText } from './core/files.ts';
import { capabilityProperty, grantedCapabilities } from './core/granted.ts';
import { helperApi } from './core/helper.ts';
import { opener } from './core/opening.ts';
import { peersApi } from './core/peers.ts';
import { secretsApi } from './services/secrets.ts';
import { settingsPageApi } from './ui/settingsPage/settingsPage.ts';

export function createApi(context: ApiContext): Readonly<Basics & Record<string, unknown>> {
  const { desktop, manifest, scope, translations } = context;
  const services = desktop.services(context);
  const api: Basics & Record<string, unknown> = {
    desktop: services.desktop,
    power: services.power,
    widgets: services.widgets,
    appearance: services.appearance,
    pickFiles: services.pickFiles,
    chooseFiles: services.chooseFiles,
    saveFile: services.saveFile,
    id: manifest.id,
    version: manifest.version,
    path: context.path,
    get dataPath() {
      makeFolder(context.dataPath);
      return context.dataPath;
    },
    settings: settingsApi(context),
    settingsPage: settingsPageApi(context),
    storage: storageApi(context),
    secrets: secretsApi(context),
    peers: peersApi(context),
    timers: timersApi(context),
    session: sessionApi(context),
    t: (id, args) => translations.t(id, args),
    open: opener(context),
    openSettings: context.openSettings,
    deleteFile: path => deleteFile(context, path),
    readText: path => readText(context, path),
    writeText: (path, text) => writeText(context, path, text),
    onDisable: cleanup => scope.onDisable(cleanup),
  };
  for (const key of grantedCapabilities(manifest)) {
    api[capabilityProperty(key)] = key === 'helper' ? helperApi(context) : desktop.capability(key, context);
  }
  return Object.freeze(api);
}
