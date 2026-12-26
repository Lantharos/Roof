import type { WidgetSize } from '@luft/extension-api';
import { builtIn } from '../state.ts';
import { board, followBoard, newWidget, placements, save, type Placement } from '../widgets/board.ts';
import { followNetwork, traffic, usage } from './meters.ts';
import { current } from '../services/weather.ts';
import { request } from '../../platform/native.ts';

const regular: WidgetSize[] = ['small', 'wide', 'large'];
const tall: WidgetSize[] = [...regular, 'tall'];
const sizes: Record<string, WidgetSize[]> = {
  clock: regular, analog: regular, world: tall, sun: regular, month: tall, agenda: tall, countdown: regular,
  weather: tall, moon: regular, photo: tall, stack: tall, batteries: tall, storage: [...regular, 'extra-wide'],
  network: regular, sticky: tall, quick: tall,
};

function content(kind: string, changed: () => void) {
  let data: unknown;
  let generation = 0;
  return {
    get: () => data,
    async read(size: WidgetSize, options?: Record<string, string>) {
      const id = ++generation;
      const result = kind === 'weather' || kind === 'sun' ? await current()
        : kind === 'network' ? await traffic()
        : kind === 'storage' ? await request('desktopSample', size === 'extra-wide' ? 'drives' : 'storage')
        : kind === 'photo' || kind === 'stack' ? await request('desktopPhotos', options?.source || '/usr/share/backgrounds/luft/Luft')
        : undefined;
      if (id !== generation || result === undefined || JSON.stringify(data) === JSON.stringify(result)) return;
      if (kind === 'storage' && result && size !== 'small') {
        if (!data) {
          data = result;
          changed();
        }
        const categories = await usage();
        if (id !== generation) return;
        const details = { ...result, categories };
        if (JSON.stringify(details) === JSON.stringify(data)) return;
        data = details;
      } else data = result;
      changed();
    },
  };
}

export function catalog() {
  const active = new Map<string, () => void>();
  const choices: { refresh(): void }[] = [];
  for (const [builtin, available] of Object.entries(sizes)) {
    let selected: Placement | undefined;
    const preview = content(builtin, () => choice.refresh());
    const choice = builtIn('catalog', () => {
      const screen = selected && board(selected.display);
      return {
        builtin, sizes: available,
        ...(selected && screen && {
          size: selected.size, box: screen.box(selected), fits: !!screen.free(selected), data: preview.get(),
        }),
      };
    }, (action, value) => {
      if (action === 'preview') {
        const choice = value as { display: string; size: WidgetSize } | null;
        selected = choice && available.includes(choice.size) ? newWidget(builtin, choice.size, choice.display) : undefined;
        if (selected) void preview.read(selected.size);
      } else if (action === 'place' && selected) {
        const free = board(selected.display)?.free(selected);
        if (free) save(free);
      }
    });
    choices.push(choice);
  }

  followBoard(() => {
    for (const choice of choices) choice.refresh();
    const keep = new Set<string>();
    for (const [builtin, available] of Object.entries(sizes)) {
      for (const item of placements(builtin)) {
        const { size, material, options } = item;
        const screen = board(item.display)!;
        const box = screen.box(item);
        const key = JSON.stringify([item.id, box, size, material, options]);
        keep.add(key);
        if (active.has(key)) continue;
        const data = content(builtin, () => widget.refresh());
        let watching = false;
        const widget = builtIn('widget', () => ({
          builtin, box, size, sizes: available, plain: material === 'plain', options, data: data.get(),
        }), (action, value) => {
          if (action === 'remove') save(item, true);
          if (action === 'material') save({ ...item, material: material === 'plain' ? 'glass' : 'plain' });
          if (action === 'options') save({ ...item, options: value as Record<string, string> });
          if (action === 'visible' && builtin === 'network' && !!value !== watching) followNetwork(watching = !!value);
          if (action === 'sample' || (action === 'visible' && value)) void data.read(size, options);
          if (action === 'pin') {
            const free = screen.free(newWidget('sticky', size, item.display));
            if (free) {
              save({ ...free, options: { text: String(value) } });
              save({ ...item, options: {} });
            }
          }
          if (action === 'move' || action === 'resize') {
            const { dx, dy } = value as { dx: number; dy: number };
            const next = action === 'move' ? screen.free(item, dx, dy)
              : available.includes(value as WidgetSize) && screen.free({ ...item, size: value as WidgetSize });
            if (next) save(next);
          }
        });
        active.set(key, () => {
          if (watching) followNetwork(false);
          widget.dispose();
        });
      }
    }
    for (const [key, remove] of active) if (!keep.has(key)) {
      remove();
      active.delete(key);
    }
  });
}
