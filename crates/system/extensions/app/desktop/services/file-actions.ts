import type { FileActionItem, FileActions } from '@luft/extension-api';

import type { ApiContext } from '../../api/v1/core/context.ts';
import { resolveIcon } from '../controls/icon.ts';
import { typed, type Typed } from '../../platform/dbus.ts';
import { after, command, sync } from '../../platform/native.ts';

type Fields = Record<string, Typed>;
interface Action {
  describe(): Fields | null;
  opened(): void;
  activate(paths: string[], key: string): void;
}

const actions = new Map<string, Action>();
const text = (value: string) => typed('s', value);
const flag = (value: boolean) => typed('b', value);
let queued = 0;
function changed() {
  queued ||= after(50, () => {
    queued = 0;
    command('emit', 0, { signal: 'FileActionsChanged' });
  });
}

function entry(id: string) {
  const action = actions.get(id);
  if (!action) throw new Error(`There's no file action ${id}`);
  return action;
}

export const fileMethods = {
  listFiles: () => [...actions.values()].map(action => action.describe()).filter(item => item !== null),
  openedFile: (id: string) => entry(id).opened(),
  activateFile: (id: string, key: string, paths: string[]) => entry(id).activate(paths, key),
};

export function fileActions(context: ApiContext): FileActions {
  const { scope, manifest } = context;
  const icon = (name?: string) => {
    if (!name) return '';
    const value = resolveIcon(context, name);
    return value.startsWith('/') ? value : sync<string>('symbol', value);
  };
  function choice(item: FileActionItem): Fields {
    const value = item === 'separator' ? null : item;
    return {
      key: text(value?.key ?? ''), label: text(value?.label ?? ''), icon: text(icon(value?.icon)),
      disabled: flag(!value || !!value.disabled), stays: flag(!!value?.keepsMenuOpen), separator: flag(!value),
    };
  }
  return {
    add(options) {
      if (!/^[a-z][a-z0-9-]*$/.test(options.key)) throw new Error('Expected a lowercase file action key with dashes');
      const id = manifest.id + '/' + options.key;
      if (actions.has(id)) throw new Error(`Duplicate file action ${id}`);
      let shownIcon = icon(options.icon);
      actions.set(id, {
        describe() {
          if (options.shown === false) return null;
          const fields: Fields = {
            id: text(id), label: text(options.label), icon: text(shownIcon), kind: text(options.on?.kind ?? 'any'),
            types: typed('as', options.on?.types ?? []), extensions: typed('as', options.on?.extensions ?? []),
            multiple: flag(options.on?.multiple !== false),
          };
          if (options.items) fields.items = typed('aa{sv}', scope.run(() => options.items!().map(choice)) ?? []);
          return fields;
        },
        opened() { if (options.onOpened) scope.run(options.onOpened); },
        activate: context.fromPerson((paths, key) => options.onActivate(paths, key || undefined)),
      });
      changed();
      return {
        ...scope.disposable(() => { actions.delete(id); changed(); }),
        update(changes) {
          options = { ...options, ...changes };
          shownIcon = icon(options.icon);
          changed();
        },
        refresh: changed,
      };
    },
  };
}
