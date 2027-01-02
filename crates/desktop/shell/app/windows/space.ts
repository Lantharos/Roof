import { controlToplevel, type Toplevel } from "@lantharos/adler/shell";

import { Dwindle } from "./layouts/dwindle.ts";
import { MasterStack } from "./layouts/master.ts";
import { Strip } from "./layouts/strip.ts";
import type { TiledLayout } from "./layouts/layout.ts";
import { axisOf, contains, forward, inset, length, neighbor, sameBox, type Box, type Direction } from "./layouts/geometry.ts";
import type { Desktop } from "../feeds.ts";

type Preferences = Desktop["tiling"];
const GAPS = { none: 0, small: 5, medium: 10, large: 20 };
const EDGES = [[1, "up"], [2, "down"], [4, "left"], [8, "right"]] as const;

export class Space {
  readonly strip: Strip<number> | null;
  private readonly tiles: TiledLayout<number> | null;
  private focused: number | null = null;
  private boxes = new Map<number, Box>();
  private applied = new Map<number, Box | null>();
  private grabs = new Map<number, number>();
  private gap = 0;
  private panning = false;
  private fullscreen = new Set<number>();

  constructor(preferences: Preferences, public area: Box) {
    this.strip = preferences.mode === "scrolling" ? new Strip() : null;
    this.tiles = this.strip ? null : preferences.layout === "master" ? new MasterStack() : new Dwindle();
  }

  sync(windows: Toplevel[], preferences: Preferences) {
    const gap = GAPS[preferences.gap];
    const area = windows[0]!.workArea!;
    const changed = !sameBox(area, this.area) || gap !== this.gap;
    this.area = area;
    this.gap = gap;
    this.strip?.setView(area, gap);
    const layout = this.strip ?? this.tiles!;
    const ids = new Set(windows.map(window => window.id));
    let reflow = changed;
    const fullscreen = new Set(windows.filter(window => window.fullscreen).map(window => window.id));
    for (const id of this.fullscreen) {
      if (fullscreen.has(id)) continue;
      this.applied.delete(id);
      reflow = true;
    }
    this.fullscreen = fullscreen;
    for (const id of [...layout.windows]) {
      if (ids.has(id)) continue;
      layout.remove(id);
      this.applied.delete(id);
      this.grabs.delete(id);
      reflow = true;
    }
    const beside = preferences.newWindows === "beside-focused";
    for (const { id, interaction } of windows) {
      if (!layout.has(id)) {
        this.strip?.add(id, beside);
        this.tiles?.insert(id, beside ? this.focused : null);
        reflow = true;
      }
      if (interaction?.edges) this.grabs.set(id, interaction.edges);
      else if (this.grabs.has(id) && interaction) {
        this.drop(id, this.grabs.get(id)!, interaction);
        this.applied.delete(id);
        this.grabs.delete(id);
        reflow = true;
      }
    }
    const activated = windows.find(window => window.activated);
    if (activated && (this.focused !== activated.id || reflow)) {
      this.focused = activated.id;
      this.strip?.focus(activated.id);
      if (this.strip && !this.panning) {
        this.strip.reveal();
        reflow = true;
      }
    }
    if (reflow) this.arrange();
  }

  private drop(id: number, edges: number, frame: Box) {
    if (edges === 16) {
      const other = [...this.boxes].find(([key, box]) => key !== id && contains(box, frame.x + frame.width / 2, frame.y + frame.height / 2));
      if (!other) return;
      this.tiles?.swap(id, other[0]);
      this.strip?.swap(id, other[0]);
      return;
    }
    const { x, y, width, height } = frame;
    const positions = { up: y, down: y + height, left: x, right: x + width };
    for (const [bit, direction] of EDGES) {
      if (!(edges & bit)) continue;
      this.tiles?.moveEdge(id, direction, positions[direction]);
      if (axisOf(direction) === "horizontal") this.strip?.setWidth(id, width);
      else this.strip?.moveRowEdge(id, direction === "down", positions[direction]);
    }
  }

  private arrange() {
    const area = this.area;
    this.boxes = this.strip?.layout() ?? this.tiles!.arrange(inset(area, this.gap), this.gap);
    for (const [id, box] of this.boxes) {
      if (this.grabs.has(id) || this.fullscreen.has(id)) continue;
      const previous = this.applied.get(id);
      const { x, y, width, height } = box;
      if (x + width <= area.x || x >= area.x + area.width) {
        if (previous !== null) controlToplevel(id, "park");
        this.applied.set(id, null);
      } else if (!previous || !sameBox(previous, box)) {
        controlToplevel(id, `tile:${Math.round(x)},${y},${width},${height}`);
        this.applied.set(id, box);
      }
    }
  }

  has(id: number) {
    return (this.strip ?? this.tiles!).has(id);
  }

  position(id: number) {
    return this.boxes.get(id);
  }

  direction(id: number, action: string, direction: Direction) {
    const from = this.boxes.get(id);
    if (!from) return false;
    const strip = this.strip;
    const axis = axisOf(direction);
    const horizontal = axis === "horizontal";
    const step = forward(direction) ? 1 : -1;
    if (action === "resize") {
      if (strip) horizontal ? strip.resizeWidth(step) : strip.resizeRow(step);
      else this.tiles!.resize(id, direction, Math.round(length(this.area, axis) * 0.05));
    } else {
      const other = strip ? horizontal ? strip.columnAt(step) : strip.rowAt(step) : neighbor(from, this.boxes, direction);
      if (other == null) return false;
      if (action === "focus") {
        controlToplevel(other, "activate");
        return true;
      }
      if (strip) horizontal ? strip.moveColumn(step) : strip.moveRow(step);
      else this.tiles!.swap(id, other);
    }
    strip?.reveal();
    this.arrange();
    return true;
  }

  command(action: string) {
    const strip = this.strip;
    if (!strip) return;
    switch (action) {
      case "cycle-width": strip.cycleWidth(); break;
      case "maximize-column": strip.maximize(); break;
      case "expand-column": strip.expand(); break;
      case "center-column": strip.center(); break;
      case "focus-first":
      case "focus-last": {
        const target = strip.edge(action === "focus-last");
        if (target !== null) controlToplevel(target, "activate");
        return;
      }
      case "move-first":
      case "move-last": strip.moveColumnToEdge(action === "move-last"); break;
      case "stack-left":
      case "stack-right": strip.stack(action === "stack-left" ? -1 : 1); break;
    }
    if (action !== "center-column") strip.reveal();
    this.arrange();
  }

  pan(offset: number, finish: boolean) {
    const strip = this.strip!;
    this.panning = !finish;
    if (finish) {
      const snap = strip.snap(offset);
      strip.offset = snap.offset;
      const column = strip.columns[snap.column]!;
      controlToplevel(column.windows[column.row]!, "activate");
    } else strip.offset = Math.round(offset);
    this.arrange();
  }
}
