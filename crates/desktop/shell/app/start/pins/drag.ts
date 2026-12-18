import { after, startFileDrag, createSignal, onCleanup, type Drag } from "@lantharos/adler";
import { cells, type Cell } from "../apps.ts";
import { folder, scrolled, setScrolled } from "../state.ts";
import { combine, enter, launcher, move } from "./layout.ts";

export const COLUMNS = 6;
export const PITCH = 98;
export const STRIDE = 104;
export const rows = () => Math.ceil(cells().length / COLUMNS);
export const maxScroll = () => Math.max(0, rows() - 4);
const id = (cell: Cell) => cell.kind === "app" ? launcher(cell.app.id) : cell.id;

type Target = { index: number; mode: "before" | "after" | "into" | "out" | "end" };
const [target, setTarget] = createSignal<Target | null>(null);
export const hint = (index: number) => target()?.index === index ? target()?.mode : undefined;

function at(x: number, y: number, item: Cell): Target | null {
  if (x < 0 || x > STRIDE * COLUMNS) return null;
  if (y < 0) return folder() && y > -40 ? { index: -1, mode: "out" } : null;
  if (y > PITCH * 4 + 24) return null;
  const column = Math.floor(x / STRIDE);
  const index = column + (Math.floor(y / PITCH) + scrolled()) * COLUMNS;
  if (index >= cells().length) return { index, mode: "end" };
  const fraction = x / STRIDE - column;
  const into = !folder() && item.kind === "app" && fraction > 0.25 && fraction < 0.75;
  return { index, mode: into ? "into" : fraction < 0.5 ? "before" : "after" };
}

export function dragFor(item: Cell, index: number) {
  const [held, set] = createSignal<{ x: number; y: number } | null>(null);
  let exporting = false;
  let originX = 0, originY = 0, start = 0;
  let cancel = () => {};
  function stop() {
    cancel();
    if (!held()) return;
    set(null);
    setTarget(null);
  }
  onCleanup(stop);
  const gesture: Drag = {
    start(x, y) {
      exporting = false;
      start = scrolled();
      originX = index % COLUMNS * STRIDE + x;
      originY = (Math.floor(index / COLUMNS) - start) * PITCH + y;
    },
    move(dx, dy) {
      if (exporting) return;
      if (!held() && Math.hypot(dx, dy) < 8) return;
      cancel();
      const y = originY + dy;
      const x = originX + dx;
      const outside = x < 0 || x > COLUMNS * STRIDE || y < -40 || y > PITCH * 4 + 24;
      if (outside && item.kind === "app" && item.app.file) {
        stop();
        exporting = true;
        startFileDrag([item.app.file], item.app.icon || undefined);
        return;
      }
      const step = y > PITCH * 4 - 20 ? 1 : y >= 0 && y < 20 ? -1 : 0;
      function hover() {
        set({ x: dx, y: dy + (scrolled() - start) * PITCH });
        const over = at(originX + dx, y, item);
        setTarget(over?.index === index ? null : over);
        const next = Math.max(0, Math.min(scrolled() + step, maxScroll()));
        if (next !== scrolled()) cancel = after(320, () => { setScrolled(next); hover(); });
      }
      hover();
    },
    end() {
      const drop = target();
      stop();
      if (!drop) return;
      if (drop.mode === "out") {
        move(id(item), null);
        return enter(null);
      }
      const other = cells()[drop.index];
      if (drop.mode === "into" && other) combine(id(item), id(other));
      else move(id(item), folder(), other && id(other), drop.mode === "after");
    },
  };
  return { held, gesture };
}
