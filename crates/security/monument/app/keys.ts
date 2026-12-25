import { onCleanup, onKey, type Key } from "@lantharos/adler";

type Listener = (key: Key) => void;

const behind = new Set<Listener>();
let menu: Listener | null = null;

onKey((key) => {
  if (menu) return menu(key);
  for (const listener of [...behind]) if (behind.has(listener)) listener(key);
});

/** Gives an open menu every key until it closes, so none reaches what is behind it. */
export function takeKeys(listener: Listener): () => void {
  menu = listener;
  const release = () => {
    if (menu === listener) menu = null;
  };
  onCleanup(release);
  return release;
}

/** Hears the keys no open menu takes. */
export function onFreeKey(listener: Listener): void {
  behind.add(listener);
  onCleanup(() => behind.delete(listener));
}
