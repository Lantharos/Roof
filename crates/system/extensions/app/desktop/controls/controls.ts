import type { ActionItem, Popups, QuickSettings, Taskbar, View, Shortcuts } from '@luft/extension-api';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { confinedPath, reachableFolders } from '../../api/v1/core/confined.ts';
import { chosenShortcuts } from '../../runtime/shortcuts.ts';
import { resolveIcon as icon } from './icon.ts';
import { label } from './accelerators.ts';
import { placePopup, type Placement } from './popup-position.ts';
import { register, refresh, state, watch, playerArtwork } from '../state.ts';

export function quickSettings(context: ApiContext): QuickSettings {
  return { addToggle(options) {
    const { setting } = options;
    const checked = () => setting ? context.values.get(setting) === true : !!options.checked;
    const unwatch = context.values.watch(() => refresh(context));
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
    return { ...handle, update(changes) { options = { ...options, ...changes }; refresh(context); } };
  } };
}

export function content(context: ApiContext) {
  const handlers = new Map<string, (value: unknown) => void>();
  function encode(node: View, key: string): object {
    const data: Record<string, unknown> = { ...node };
    if (node.type === 'column' || node.type === 'row') data.children = node.children.map((child, i) => encode(child, key + '.' + i));
    if (typeof data.icon === 'string') data.icon = icon(context, data.icon);
    if (node.type === 'image') {
      const artwork = context.manifest.permissions?.includes('media') && playerArtwork(node.path);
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

const anchors = new WeakMap<object, { id: string; shown(): boolean }>();

export function menuEntries(menu: ActionItem[] = []) {
  return menu.map((entry, index) => {
    if (entry === 'separator') return { separator: true };
    const action = 'menu-' + index;
    return entry === 'settings' ? { settings: true, action } : { label: entry.label, checked: entry.checked, action };
  });
}

export function menuAction(context: ApiContext, menu: ActionItem[] | undefined, action: string) {
  const entry = menu?.[Number(action.slice(5))];
  if (entry === 'settings') context.openSettings();
  else if (typeof entry === 'object') entry.onActivate();
}

export function taskbar(context: ApiContext): Taskbar {
  return {
    addElement(options) {
      const id = context.manifest.id + '/' + options.key;
      const tree = content(context);
      const shown = () => options.shown !== false;
      let inside = false;
      let expanded = false;
      function expand() {
        const next = inside && !!options.expanded && shown();
        if (expanded === next) return;
        expanded = next;
        options.onExpandedChanged?.(expanded);
      }
      const handle = register(context, 'element', () => {
        const view = expanded ? options.expanded! : options.content;
        const layout = state().barElements[id] ?? state().element;
        return {
          id, shown: shown(), label: options.label, expandable: !!options.expanded,
          menu: menuEntries(options.menu), drops: !!options.onDrop,
          content: tree.render(view(layout)),
        };
      }, (action, value) => {
        if (action === 'hover') {
          inside = value === true;
          expand();
        } else if (action === 'click') options.onClick?.();
        else if (action === 'drop') options.onDrop?.(value as string[]);
        else if (action.startsWith('menu-')) menuAction(context, options.menu, action);
        else tree.act(action, value);
      });
      const element = {
        dispose: handle.dispose, refresh: () => refresh(context),
        update(changes: Partial<typeof options>) {
          options = { ...options, ...changes };
          expand();
          refresh(context);
        },
      };
      anchors.set(element, { id, shown });
      return element;
    },
    addItem(options) {
      const handle = register(context, 'item', () => ({
        label: options.label, icon: icon(context, options.icon), menu: menuEntries(options.menu), clickable: !!options.onClick,
      }), action => action === 'click' ? options.onClick?.() : menuAction(context, options.menu, action));
      const item = { dispose: handle.dispose, update(changes: Partial<typeof options>) { options = { ...options, ...changes }; refresh(context); } };
      anchors.set(item, { id: 'tray', shown: () => true });
      return item;
    },
  };
}

let closePopup: (() => void) | undefined;
export function closePanels() { closePopup?.(); }

export function popups(context: ApiContext): Popups {
  const close = new Set<() => void>();
  let panels = state().panels;
  context.scope.disposable(watch(['active', 'panels'], () => {
    const next = state();
    if (!next.active) for (const dispose of close) dispose();
    else if (closePopup && close.has(closePopup) && next.panels.some(panel => !panels.some(old => old.kind === panel.kind))) closePanels();
    panels = next.panels;
  }));
  return { open(options) {
    const closed = options.onClosed && context.scope.guard(options.onClosed);
    if (!state().active) {
      closed?.();
      return { open: false, update() {}, dispose() {} };
    }
    const window = options.kind === 'window';
    if (!window) closePanels();
    const { anchor, title } = options;
    const element = typeof anchor === 'object' && anchors.get(anchor);
    const point = typeof anchor === 'object' && 'x' in anchor ? anchor : null;
    const position = typeof anchor === 'string' ? anchor : 'pointer';
    const width = Math.max(200, Math.min(560, Math.round(options.width ?? 340)));
    const tree = content(context);
    let view = options.content;
    let placement: Placement | undefined;
    let open = true;
    const anchored = element && element.shown() && state().barElements[element.id] ? element.id : undefined;
    const cancel = anchored && !window ? null : placePopup(point, at => { placement = at; refresh(context); });
    const handle = register(context, 'popup', () => ({
      title, width, window, anchor: anchored, position, placement,
      chime: options.chime, content: tree.render(view),
    }), (action, value) => action === 'close' ? popup.dispose() : tree.act(action, value));
    const popup = context.scope.disposable(() => {
      open = false;
      close.delete(popup.dispose);
      if (closePopup === popup.dispose) closePopup = undefined;
      cancel?.();
      handle.dispose();
      closed?.();
    });
    close.add(popup.dispose);
    if (!window) closePopup = popup.dispose;
    return { ...popup, get open() { return open; }, update(value) { if (open) { view = value; refresh(context); } } };
  } };
}

export function shortcuts(context: ApiContext): Shortcuts {
  const keys = (key: string) => chosenShortcuts(context.manifest.id, context.manifest, context.store)[key] ?? [];
  context.scope.disposable(context.store.watchShortcuts(() => refresh(context)));
  return {
    label(key) { const accelerator = keys(key)[0]; return accelerator ? label(accelerator) : null; },
    onActivated: (key, activated) => register(context, 'shortcut', () => ({ keys: keys(key) }), activated),
  };
}
