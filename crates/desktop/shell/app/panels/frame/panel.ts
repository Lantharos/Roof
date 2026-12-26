import { batch, createEffect, createMemo, createSignal, onCleanup, untrack, type Accessor } from "@lantharos/adler";

import { afterFluid } from "../../../../../../app/look/motion.ts";

export interface Panel {
  shown: Accessor<boolean>;
  leaving: Accessor<boolean>;
  fluid: Accessor<boolean | number>;
  pull(progress: number): void;
  release(): void;
  close(): void;
  toggle(): void;
  dismissed(): void;
}

export const opened = (panel: Panel) => panel.shown() && !panel.leaving();

export function createPanel(): Panel {
  const [shown, setShown] = createSignal(false);
  const [leaving, setLeaving] = createSignal(false);
  const [progress, setProgress] = createSignal<number | null>(null);
  let finishClosing = () => {};
  let dismissed = false;

  const open = () => {
    finishClosing();
    finishClosing = () => {};
    batch(() => {
      if (dismissed) setShown(false);
      dismissed = false;
      setLeaving(false);
      setShown(true);
    });
  };

  const close = () => {
    if (!shown() || leaving()) return;
    batch(() => {
      setLeaving(true);
      setProgress(null);
    });
    finishClosing = afterFluid(() => {
      finishClosing = () => {};
      batch(() => {
        setShown(false);
        setLeaving(false);
      });
    });
  };

  return {
    shown,
    leaving,
    fluid: () => progress() ?? !leaving(),
    pull(value) {
      batch(() => {
        setProgress(value);
        if (!shown() || leaving()) open();
      });
    },
    release: () => setProgress(null),
    close,
    toggle() {
      if (shown() && !leaving()) close();
      else open();
    },
    dismissed() {
      dismissed = true;
      close();
    },
  };
}

export function suppliedPanel<T>(read: Accessor<T | null | undefined>) {
  const source = createMemo(read);
  const [items, setItems] = createSignal<T[]>([]);
  createEffect(() => {
    const current = source();
    if (current != null) setItems([current]);
    else if (untrack(items).length) onCleanup(afterFluid(() => setItems([])));
  });
  return { items, open: createMemo(() => source() != null) };
}
