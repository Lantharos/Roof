import type { Widgets, WidgetSize } from '@luft/extension-api';

import type { ApiContext } from '../../api/v1/core/context.ts';
import { content, menuAction, menuEntries } from '../controls/controls.ts';
import { register, refresh } from '../state.ts';
import { board, followBoard, newWidget, placements, save, type Placement } from './board.ts';

export function widgets(context: ApiContext): Widgets {
  return { add(options) {
    const kind = context.manifest.id + '/' + options.key;
    const placed = new Map<string, () => void>();
    const visible = new Set<string>();
    const shown = context.scope.guard((value: boolean) => options.onShownChanged?.(value));
    function show(key: string, value: boolean) {
      const before = visible.size > 0;
      if (value) visible.add(key);
      else visible.delete(key);
      if (before !== (visible.size > 0)) shown(!before);
    }
    function preview(item: Placement) {
      const screen = board(item.display);
      const box = screen?.box(item);
      if (!screen || !box) return { fits: false };
      return { box, fits: !!screen.free(item), content: sample.render(options.content({ size: item.size, width: box.width, height: box.height })) };
    }
    let selected: Placement | undefined;
    const sample = content(context);
    const catalog = register(context, 'catalog', () => ({
      id: kind, name: options.name, sizes: options.sizes,
      ...(selected && preview(selected)),
    }), (action, value) => {
      if (action === 'preview') {
        const choice = value as { size: WidgetSize; display: string } | null;
        selected = choice && options.sizes.includes(choice.size) ? newWidget(kind, choice.size, choice.display) : undefined;
        show('preview', !!selected);
      } else if (action === 'place' && selected) {
        const free = board(selected.display)?.free(selected);
        if (free) save(free);
      }
    });

    function arrange() {
      const keep = new Set<string>();
      for (const item of placements(kind)) {
        const { display, size, material } = item;
        const screen = board(display);
        if (!screen || !options.sizes.includes(size)) continue;
        const box = screen.box(item);
        if (!box) continue;
        const key = JSON.stringify([item.id, size, box, material]);
        keep.add(key);
        if (placed.has(key)) continue;
        const tree = content(context);
        const handle = register(context, 'widget', () => ({
          name: options.name, box, size, sizes: options.sizes, plain: material === 'plain', menu: menuEntries(options.menu),
          content: visible.has(key) ? tree.render(options.content({ size, width: box.width, height: box.height })) : { type: 'spacer' },
        }), (action, value) => {
          if (action === 'visible') show(key, value === true);
          else if (action === 'remove') save(item, true);
          else if (action === 'material') save({ ...item, material: material === 'plain' ? 'glass' : 'plain' });
          else if (action === 'resize' && options.sizes.includes(value as WidgetSize)) {
            const next = screen.free({ ...item, size: value as WidgetSize });
            if (next) save(next);
          } else if (action === 'move') {
            const { dx, dy } = value as { dx: number; dy: number };
            const next = screen.free(item, dx, dy);
            if (next) save(next);
          } else if (action.startsWith('menu-')) menuAction(context, options.menu, action);
          else tree.act(action, value);
        });
        placed.set(key, handle.dispose);
      }
      for (const [key, remove] of placed) {
        if (keep.has(key)) continue;
        remove();
        placed.delete(key);
        show(key, false);
      }
      if (selected && !board(selected.display)) {
        selected = undefined;
        show('preview', false);
      }
      refresh(context);
    }
    const stop = followBoard(arrange);
    const handle = context.scope.disposable(() => {
      stop();
      catalog.dispose();
      for (const remove of placed.values()) remove();
      placed.clear();
      if (visible.size) shown(false);
    });
    return {
      ...handle,
      refresh() { if (visible.size) refresh(context); },
      update(changes) { options = { ...options, ...changes }; refresh(context); },
    };
  } };
}
