import type { SettingDescription, SettingValue, SliderRange } from '@luft/extension-api';

import { typed, type Typed } from '../platform/dbus.ts';
import { join } from '../platform/files.ts';
import type { Installed } from '../runtime/installed/folders.ts';
import type { ExtensionInstance } from '../runtime/instance.ts';
import type { ExtensionManager } from '../runtime/manager.ts';
import { chosenShortcuts } from '../runtime/shortcuts.ts';
import { unsupportedInSandbox } from '../runtime/sandbox.ts';

type Fields = Record<string, Typed>;

const text = (value: string) => typed('s', value);
const strings = (value: readonly string[]) => typed('as', value);
const flag = (value: boolean) => typed('b', value);
const double = (value: number) => typed('d', value);

export function settingVariant(value: SettingValue): Typed {
  if (typeof value === 'boolean') return flag(value);
  if (typeof value === 'number') return double(value);
  if (typeof value === 'string') return text(value);
  return strings(value);
}

const choices = (options: { value: string; label: string }[], instance: ExtensionInstance) =>
  typed('a(ss)', options.map(option => [option.value, instance.translations.t(option.label)]));

function range({ min, max }: SliderRange = {}): Fields {
  return {
    ...min === undefined ? {} : { 'when-min': double(min) },
    ...max === undefined ? {} : { 'when-max': double(max) },
  };
}

function described(setting: SettingDescription, instance: ExtensionInstance): Fields {
  const { translations, values } = instance;
  const fields: Fields = {
    key: text(setting.key),
    type: text(setting.type),
    label: text(translations.t(setting.label)),
    description: text(translations.has(`${setting.label}.description`) ? translations.t(`${setting.label}.description`) : ''),
    value: typed('v', settingVariant(values.get(setting.key))),
    default: typed('v', settingVariant(setting.default)),
  };
  if (setting.depends) fields.depends = text(setting.depends);
  if (Array.isArray(setting.when)) fields.when = typed('av', setting.when.map(settingVariant));
  else Object.assign(fields, range(setting.when as SliderRange | undefined));
  if (setting.page) fields.page = text(setting.page);
  if (setting.hidden) fields.hidden = flag(true);
  if (setting.type === 'choice' || setting.type === 'choices') fields.options = choices(setting.options, instance);
  if (setting.type === 'choices' && setting.min) fields.min = double(setting.min);
  if (setting.type === 'choice' && setting.options.every(option => option.image))
    fields.images = strings(setting.options.map(option => join(instance.installed.path, option.image!)));
  if (setting.type === 'color') fields.swatches = choices(setting.swatches ?? [], instance);
  if (setting.type === 'slider') {
    Object.assign(fields, { min: double(setting.min), max: double(setting.max) });
    if (setting.step) fields.step = double(setting.step);
    if (setting.unit) fields.unit = text(setting.unit);
  }
  return fields;
}

function shortcuts(instance: ExtensionInstance, manager: ExtensionManager): Typed {
  const { manifest, translations } = instance;
  const bound = instance.shortcuts.current?.accelerators ?? chosenShortcuts(manifest.id, manifest, manager.store);
  const chosen = manager.store.shortcutChoices[manifest.id] ?? {};
  return typed('aa{sv}', (manifest.shortcuts ?? []).map(shortcut => ({
    key: text(shortcut.key),
    label: text(translations.t(shortcut.label)),
    accelerators: strings(bound[shortcut.key] ?? []),
    default: text(shortcut.default ?? ''),
    changed: flag(shortcut.key in chosen),
  })));
}

function state(installed: Installed, manager: ExtensionManager): string {
  const instance = manager.instance(installed.id);
  if (!instance) return 'invalid';
  if (instance.running) return 'running';
  if (instance.started) return 'starting';
  if (!manager.fitsLuft(installed)) return 'needs-newer-luft';
  if (!installed.inShell && unsupportedInSandbox(instance.manifest)) return 'store-only';
  const problem = manager.store.problem(installed.id);
  if (problem) return problem.kind === 'crash' ? 'crashed' : 'failed';
  return 'off';
}

const sandboxProblem = ({ inShell, manifest }: Installed) => !inShell && manifest ? unsupportedInSandbox(manifest) : null;

export function listed(installed: Installed, manager: ExtensionManager): Fields {
  const instance = manager.instance(installed.id);
  const fields: Fields = {
    id: text(installed.id),
    path: text(installed.path),
    origin: text(installed.origin),
    ignored: strings(installed.ignored),
    enabled: flag(!manager.store.disabled.has(installed.id)),
    state: text(state(installed, manager)),
    problem: text(installed.problem ?? sandboxProblem(installed) ?? manager.store.problem(installed.id)?.detail ?? ''),
  };
  if (!instance) return { ...fields, name: text(installed.id) };
  const { manifest } = instance;
  return {
    ...fields,
    name: text(instance.name),
    description: text(instance.description),
    version: text(manifest.version),
    luft: text(manifest.luft?.minimum ?? ''),
    api: typed('u', manifest.api),
    permissions: strings(manifest.permissions ?? []),
    helper: flag(!!manifest.helper),
    network: strings(manifest.network?.hosts ?? []),
    listen: typed('a(qs)', (manifest.network?.listen ?? []).map(({ port, protocol }) => [port, protocol])),
    settings: typed('aa{sv}', instance.values.descriptions.map(setting => described(setting, instance))),
    shortcuts: shortcuts(instance, manager),
    page: flag(instance.page.described),
  };
}
