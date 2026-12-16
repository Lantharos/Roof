import { after, createEffect, createSignal, onCleanup, untrack, type Accessor } from "@lantharos/adler";

export const CLOSE_MS = 167;

export interface Held<T> {
  value: T;
  closing: boolean;
}

export function linger<T>(source: Accessor<T | null>): Accessor<Held<T> | null> {
  const [held, setHeld] = createSignal<Held<T> | null>(null);
  createEffect(() => {
    const value = source();
    if (value !== null) return setHeld({ value, closing: false });
    const last = untrack(held);
    if (!last) return;
    setHeld({ value: last.value, closing: true });
    onCleanup(after(CLOSE_MS, () => setHeld(null)));
  });
  return held;
}

export function lingerEach<T extends { id: number }>(source: Accessor<T[]>): Accessor<Held<T>[]> {
  const [held, setHeld] = createSignal<Held<T>[]>([]);
  const leaving = new Map<number, () => void>();
  const drop = (id: number) => {
    leaving.delete(id);
    setHeld(untrack(held).filter((entry) => entry.value.id !== id));
  };
  createEffect(() => {
    const present = source();
    const ids = new Set(present.map((value) => value.id));
    for (const id of ids) {
      leaving.get(id)?.();
      leaving.delete(id);
    }
    const gone = untrack(held).filter((entry) => !ids.has(entry.value.id));
    for (const { value } of gone) {
      if (!leaving.has(value.id)) leaving.set(value.id, after(CLOSE_MS, () => drop(value.id)));
    }
    setHeld([...present.map((value) => ({ value, closing: false })), ...gone.map(({ value }) => ({ value, closing: true }))]);
  });
  return held;
}
