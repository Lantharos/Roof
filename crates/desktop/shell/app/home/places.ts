import { controls } from "../extensions/state.ts";
import { apply, pref, screens, type File, type Screen } from "./state.ts";

export type Spot = { output: number; x: number; y: number };
export type Item = Spot & File & { width: number; height: number; size: number };
type Positions = Record<string, [number, number]>;
const stored = () => JSON.parse(String(pref("desktop/places", "{}"))) as Record<string, Positions>;
const key = (screen: Screen) => screen.name + "@" + screen.width + "x" + screen.height;
export const free = () => pref("desktop/arrangement") === "free";

function saved(displays: Screen[]) {
  const all = stored();
  const saved = new Map<string, Spot>();
  for (const screen of displays) {
    const id = all[key(screen)] ? key(screen) : Object.keys(all).find(id => id.startsWith(screen.name + "@"));
    if (!id) continue;
    const [width, height] = id.slice(id.lastIndexOf("@") + 1).split("x").map(Number);
    for (const [uri, [x, y]] of Object.entries(all[id]!)) {
      if (!saved.has(uri)) saved.set(uri, { output: screen.id, x: Math.round(x * screen.width / width!), y: Math.round(y * screen.height / height!) });
    }
  }
  return saved;
}

export function remember(uris: string[], point: Spot) {
  const screen = screens().find(screen => screen.id === point.output);
  if (!screen || !uris.length) return;
  const all = stored();
  for (const positions of Object.values(all)) for (const uri of uris) delete positions[uri];
  const positions = all[key(screen)] ??= {};
  for (const uri of uris) positions[uri] = [Math.round(point.x), Math.round(point.y)];
  apply({ "desktop/places": JSON.stringify(all) });
}

export function renamed(from: string, to: string) {
  const all = stored();
  let changed = false;
  for (const positions of Object.values(all)) {
    if (!positions[from]) continue;
    positions[to] = positions[from];
    delete positions[from];
    changed = true;
  }
  if (changed) apply({ "desktop/places": JSON.stringify(all) });
}

function fit(screen: Screen, width: number, height: number, x: number, y: number) {
  const area = screen.work;
  return {
    output: screen.id,
    x: Math.max(area.x + 10, Math.min(area.x + area.width - width - 10, x)),
    y: Math.max(area.y + 10, Math.min(area.y + area.height - height - 10, y)),
  };
}

export function dragged(item: Item, dx: number, dy: number) {
  const origin = screens().find(screen => screen.id === item.output)!;
  const x = origin.x + item.x + dx;
  const y = origin.y + item.y + dy;
  const cx = x + item.width / 2;
  const cy = y + item.height / 2;
  const target = screens().find(s => cx >= s.x && cy >= s.y && cx < s.x + s.width && cy < s.y + s.height) ?? origin;
  return fit(target, item.width, item.height, x - target.x, y - target.y);
}

function area(screen: Screen, width: number, height: number) {
  const { work, id: output } = screen;
  const widgets = (controls() ?? []).flatMap(item => item.kind === "widget" && item.box?.output === output ? [item.box] : []);
  const taken: Spot[] = [];
  const fits = ({ x, y }: Spot) => !widgets.some(box =>
    x + width > box.left && x < box.left + box.width && y + height > box.top && y < box.top + box.height)
    && !taken.some(item => Math.abs(item.x - x) < width && Math.abs(item.y - y) < height);

  const columns = Math.floor((work.width - 20) / width);
  const rows = Math.floor((work.height - 20) / height);
  const at = (i: number) => ({ output, x: work.x + 10 + Math.floor(i / rows) * width, y: work.y + 10 + (i % rows) * height });
  let first = 0;
  function nearest(wanted: Spot) {
    const point = fit(screen, width, height, wanted.x, wanted.y);
    if (free() && fits(point)) return point;
    if (!rows || !columns) return;
    const column = Math.min(columns - 1, Math.round((point.x - work.x - 10) / width));
    const row = Math.min(rows - 1, Math.round((point.y - work.y - 10) / height));
    const snapped = at(column * rows + row);
    if (fits(snapped)) return snapped;
    let closest: Spot | undefined;
    let distance = Infinity;
    for (let i = first; i < rows * columns; i++) {
      const next = at(i);
      const score = (next.x - point.x) ** 2 + (next.y - point.y) ** 2;
      if (score < distance && fits(next)) {
        distance = score;
        closest = next;
      }
    }
    return closest;
  }
  return (wanted?: Spot) => {
    let spot = wanted && nearest(wanted);
    while (!spot && first < rows * columns) {
      const next = at(first++);
      if (fits(next)) spot = next;
    }
    if (spot) taken.push(spot);
    return spot;
  };
}

export function arrange(files: File[]): Item[] {
  const displays = [...screens()].sort((a, b) => Number(b.main) - Number(a.main));
  if (!displays.length || !files.length) return [];
  const wanted = saved(displays);
  const size = pref("desktop/size");
  const grid = size === "small" ? 32 : size === "large" ? 60 : 44;
  const width = grid + 54;
  const height = grid + 48;
  const areas = new Map(displays.map(screen => [screen.id, area(screen, width, height)]));
  const items: Item[] = [];
  const unplaced: File[] = [];
  for (const file of files) {
    const point = wanted.get(file.uri);
    const spot = point && areas.get(point.output)!(point);
    if (spot) items.push({ ...file, width, height, size: grid, ...spot });
    else unplaced.push(file);
  }
  const available = [...areas.values()];
  let page = 0;
  for (const file of unplaced) {
    let spot: Spot | undefined;
    while (page < available.length && !spot) {
      spot = available[page]!();
      if (!spot) page++;
    }
    if (!spot) break;
    items.push({ ...file, width, height, size: grid, ...spot });
  }
  return items;
}
