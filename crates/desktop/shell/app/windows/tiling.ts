import { boardShown } from "./board.ts";
import { createEffect, createMemo, createSignal, onCleanup } from "@lantharos/adler";
import { controlToplevel, outputs, shortcut, toplevels, workspaces, type Toplevel } from "@lantharos/adler/shell";

import { desktop, locked, type Desktop } from "../feeds.ts";
import { writeSetting } from "../panels/quick/state.ts";
import { DIRECTIONS, neighbor, type Box, type Direction } from "./layouts/geometry.ts";
import { desktopNumber } from "./workspaces.ts";
import { Space } from "./space.ts";
import { closePicker, followPicker, toggleOverview, toggleSnap } from "./picker.tsx";

type Preferences = Desktop["tiling"];
const spaces = new Map<string, Space>();
const spaceKey = (window: Toplevel) => `${window.workspace === null ? null : desktopNumber(window.workspace)}:${window.output}`;
const outputOf = (key: string) => key.slice(key.indexOf(":") + 1);
const active = () => toplevels().find(window => window.activated);
const floating = new Map<number, boolean>();
const [refloated, setRefloated] = createSignal(0);
let managed = new Set<number>();
let layout = "";

function rehome(groups: Map<string, Toplevel[]>) {
  const matches = [...groups].flatMap(([key, group]) => [...spaces].flatMap(([old, space]) => {
    const shared = outputOf(old) === outputOf(key) ? group.filter(window => space.has(window.id)).length : 0;
    return shared ? [{ key, space, shared, stayed: old === key }] : [];
  })).sort((a, b) => b.shared - a.shared || Number(b.stayed) - Number(a.stayed));
  spaces.clear();
  const taken = new Set<Space>();
  for (const { key, space } of matches) {
    if (spaces.has(key) || taken.has(space)) continue;
    spaces.set(key, space);
    taken.add(space);
  }
}

function sync() {
  const settings = desktop()?.tiling;
  if (!settings) return;
  refloated();
  const windows = toplevels();
  const nextLayout = settings.mode + settings.layout;
  if (layout !== nextLayout) {
    spaces.clear();
    closePicker();
    layout = nextLayout;
  }
  const groups = new Map<string, Toplevel[]>();
  const next = new Set<number>();
  const live = new Set(windows.map(window => window.id));
  for (const id of floating.keys()) if (!live.has(id)) floating.delete(id);
  if (settings.mode !== "off") {
    for (const window of windows) {
      if (boardShown() && window.workspace === workspaces().active) continue;
      if (!window.tileable || !window.workArea || window.minimized || (window.fullscreen && !managed.has(window.id)) || window.maximized || window.sticky) continue;
      if (!floating.has(window.id)) floating.set(window.id, settings.floating.includes(window.appId));
      if (floating.get(window.id)) continue;
      const key = spaceKey(window);
      const group = groups.get(key) ?? [];
      group.push(window);
      groups.set(key, group);
      next.add(window.id);
    }
  }
  for (const id of managed) if (!next.has(id) && live.has(id)) controlToplevel(id, "float");
  managed = next;
  rehome(groups);
  for (const [key, group] of groups) {
    const space = spaces.get(key) ?? new Space(settings, group[0]!.workArea!);
    spaces.set(key, space);
    space.sync(group, settings);
  }
}

function toggleFloating(window: Toplevel, settings: Preferences) {
  if (!window.tileable) return;
  const value = !floating.get(window.id);
  floating.set(window.id, value);
  setRefloated((count) => count + 1);
  if (!window.appId) return;
  const apps = new Set(settings.floating);
  if (value) apps.add(window.appId);
  else apps.delete(window.appId);
  writeSetting("/com/lantharos/luft/floating-apps", apps.size ? JSON.stringify([...apps]) : "@as []");
}

function crossDisplay(window: Toplevel, verb: string, direction: Direction) {
  if (!window.displays.includes(direction)) return;
  if (verb === "move") return controlToplevel(window.id, `display:${direction}`);
  if (verb !== "focus") return;
  const screens = new Map(outputs().map(output => [output.id, output]));
  const position = (item: Toplevel) => {
    const screen = screens.get(item.output);
    const box = spaces.get(spaceKey(item))?.position(item.id);
    if (!screen || !box) return;
    return { ...box, x: screen.x + box.x, y: screen.y + box.y };
  };
  const from = position(window);
  if (!from) return;
  const candidates = new Map<number, Box>();
  for (const item of toplevels()) {
    if (item.output === window.output || (item.workspace !== null && item.workspace !== workspaces().active)) continue;
    const box = position(item);
    if (box) candidates.set(item.id, box);
  }
  const target = neighbor(from, candidates, direction);
  if (target !== null) controlToplevel(target, "activate");
}

function run(key: string) {
  const window = active();
  const settings = desktop()?.tiling;
  if (!settings || locked()) return;
  if (key === "snap-layouts") return toggleSnap(window);
  if (!window || window.fullscreen) return;
  const action = key.slice("tiling-".length);
  if (action === "toggle-floating") return toggleFloating(window, settings);
  const space = spaces.get(spaceKey(window));
  if (!space || !managed.has(window.id)) return;
  if (action === "overview") return toggleOverview(window, space);
  const [verb, name] = action.split("-");
  const direction = DIRECTIONS.find(dir => dir === name);
  if (!verb || !direction || verb === "stack") return space.command(action);
  if (!space.direction(window.id, verb, direction) && !space.strip) crossDisplay(window, verb, direction);
}

function enabled(key: string, mode: Preferences["mode"]) {
  if (key === "snap-layouts") return mode === "off";
  if (mode === "scrolling") return true;
  return mode === "tiling" && (key === "tiling-toggle-floating" || /^tiling-(focus|move|resize)-(up|down|left|right)$/.test(key));
}

export function followWindows() {
  createEffect(sync);
  followPicker();
  const bindings = createMemo(() => {
    if (boardShown()) return "[]";
    const settings = desktop()?.tiling;
    return JSON.stringify(settings ? Object.entries(settings.keys).filter(([key]) => enabled(key, settings.mode)) : []);
  });
  createEffect(() => {
    for (const [key, accelerators] of JSON.parse(bindings()) as [string, string[]][]) {
      for (const accelerator of accelerators) {
        onCleanup(shortcut(accelerator, { pressed: () => run(key) }, { repeats: /^tiling-(resize|focus|move)-/.test(key) }));
      }
    }
  });
}

let swipe: { space: Space; start: number; scale: number } | null = null;

export function panStrip(phase: string, distance: number, velocity: number) {
  if (phase === "begin") {
    const window = active();
    const space = window && !window.fullscreen ? spaces.get(spaceKey(window)) : null;
    swipe = space?.strip && !locked() && space.strip.columns.length > 0
      ? { space, start: space.strip.offset, scale: space.strip.viewWidth * (desktop()?.naturalScroll === false ? -1 : 1) }
      : null;
  }
  if (!swipe) return false;
  const { start, space, scale } = swipe;
  const finish = phase === "cancel" || phase === "end" || locked();
  const x = phase === "cancel" || locked() ? start : start + (distance + (finish ? velocity * 0.18 : 0)) * scale;
  space.pan(x, !!finish);
  if (finish) swipe = null;
  return true;
}
