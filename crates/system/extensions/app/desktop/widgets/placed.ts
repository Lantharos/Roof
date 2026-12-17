import type { Widgets, WidgetSize } from '@luft/extension-api';

import type { ApiContext } from '../../api/v1/core/context.ts';
import { readKeys, watchDconf } from '../../platform/dconf.ts';
import { content } from '../controls.ts';
import { register, refresh, state, watch } from '../state.ts';
import { spacingFor, UNIT } from './spacing.ts';

const path = '/com/lantharos/kestrel/widgets/placed';
interface Placement { id: string; kind: string; size: WidgetSize; display: string; row: number; column: number }
const spans: Record<WidgetSize, [number, number]> = {
  small: [1, 1], wide: [2, 1], tall: [1, 2], large: [2, 2], 'extra-wide': [4, 1], 'extra-large': [4, 2],
};

function locate({ display, size, column, row }: Placement) {
  const screen = state().screens.find(s => s.name === display);
  if (!screen || !state().active) return;
  const { margin, gaps, columns, rows } = spacingFor(screen.width, screen.height);
  const [across, down] = spans[size];
  if (column < 0 || row < 0 || column + across > columns || row + down > rows) return;
  const width = Math.round(across * UNIT + (across - 1) * gaps.x);
  const height = Math.round(down * UNIT + (down - 1) * gaps.y);
  const left = Math.round(margin + column * (UNIT + gaps.x));
  const top = Math.round(margin + row * (UNIT + gaps.y));
  return { output: screen.id, width, height, left, top };
}

export function widgets(context: ApiContext): Widgets {
  return { add(options) {
    const kind = context.manifest.id + '/' + options.key;
    const placed = new Map<string, () => void>();
    let saved = '';
    let positions: Placement[] = [];
    function arrange() {
      const shown = placed.size > 0;
      const keep = new Set<string>();
      for (const position of positions) {
        const box = locate(position);
        if (!box) continue;
        const { size } = position;
        const key = JSON.stringify([position.id, size, box]);
        keep.add(key);
        if (placed.has(key)) continue;
        const tree = content(context);
        const handle = register(context, 'widget', () => ({
          name: options.name, box,
          content: tree.render(options.content({ size, width: box.width, height: box.height })),
        }), tree.act);
        placed.set(key, handle.dispose);
      }
      for (const [key, remove] of placed) {
        if (keep.has(key)) continue;
        remove();
        placed.delete(key);
      }
      if (shown !== (placed.size > 0)) options.onShownChanged?.(!shown);
    }
    function read() {
      const raw = readKeys<Record<string, string>>([path])[path] ?? '[]';
      if (raw === saved) return;
      saved = raw;
      positions = (JSON.parse(raw) as Placement[]).filter(p => p.kind === kind && options.sizes.includes(p.size));
      arrange();
    }
    const stop = watchDconf(read);
    const unwatch = watch(arrange);
    const handle = context.scope.disposable(() => {
      stop();
      unwatch();
      for (const remove of placed.values()) remove();
      placed.clear();
    });
    read();
    return { ...handle, refresh, update(changes) { options = { ...options, ...changes }; refresh(); } };
  } };
}
