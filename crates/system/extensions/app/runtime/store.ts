import type { SettingValue } from '@luft/extension-api';

import { readKeys, watchDconf, writeKey } from '../platform/dconf.ts';

export type ProblemKind = 'error' | 'crash';

export interface Problem {
  kind: ProblemKind;
  detail: string;
}

const PREFIX = '/com/lantharos/kestrel/';
const DISABLED = `${PREFIX}disabled-extensions`;
const SETTINGS = `${PREFIX}extension-settings`;
const PROBLEMS = `${PREFIX}extension-problems`;
const SHORTCUTS = `${PREFIX}extension-shortcuts`;
const KEYS = [DISABLED, SETTINGS, PROBLEMS, SHORTCUTS];

type Values = Record<string, Record<string, SettingValue>>;
type ShortcutChoices = Record<string, Record<string, string[]>>;
type Problems = Record<string, [string, string]>;

type Keys = {
  [DISABLED]: string[];
  [SETTINGS]: Values;
  [PROBLEMS]: Problems;
  [SHORTCUTS]: ShortcutChoices;
};

const same = (one: unknown, other: unknown) => JSON.stringify(one) === JSON.stringify(other);

export class ExtensionStore {
  private state: Keys;
  private readonly saving = new Set<keyof Keys>();
  private readonly listeners = { values: new Set<(id: string) => void>(), states: new Set<() => void>(), shortcuts: new Set<() => void>() };

  constructor() {
    this.state = this.read();
    watchDconf(() => this.reread());
  }

  private read(): Keys {
    const read = readKeys<Keys>(KEYS);
    return { [DISABLED]: read[DISABLED] ?? [], [SETTINGS]: read[SETTINGS] ?? {}, [PROBLEMS]: read[PROBLEMS] ?? {}, [SHORTCUTS]: read[SHORTCUTS] ?? {} };
  }

  private reread(): void {
    const previous = this.state;
    const current = this.read();
    for (const key of this.saving) Object.assign(current, { [key]: previous[key] });
    this.state = current;
    this.announce(previous);
  }

  private announce(previous: Keys): void {
    const values = this.state[SETTINGS];
    for (const id of new Set([...Object.keys(previous[SETTINGS]), ...Object.keys(values)]))
      if (!same(previous[SETTINGS][id] ?? {}, values[id] ?? {})) this.listeners.values.forEach(listener => listener(id));
    if (!same(previous[DISABLED], this.state[DISABLED]) || !same(previous[PROBLEMS], this.state[PROBLEMS])) this.listeners.states.forEach(listener => listener());
    if (!same(previous[SHORTCUTS], this.state[SHORTCUTS])) this.listeners.shortcuts.forEach(listener => listener());
  }

  private write<Key extends keyof Keys>(key: Key, value: Keys[Key]): void {
    const previous = this.state;
    this.state = { ...this.state, [key]: value };
    if (!this.saving.has(key)) void this.save(key);
    this.announce(previous);
  }

  private async save(key: keyof Keys): Promise<void> {
    this.saving.add(key);
    let value;
    do {
      value = this.state[key];
      await writeKey(key, value).catch(error => console.warn(`${key} couldn't be saved: ${(error as Error).message}`));
    } while (value !== this.state[key]);
    this.saving.delete(key);
    this.reread();
  }

  watchValues(changed: (id: string) => void): () => void {
    this.listeners.values.add(changed);
    return () => this.listeners.values.delete(changed);
  }

  watchStates(changed: () => void): () => void {
    this.listeners.states.add(changed);
    return () => this.listeners.states.delete(changed);
  }

  watchShortcuts(changed: () => void): () => void {
    this.listeners.shortcuts.add(changed);
    return () => this.listeners.shortcuts.delete(changed);
  }

  get shortcutChoices(): ShortcutChoices {
    return { ...this.state[SHORTCUTS] };
  }

  setShortcut(id: string, key: string, accelerators: string[] | null): void {
    const choices = this.shortcutChoices;
    const own = { ...choices[id] };
    if (accelerators) own[key] = accelerators;
    else delete own[key];
    if (Object.keys(own).length) choices[id] = own;
    else delete choices[id];
    this.write(SHORTCUTS, choices);
  }

  forgetShortcuts(id: string): void {
    const choices = this.shortcutChoices;
    if (!(id in choices)) return;
    delete choices[id];
    this.write(SHORTCUTS, choices);
  }

  get disabled(): ReadonlySet<string> {
    return new Set(this.state[DISABLED]);
  }

  setDisabled(id: string, disabled: boolean): void {
    const ids = new Set(this.disabled);
    if (disabled === ids.has(id)) return;
    if (disabled) ids.add(id);
    else ids.delete(id);
    this.write(DISABLED, [...ids].sort());
  }

  value(id: string, key: string): SettingValue | undefined {
    return this.state[SETTINGS][id]?.[key];
  }

  setValue(id: string, key: string, value: SettingValue): void {
    this.setValues(id, { [key]: value });
  }

  setValues(id: string, values: Record<string, SettingValue>): void {
    const all = this.state[SETTINGS];
    this.write(SETTINGS, { ...all, [id]: { ...all[id], ...values } });
  }

  forgetValues(id: string): void {
    const { [id]: forgotten, ...rest } = this.state[SETTINGS];
    if (forgotten) this.write(SETTINGS, rest);
  }

  problem(id: string): Problem | null {
    const found = this.state[PROBLEMS][id];
    return found ? { kind: found[0] as ProblemKind, detail: found[1] } : null;
  }

  setProblem(id: string, problem: Problem | null): void {
    const problems = { ...this.state[PROBLEMS] };
    if (!problem && !(id in problems)) return;
    if (problem) problems[id] = [problem.kind, problem.detail];
    else delete problems[id];
    this.write(PROBLEMS, problems);
  }
}
