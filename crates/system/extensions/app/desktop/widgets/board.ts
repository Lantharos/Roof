import type { WidgetSize } from '@luft/extension-api';
import { readKeys, watchDconf, writeKey } from '../../platform/dconf.ts';
import { state, watch } from '../state.ts';
import { Lane, spanned } from './spacing.ts';

const path = '/com/lantharos/luft/widgets/placed';
const spans: Record<WidgetSize, [number, number]> = {
  small: [1, 1], wide: [2, 1], tall: [1, 2], large: [2, 2], 'extra-wide': [4, 1], 'extra-large': [4, 2],
};
type Screen = ReturnType<typeof state>['screens'][number];
export interface Placement {
  id: string;
  kind: string;
  size: WidgetSize;
  display: string;
  column: number;
  row: number;
  options?: Record<string, string>;
  material: 'plain' | 'glass';
}

let positions: Placement[] = [];
let arranged: Placement[] = [];
let saved = '';
let pending = Promise.resolve();
let next = 0;
let stop: () => void;
const listeners = new Set<() => void>();
function announce() {
  arranged = [];
  const primary = state().screens.find(screen => screen.main) ?? state().screens[0];
  if (primary) for (const item of positions) {
    const display = screens.has(item.display) ? item.display : primary.name;
    const spot = screens.get(display)?.free({ ...item, display });
    if (spot) arranged.push(spot);
  }
  listeners.forEach(listener => listener());
}
const screens = new Map<string, Board>();

function read() {
  const raw = readKeys<Record<string, string>>([path])[path] ?? '[]';
  if (raw === saved) return;
  saved = raw;
  positions = JSON.parse(raw);
  announce();
}

export function followBoard(listener: () => void) {
  if (!listeners.size) {
    let previous = '';
    function update() {
      const key = JSON.stringify([state().active, state().screens]);
      if (key === previous) return;
      previous = key;
      screens.clear();
      if (state().active) for (const screen of state().screens) screens.set(screen.name, new Board(screen));
      announce();
    }
    update();
    read();
    const changed = watchDconf(read);
    const unwatch = watch(['active', 'screens'], update);
    stop = () => { changed(); unwatch(); };
  }
  listeners.add(listener);
  listener();
  return () => {
    listeners.delete(listener);
    if (!listeners.size) stop();
  };
}

export const board = (display: string) => screens.get(display);
export const placements = (kind: string) => arranged.filter(item => item.kind === kind);
export const newWidget = (kind: string, size: WidgetSize, display: string) => ({
  id: Date.now().toString(36) + '-' + ++next, kind, size, display, column: 0, row: 0, material: 'glass' as const, options: {},
});

export function save(item: Placement, remove = false) {
  const others = positions.filter(p => p.id !== item.id);
  commit(remove ? others : [...others, item]);
}

function commit(next: Placement[]) {
  positions = next;
  const data = JSON.stringify(positions);
  saved = data;
  announce();
  pending = pending.then(() => writeKey(path, data)).then(() => {}, error => {
    console.warn('Could not save desktop widgets: ' + error);
    read();
  });
}

class Board {
  private readonly across;
  private readonly down;
  constructor(private readonly screen: Screen) {
    const { x, y, width, height } = screen.work;
    this.across = new Lane(x, width);
    this.down = new Lane(y, height);
  }

  private place({ size, column, row }: Placement) {
    const [width, height] = spans[size];
    return { left: Math.round(this.across.at(column, width)), top: Math.round(this.down.at(row, height)) };
  }

  box(item: Placement) {
    const [width, height] = spans[item.size];
    const { column, row } = item;
    if (column < 0 || row < 0 || column + width > this.across.cells || row + height > this.down.cells) return;
    return { output: this.screen.id, width: spanned(width), height: spanned(height), ...this.place(item) };
  }

  free(item: Placement, dx = 0, dy = 0) {
    const [width, height] = spans[item.size];
    const from = this.place(item);
    const [x, y] = [from.left + dx, from.top + dy];
    const occupied = arranged.filter(other => other.display === item.display && other.id !== item.id);
    let closest: Placement | undefined;
    let distance = Infinity;
    for (let row = 0; row + height <= this.down.cells; row++) {
      for (let column = 0; column + width <= this.across.cells; column++) {
        const spot = { ...item, column, row };
        const { left, top } = this.place(spot);
        const score = (x - left) ** 2 + (y - top) ** 2;
        if (score >= distance || occupied.some(other => {
          const [w, h] = spans[other.size];
          return column < other.column + w && column + width > other.column && row < other.row + h && row + height > other.row;
        })) continue;
        distance = score;
        closest = spot;
      }
    }
    return closest;
  }
}
