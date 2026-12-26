import { runSandboxedTurnedOffHelper } from '../sandbox/shell/launch.ts';
import type { SettingValue } from '@luft/extension-api';

import { runTurnedOffHelper } from '../api/v1/core/helper.ts';
import { forgetSecrets } from '../api/v1/services/secrets.ts';
import type { Desktop } from '../desktop/desktop.ts';
import { watchReserved } from '../desktop/controls/accelerators.ts';
import { kindOf, removeTree } from '../platform/files.ts';
import { whenStopped } from '../platform/native.ts';
import { openSettings } from '../platform/open.ts';
import { unsupportedInSandbox } from './sandbox.ts';
import { DeveloperTools } from '../system/developerTools.ts';
import { askLuftVersion, luftVersionAtLeast, rememberedLuftVersion } from '../system/luftVersion.ts';
import { Policy } from '../system/policy.ts';
import { CrashGuard } from './crashes/guard.ts';
import { dataFolder, discover, findOne, type Installed } from './installed/folders.ts';
import { reviewed, unreviewed } from './installed/origins.ts';
import { removeFromStoreFolder, removeUnreviewed } from './installed/unreviewed.ts';
import { ExtensionInstance, type RuntimeServices } from './instance.ts';
import { noticeTurnedOff } from './notices.ts';
import { ExtensionStore, type Problem, type ProblemKind } from './store.ts';

const hasManifest = (installed: Installed): installed is Installed & { manifest: NonNullable<Installed['manifest']> } => !!installed.manifest;

export class ExtensionManager {
  readonly store = new ExtensionStore();
  private readonly crashes = new CrashGuard();
  private readonly developerTools = new DeveloperTools();
  private readonly policy = new Policy();
  private readonly services: RuntimeServices;
  private installed: Installed[] = [];
  private readonly instances = new Map<string, ExtensionInstance>();
  private readonly listeners = new Set<() => void>();
  private readonly pageListeners = new Set<(id: string) => void>();
  private luft = rememberedLuftVersion();
  private scannedUnreviewed = false;

  constructor(desktop: Desktop, desktopReady: Promise<void>) {
    this.services = {
      desktop,
      desktopReady,
      store: this.store,
      failed: (id, error) => this.failed(id, error),
      openSettings: id => openSettings(`extensions/${id}`),
      pageChanged: id => this.pageListeners.forEach(listener => listener(id)),
    };
    for (const id of this.crashes.culprits) this.keepOff(id, { kind: 'crash', detail: '' });
    this.store.watchValues(id => {
      this.instances.get(id)?.settingsChanged();
      this.changed();
    });
    this.store.watchStates(() => this.sync());
    this.store.watchShortcuts(() => this.changed());
    this.developerTools.watch(() => this.unreviewedInShell === this.scannedUnreviewed ? this.sync() : this.rescan());
    watchReserved(() => this.changed());
    this.policy.watch(() => {
      this.developerTools.refresh();
      this.sync();
    });
    whenStopped(id => {
      if (id && this.instances.has(id) && !this.store.disabled.has(id)) this.failed(id, new Error("it didn't return within 10 seconds"));
    });
    this.rescan();
    for (const id of this.crashes.turnedOffLately)
      if (this.store.problem(id)?.kind === 'crash') this.notice(id, 'crash');
    if (!this.luft) void askLuftVersion().then(version => {
      if (!version) return;
      this.luft = version;
      this.sync();
    });
  }

  fitsLuft({ manifest }: Installed): boolean {
    const minimum = manifest?.luft?.minimum;
    return !minimum || (!!this.luft && luftVersionAtLeast(this.luft, minimum));
  }

  private get unreviewedInShell(): boolean {
    return this.developerTools.known === true;
  }

  private runs(installed: Installed): boolean {
    if (!reviewed(installed.origin) && !this.policy.unreviewedExtensions) return false;
    if (unreviewed(installed.origin) && this.developerTools.known === null) return false;
    return this.fitsLuft(installed) && (installed.inShell || !unsupportedInSandbox(installed.manifest!));
  }

  get all(): readonly Installed[] {
    return this.installed;
  }

  instance(id: string): ExtensionInstance | null {
    return this.instances.get(id) ?? null;
  }

  watch(changed: () => void): () => void {
    this.listeners.add(changed);
    return () => this.listeners.delete(changed);
  }

  watchPages(changed: (id: string) => void): () => void {
    this.pageListeners.add(changed);
    return () => this.pageListeners.delete(changed);
  }

  private changed(): void {
    for (const listener of [...this.listeners]) listener();
  }

  rescan(): void {
    this.scannedUnreviewed = this.unreviewedInShell;
    this.installed = discover(this.scannedUnreviewed);
    for (const id of [...this.instances.keys()].filter(id => !this.installed.some(installed => installed.id === id))) this.drop(id);
    for (const installed of this.installed.filter(hasManifest)) {
      const instance = this.instances.get(installed.id);
      const { path, origin, inShell } = installed;
      if (instance?.installed.path === path && instance.installed.origin === origin && instance.installed.inShell === inShell && instance.manifest.version === installed.manifest.version) continue;
      this.replace(installed);
    }
    this.sync();
  }

  reload(id: string): void {
    const found = findOne(id, this.unreviewedInShell);
    const previous = this.instances.get(id);
    if (found?.manifest && previous && this.store.problem(id) && previous.manifest.version !== found.manifest.version) {
      this.store.setProblem(id, null);
      this.store.setDisabled(id, false);
    }
    this.installed = [...this.installed.filter(installed => installed.id !== id), ...found ? [found] : []].sort((a, b) => a.id.localeCompare(b.id));
    const current = this.installed.find(installed => installed.id === id);
    if (current && hasManifest(current)) this.replace(current);
    else this.drop(id);
    this.sync();
  }

  enable(id: string): void {
    this.store.setProblem(id, null);
    this.store.setDisabled(id, false);
  }

  disable(id: string): void {
    this.store.setDisabled(id, true);
    void this.undoElsewhere(id);
  }

  async remove(id: string): Promise<void> {
    const installed = this.installed.find(candidate => candidate.id === id);
    if (!installed) return;
    const undone = this.undoElsewhere(id);
    const instance = this.instances.get(id);
    this.store.setDisabled(id, true);
    await undone;
    this.drop(id);
    if (installed.origin === 'copy') await removeUnreviewed(id);
    else if (installed.systemOwned) await removeFromStoreFolder(id);
    else removeTree(installed.path);
    if (installed.origin === 'folder') await removeUnreviewed(id);
    instance?.stored.forget();
    this.erase(id);
    this.rescan();
  }

  private async undoElsewhere(id: string): Promise<void> {
    const installed = this.installed.find(candidate => candidate.id === id);
    if (!installed || !hasManifest(installed) || !this.runs(installed)) return;
    await (installed.inShell ? runTurnedOffHelper : runSandboxedTurnedOffHelper)(installed.path, installed.manifest);
  }

  private erase(id: string): void {
    if (kindOf(dataFolder(id)) === 'folder') removeTree(dataFolder(id));
    void forgetSecrets(id);
    this.store.forgetValues(id);
    this.store.forgetShortcuts(id);
    this.store.setProblem(id, null);
    this.store.setDisabled(id, false);
  }

  setSetting(id: string, key: string, value: SettingValue): void {
    this.installedInstance(id).values.set(key, value);
  }

  setShortcut(id: string, key: string, accelerators: string[] | null): void {
    if (!this.installedInstance(id).manifest.shortcuts?.some(shortcut => shortcut.key === key)) throw new Error(`${key} isn't a shortcut of ${id}`);
    this.store.setShortcut(id, key, accelerators);
  }

  private installedInstance(id: string): ExtensionInstance {
    const instance = this.instances.get(id);
    if (!instance) throw new Error(`${id} isn't installed`);
    return instance;
  }

  private replace(installed: Installed & { manifest: NonNullable<Installed['manifest']> }): void {
    this.drop(installed.id);
    this.instances.set(installed.id, new ExtensionInstance(installed, this.services));
  }

  private drop(id: string): void {
    this.instances.get(id)?.forget();
    this.instances.delete(id);
  }

  private sync(): void {
    const disabled = this.store.disabled;
    for (const instance of this.instances.values()) {
      const wanted = !disabled.has(instance.id) && this.runs(instance.installed);
      if (wanted && !instance.started) this.start(instance);
      else if (!wanted && instance.started) instance.stop();
    }
    this.crashes.running([...this.instances.values()].filter(instance => instance.started && instance.installed.inShell).map(instance => instance.id));
    this.changed();
  }

  private start(instance: ExtensionInstance): void {
    instance.start().then(() => this.changed(), error => {
      if (this.instances.get(instance.id) === instance) this.failed(instance.id, error);
    });
  }

  private failed(id: string, error: unknown): void {
    this.instances.get(id)?.stop();
    console.warn(`The extension ${id} failed and was turned off: ${error instanceof Error ? `${error.message}\n${error.stack}` : error}`);
    this.keepOff(id, { kind: 'error', detail: error instanceof Error ? error.message : String(error) });
    this.notice(id, 'error');
  }

  desktopCrashed(drawing: string[]): void {
    for (const id of this.crashes.desktopCrashed(drawing)) {
      this.instances.get(id)?.stop();
      this.keepOff(id, { kind: 'crash', detail: '' });
      this.notice(id, 'crash');
    }
  }

  private keepOff(id: string, problem: Problem): void {
    this.store.setProblem(id, problem);
    this.store.setDisabled(id, true);
  }

  private notice(id: string, kind: ProblemKind): void {
    noticeTurnedOff(this.instances.get(id)?.name ?? id, kind, () => this.services.openSettings(id));
  }
}
