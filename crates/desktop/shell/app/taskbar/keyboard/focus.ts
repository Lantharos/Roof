import { createEffect, createMemo, createSignal, focusLayer, onCleanup, type AdlerNode, type LayerPlace } from "@lantharos/adler";

export interface Focusable {
  id: string;
  output: number;
  order: number[];
  activate(): void;
  open?(): boolean;
}

const registered = new Set<Focusable>();
const [version, setVersion] = createSignal(0);
const [focusedId, setFocusedId] = createSignal<string | null>(null);

const before = (first: number[], second: number[]) => {
  for (let index = 0; index < Math.max(first.length, second.length); index++) {
    const difference = (first[index] ?? -1) - (second[index] ?? -1);
    if (difference) return difference;
  }
  return 0;
};

const ordered = createMemo(() => {
  version();
  return [...registered].sort((first, second) => first.output - second.output || before(first.order, second.order));
});

export const focusedEntry = createMemo(() => ordered().find((entry) => entry.id === focusedId()) ?? null);
export const focusedOutput = () => focusedEntry()?.output ?? null;

export function focusable(entry: Focusable): () => boolean {
  registered.add(entry);
  setVersion((count) => count + 1);
  onCleanup(() => {
    registered.delete(entry);
    setVersion((count) => count + 1);
  });
  return () => focusedId() === entry.id;
}

export function focusFirst(output: number, backward: boolean) {
  const mine = ordered().filter((entry) => entry.output === output);
  setFocusedId((backward ? mine.at(-1) : mine[0])?.id ?? null);
}

export function moveFocus(step: number) {
  const current = focusedEntry();
  if (!current) return;
  const mine = ordered().filter((entry) => entry.output === current.output);
  const next = mine[mine.indexOf(current) + step];
  if (next) setFocusedId(next.id);
}

export function leaveFocus() {
  setFocusedId(null);
}

export function layerFocus(holds: (entry: Focusable) => boolean) {
  const held = createMemo(() => {
    const entry = focusedEntry();
    return !!entry && holds(entry);
  });
  return {
    keyboard: (): LayerPlace["keyboard"] => (held() ? "onDemand" : "none"),
    leave: () => {
      if (held()) leaveFocus();
    },
    follow(layer: AdlerNode) {
      createEffect(() => {
        if (held()) focusLayer(layer);
      });
      return layer;
    },
  };
}
