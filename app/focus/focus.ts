import { holds, onCleanup, places, type AdlerNode, type Key, type PlacedView } from "@lantharos/adler";

export interface Stop {
  light(on: boolean): void;
  press?(): void;
  step?(direction: number): void;
  menu?(x: number, y: number): void;
  remove?(): void;
  type?(key: Key): boolean;
}

type Reveal = (top: number, bottom: number) => void;

const stops = new Map<number, Stop>();
const viewports = new Map<number, Reveal | null>();
let current: number | null = null;
let spot: PlacedView | null = null;
let column = 0;

export function addStop(node: AdlerNode, stop: Stop) {
  stops.set(node.id, stop);
  onCleanup(() => {
    stops.delete(node.id);
    if (current === node.id) current = null;
  });
}

export function addViewport(node: AdlerNode, reveal: Reveal | null) {
  viewports.set(node.id, reveal);
  onCleanup(() => viewports.delete(node.id));
}

function light(node: number | null) {
  if (current !== null) stops.get(current)?.light(false);
  current = node;
  if (node !== null) stops.get(node)?.light(true);
}

export function focusOn(node: AdlerNode) {
  light(node.id);
}

export function leaveFocus() {
  light(null);
  spot = null;
}

export const focusing = () => current !== null;

const middle = (view: PlacedView) => view.x + view.width / 2;
const bottom = (view: PlacedView) => view.y + view.height;
const away = (view: PlacedView, x: number) => Math.max(0, view.x - x, x - view.x - view.width);

function rowsOf(views: PlacedView[]): PlacedView[][] {
  const rows: PlacedView[][] = [];
  let end = -Infinity;
  for (const view of views.sort((first, second) => first.y - second.y)) {
    if (view.y + view.height / 2 < end) rows.at(-1)!.push(view);
    else {
      rows.push([view]);
      end = bottom(view);
    }
  }
  for (const row of rows) row.sort((first, second) => first.x - second.x);
  return rows;
}

function nearest(views: PlacedView[], to: PlacedView) {
  const distance = (view: PlacedView) => Math.hypot(middle(view) - middle(to), view.y - to.y);
  return views.reduce<PlacedView | undefined>((best, view) => (best && distance(best) <= distance(view) ? best : view), undefined);
}

function reachable(all: PlacedView[]) {
  const fixed = all.filter((view) => viewports.get(view.node) === null);
  return all.filter(
    (view) =>
      stops.has(view.node) &&
      fixed.every((port) => !holds({ id: port.node }, view.node) || (view.y >= port.y && bottom(view) <= bottom(port))),
  );
}

export function moveFocus(key: Key): boolean {
  const held = current === null ? undefined : stops.get(current);
  if (held?.type?.(key)) return true;
  if (key.ctrl || key.alt || key.logo) return false;
  if (["Return", "KP_Enter", "space"].includes(key.key)) {
    if (held?.press) {
      held.press();
      return true;
    }
    if (!held?.menu) return false;
  }

  const all = places();
  const rows = rowsOf(reachable(all));
  const order = rows.flat();
  const focused = order.find((view) => view.node === current);
  const from = focused ?? (spot && nearest(order, spot));
  const go = (view: PlacedView | undefined, keepColumn = false) => {
    if (!view) return true;
    light(view.node);
    spot = view;
    if (!keepColumn) column = middle(view);
    for (const port of all) {
      if (holds({ id: port.node }, view.node)) viewports.get(port.node)?.(view.y - port.y, bottom(view) - port.y);
    }
    return true;
  };

  if (["Menu", "Return", "KP_Enter", "space"].includes(key.key) || (key.shift && key.key === "F10")) {
    if (focused) held?.menu?.(focused.width / 2, focused.height / 2);
    return !!held?.menu;
  }
  if (key.key === "Delete") {
    if (!focused || !held?.remove) return false;
    const removable = order.filter((view) => view === focused || (stops.get(view.node)?.remove && stops.get(view.node)?.remove !== held.remove));
    const at = removable.indexOf(focused);
    held.remove();
    return go(removable[at + 1] ?? removable[at - 1]);
  }
  if (key.key === "Tab" || key.key === "ISO_Left_Tab") {
    const step = key.shift || key.key === "ISO_Left_Tab" ? -1 : 1;
    const at = from ? order.indexOf(from) : step > 0 ? -1 : 0;
    return go(order.at((at + step) % order.length));
  }
  if (key.key === "Left" || key.key === "Right") {
    const step = key.key === "Left" ? -1 : 1;
    if (!from) return go(order[0]);
    if (held?.step) held.step(step);
    else {
      const row = rows.find((candidate) => candidate.includes(from))!;
      go(row[row.indexOf(from) + step]);
    }
    return true;
  }
  if (key.key === "Up" || key.key === "Down") {
    if (!from) return go(key.key === "Up" ? order.at(-1) : order[0]);
    const row = rows[rows.findIndex((candidate) => candidate.includes(from)) + (key.key === "Up" ? -1 : 1)];
    return go(row?.reduce((best, view) => {
      const closer = away(view, column) - away(best, column);
      return closer < 0 || (closer === 0 && view.width < best.width) ? view : best;
    }), true);
  }
  return false;
}
