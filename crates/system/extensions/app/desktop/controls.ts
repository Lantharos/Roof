import type { Popups, QuickSettings, Taskbar, View, Shortcuts } from '@luft/extension-api';
import type { ApiContext } from '../api/v1/core/context.ts';
import { confinedPath, reachableFolders } from '../api/v1/core/confined.ts';
import { chosenShortcuts } from '../runtime/shortcuts.ts';
import { label } from './accelerators.ts';
import { register, refresh, state } from './state.ts';

const icon = (context: ApiContext, value: string) => value.includes('/') ? confinedPath(reachableFolders(context), value) : value.replace(/-symbolic$/, '');

export function quickSettings(context: ApiContext): QuickSettings {
  return { addToggle(options) {
    const { setting } = options;
    const checked = () => setting ? context.values.get(setting) === true : !!options.checked;
    const unwatch = context.values.watch(refresh);
    const actions = new Map<string, (value: number) => void>();
    function menu() {
      actions.clear();
      const items: object[] = [];
      function add(fields: object, run: (value: number) => void) {
        const action = 'menu-' + items.length;
        actions.set(action, run);
        items.push({ ...fields, action });
      }
      for (const entry of options.menu ?? []) {
        if (entry === 'separator') items.push({ separator: true });
        else if (entry === 'settings') add({ settings: true }, context.openSettings);
        else if ('onActivate' in entry) add({ label: entry.label, checked: entry.checked }, entry.onActivate);
        else {
          const key = entry.setting;
          const field = context.values.describe(key);
          const value = context.values.get(key);
          const label = context.translations.t(field.label);
          if (field.type === 'switch') add({ label, checked: value }, () => context.values.set(key, !value));
          if (field.type === 'choice') for (const option of field.options) {
            add({ label: context.translations.t(option.label), checked: value === option.value }, () => context.values.set(key, option.value));
          }
          if (field.type === 'slider') {
            const { min, max, step } = field;
            add({ label, fraction: (Number(value) - min) / (max - min) }, fraction => {
              const amount = fraction * (max - min);
              const rounded = step ? Math.round(amount / step) * step : amount;
              context.values.set(key, Math.min(max, min + rounded));
            });
          }
        }
      }
      return items;
    }
    const control = register(context, 'toggle', () => ({
      title: options.title, subtitle: options.subtitle, icon: icon(context, options.icon), checked: checked(), menu: menu(),
    }), (action, value) => {
      if (action !== 'click') return actions.get(action)?.(Number(value));
      const next = !checked();
      if (setting) context.values.set(setting, next);
      options.onToggled?.(next);
    });
    const handle = context.scope.disposable(() => { unwatch(); control.dispose(); });
    return { ...handle, update(changes) { options = { ...options, ...changes }; refresh(); } };
  } };
}

export function content(context: ApiContext) {
  const handlers = new Map<string, (value: unknown) => void>();
  function encode(node: View, key: string): object {
    const data: Record<string, unknown> = { ...node };
    if (node.type === 'column' || node.type === 'row') data.children = node.children.map((child, i) => encode(child, key + '.' + i));
    if (typeof data.icon === 'string') data.icon = icon(context, data.icon);
    if (node.type === 'image') {
      const artwork = context.manifest.permissions?.includes('media') && state().players.some(player => player.cover === node.path);
      data.path = artwork ? node.path : confinedPath(reachableFolders(context), node.path);
    }
    for (const [name, value] of Object.entries(data)) {
      if (typeof value !== 'function') continue;
      const id = key + '.' + name;
      handlers.set(id, arg => value(arg));
      data[name] = id;
    }
    return data;
  }
  return {
    render(view: View) { handlers.clear(); return encode(view, 'root'); },
    act(action: string, value: unknown) { handlers.get(action)?.(value); },
  };
}

export function taskbar(context: ApiContext): Taskbar {
  return {
    addElement(options) {
      const tree = content(context);
      let expanded = false;
      function expand(inside: boolean) {
        const next = inside && !!options.expanded && options.shown !== false;
        if (expanded === next) return;
        expanded = next;
        options.onExpandedChanged?.(expanded);
      }
      const handle = register(context, 'element', () => {
        const view = expanded ? options.expanded! : options.content;
        return {
          shown: options.shown !== false, label: options.label, expandable: !!options.expanded,
          content: tree.render(view(state().element)),
        };
      }, (action, value) => {
        if (action === 'hover') expand(value === true);
        else if (action === 'click') options.onClick?.();
        else tree.act(action, value);
      });
      return {
        ...handle, refresh,
        update(changes) {
          options = { ...options, ...changes };
          expand(expanded);
          refresh();
        },
      };
    },
    addItem(options) {
      const handle = register(context, 'item', () => ({ label: options.label, icon: icon(context, options.icon) }), () => options.onClick?.());
      return { ...handle, update(changes) { options = { ...options, ...changes }; refresh(); } };
    },
  };
}


let closePopup: (() => void) | undefined;
export function popups(context: ApiContext): Popups {
  return { open(options) {
    closePopup?.();
    let open = true;
    const tree = content(context);
    let view = options.content;
    const handle = register(context, 'popup', () => ({
      title: options.title, width: options.width, content: tree.render(view),
    }), (action, value) => action === 'close' ? popup.dispose() : tree.act(action, value));
    const popup = context.scope.disposable(() => {
      open = false;
      closePopup = undefined;
      handle.dispose();
      options.onClosed?.();
    });
    closePopup = popup.dispose;
    return { ...popup, get open() { return open; }, update(value) { view = value; refresh(); } };
  } };
}

export function shortcuts(context: ApiContext): Shortcuts {
  const keys = (key: string) => chosenShortcuts(context.manifest.id, context.manifest, context.store)[key] ?? [];
  context.scope.disposable(context.store.watchShortcuts(refresh));
  return {
    label(key) { const accelerator = keys(key)[0]; return accelerator ? label(accelerator) : null; },
    onActivated: (key, activated) => register(context, 'shortcut', () => ({ keys: keys(key) }), activated),
  };
}
