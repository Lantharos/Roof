import type { WidgetSize } from '@luft/extension-api';
import { readKeys, watchDconf, writeKey } from '../../platform/dconf.ts';
import { state, watch } from '../state.ts';
import { spacingFor, UNIT } from './spacing.ts';

const path = '/com/lantharos/kestrel/widgets/placed';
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
    const unwatch = watch(update);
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

export function rememberWidgets() {
  const before = positions;
  return () => commit(before);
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
  private readonly grid;
  constructor(private readonly screen: Screen) {
    this.grid = spacingFor(screen.work.width, screen.work.height);
  }

  box({ size, column, row }: Placement) {
    const { margin, gaps, columns, rows } = this.grid;
    const [across, down] = spans[size];
    if (column < 0 || row < 0 || column + across > columns || row + down > rows) return;
    const width = Math.round(across * UNIT + (across - 1) * gaps.x);
    const height = Math.round(down * UNIT + (down - 1) * gaps.y);
    const left = Math.round(this.screen.work.x + margin + column * (UNIT + gaps.x));
    const top = Math.round(this.screen.work.y + margin + row * (UNIT + gaps.y));
    return { output: this.screen.id, width, height, left, top };
  }

  free(item: Placement, dx = 0, dy = 0) {
    const { columns, rows, gaps } = this.grid;
    const [width, height] = spans[item.size];
    const x = item.column + dx / (UNIT + gaps.x);
    const y = item.row + dy / (UNIT + gaps.y);
    const occupied = arranged.filter(other => other.display === item.display && other.id !== item.id);
    let closest: Placement | undefined;
    let distance = Infinity;
    for (let row = 0; row + height <= rows; row++) {
      for (let column = 0; column + width <= columns; column++) {
        const score = (x - column) ** 2 + (y - row) ** 2;
        if (score >= distance || occupied.some(other => {
          const [w, h] = spans[other.size];
          return column < other.column + w && column + width > other.column && row < other.row + h && row + height > other.row;
        })) continue;
        distance = score;
        closest = { ...item, column, row };
      }
    }
    return closest;
  }
}
