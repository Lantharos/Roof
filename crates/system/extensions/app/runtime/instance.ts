import { graphics } from '../desktop/visuals/screens.ts';
import type { Manifest } from '@luft/extension-api';

import { API_VERSIONS } from '../api/versions.ts';
import type { ApiContext } from '../api/v1/core/context.ts';
import type { Desktop } from '../desktop/desktop.ts';
import { HostConnection } from "../sandbox/shell/connection.ts";
import type { Api } from "../sandbox/shell/served.ts";
import { grantedCapabilities } from "../api/v1/core/granted.ts";
import { natives, runAs } from '../platform/native.ts';
import { join, readText } from '../platform/files.ts';
import type { Running } from '../platform/process.ts';
import { dataFolder, type Installed } from './installed/folders.ts';
import { Gestures } from './gestures.ts';
import { MODULE } from './layout.ts';
import { ExtensionPage } from './page.ts';
import { Scope } from './scope.ts';
import type { GrabbedShortcuts } from './shortcuts.ts';
import { StoredValues } from './storage.ts';
import type { ExtensionStore } from './store.ts';
import { Translations } from './translations.ts';
import { SettingValues } from './values.ts';

export interface RuntimeServices {
  readonly desktop: Desktop;
  readonly store: ExtensionStore;
  readonly desktopReady: Promise<void>;
  failed(id: string, error: unknown): void;
  openSettings(id: string): void;
  pageChanged(id: string): void;
}

type Enable = (extension: object) => unknown;

export class ExtensionInstance {
  readonly values: SettingValues;
  readonly translations: Translations;
  readonly stored: StoredValues;
  readonly gestures = new Gestures();
  readonly shortcuts: { current: GrabbedShortcuts | null } = { current: null };
  readonly page: ExtensionPage;
  private scope: Scope | null = null;
  private loads = 0;
  private readonly helpers = new Set<Running>();

  constructor(readonly installed: Installed & { manifest: Manifest }, private readonly services: RuntimeServices) {
    this.values = new SettingValues(installed.id, installed.manifest.settings ?? [], services.store);
    this.translations = new Translations(installed.path);
    this.stored = new StoredValues(installed.id);
    this.page = new ExtensionPage(() => services.pageChanged(installed.id));
  }

  get id(): string {
    return this.installed.id;
  }

  get manifest(): Manifest {
    return this.installed.manifest;
  }

  get name(): string {
    return this.translations.has('extension-name') ? this.translations.t('extension-name') : this.manifest.name;
  }

  get description(): string {
    return this.translations.has('extension-description') ? this.translations.t('extension-description') : this.manifest.description ?? '';
  }

  running = false;

  get started(): boolean {
    return this.scope !== null;
  }

  async start(): Promise<void> {
    if (this.scope) return;
    const scope = this.scope = new Scope(this.id, error => this.services.failed(this.id, error));
    try {
      await this.services.desktopReady;
      if (this.installed.inShell && this.manifest.permissions?.some(p => p === "wallpaper" || p === "screen-effects")) await graphics(scope);
      if (this.scope !== scope) return;
      if (this.installed.inShell) await runAs(this.id, () => this.runInShell(scope));
      else await this.runSandboxed(scope);
      if (this.scope === scope) this.running = true;
    } catch (error) {
      if (this.scope !== scope) return;
      this.stop();
      throw error;
    }
  }

  private async runInShell(scope: Scope): Promise<void> {
    const enable = await this.load();
    if (this.scope !== scope) return;
    await enable(API_VERSIONS[this.manifest.api](this.context(scope)));
  }

  private async runSandboxed(scope: Scope): Promise<void> {
    const context = this.context(scope);
    const api = API_VERSIONS[this.manifest.api](context) as unknown as Api;
    const host = new HostConnection(api, context, new Set(grantedCapabilities(this.manifest)), error => this.services.failed(this.id, error));
    scope.disposable(() => host.stop());
    await host.start();
  }

  private context(scope: Scope): ApiContext {
    const gestures = this.gestures;
    return {
      manifest: this.manifest, name: this.name, path: this.installed.path, dataPath: dataFolder(this.id), desktop: this.services.desktop, scope,
      translations: this.translations, values: this.values, stored: this.stored, store: this.services.store, shortcuts: this.shortcuts, gestures,
      page: this.page, helpers: this.helpers, chosen: new Set(), inShell: this.installed.inShell,
      openSettings: () => this.services.openSettings(this.id),
      fromPerson: callback => (...args) => scope.run(() => {
        gestures.used();
        return callback(...args);
      }),
    };
  }

  private async load(): Promise<Enable> {
    const source = readText(join(this.installed.path, MODULE));
    if (source === null) throw new Error(`${MODULE} can't be read`);
    const [evaluated, namespace] = natives.load(source, `file://${join(this.installed.path, MODULE)}?${++this.loads}`);
    await evaluated;
    if (typeof namespace.default !== 'function') throw new Error(`${MODULE} has no default export to call`);
    return namespace.default as Enable;
  }

  stop(): void {
    const scope = this.scope;
    this.scope = null;
    this.running = false;
    scope?.dispose();
    this.stored.flush();
  }

  forget(): void {
    this.stop();
    this.translations.forget();
  }

  settingsChanged(): void {
    this.values.refresh();
    this.page.changed();
  }
}
