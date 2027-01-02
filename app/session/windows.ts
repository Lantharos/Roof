import { createEffect, createSignal, untrack } from "@lantharos/adler";
import { toplevels, type Toplevel } from "@lantharos/adler/shell";

const [order, setOrder] = createSignal<number[]>([]);

export function followRecent() {
  createEffect(() => {
    const open = toplevels().map((window) => window.id);
    const active = toplevels().find((window) => window.activated)?.id;
    untrack(() => {
      const kept = order().filter((id) => open.includes(id));
      const opened = open.filter((id) => !kept.includes(id));
      const known = [...kept, ...opened];
      setOrder(active === undefined ? known : [active, ...known.filter((id) => id !== active)]);
    });
  });
}

export function recentWindows(): Toplevel[] {
  const windows = toplevels();
  return order().flatMap((id) => windows.filter((window) => window.id === id));
}
