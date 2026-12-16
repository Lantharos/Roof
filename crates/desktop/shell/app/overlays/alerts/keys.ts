import { onCleanup, type Key } from "@lantharos/adler";

type Handler = (key: Key) => void;

export interface SheetKeys {
  route: Handler;
  take(slot: "alert" | "frozen", handler: Handler): void;
}

export function sheetKeys(): SheetKeys {
  const slots: Record<"alert" | "frozen", Handler | null> = { alert: null, frozen: null };
  return {
    route: (key) => (slots.frozen ?? slots.alert)?.(key),
    take(slot, handler) {
      slots[slot] = handler;
      onCleanup(() => {
        if (slots[slot] === handler) slots[slot] = null;
      });
    },
  };
}
