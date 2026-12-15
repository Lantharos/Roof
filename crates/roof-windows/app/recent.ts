import { createEffect, createSignal, toplevels, untrack, type Toplevel } from "@lantharos/adler";

const [order, setOrder] = createSignal<number[]>([]);

export function followRecent() {
  createEffect(() => {
    const windows = toplevels();
    untrack(() => {
      const kept = order().filter((id) => windows.some((window) => window.id === id));
      const opened = windows.filter((window) => !kept.includes(window.id)).map((window) => window.id);
      const active = windows.find((window) => window.activated)?.id;
      const known = [...kept, ...opened];
      setOrder(active === undefined ? known : [active, ...known.filter((id) => id !== active)]);
    });
  });
}

export function recentWindows(): Toplevel[] {
  const windows = toplevels();
  return order().flatMap((id) => windows.filter((window) => window.id === id));
}
