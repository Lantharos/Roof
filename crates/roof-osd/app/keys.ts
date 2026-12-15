import { createEffect, createMemo, launch, lockKeys, onCleanup, outputs, post, shortcut, spawn, untrack } from "@lantharos/adler";

import { keys, launches, type Key } from "./feeds.ts";

function bind(key: Key) {
  const options = { repeats: key.repeats, lockScreen: key.lockScreen, unmaskable: key.unmaskable };
  for (const accelerator of key.accelerators) {
    onCleanup(shortcut(accelerator, { pressed: (output) => post("key", { name: key.name, output }) }, options));
  }
}

export function followKeys() {
  const bound = createMemo(() => JSON.stringify(keys() ?? []));
  createEffect(() => {
    for (const key of JSON.parse(bound()) as Key[]) bind(key);
  });
  createEffect(() => {
    const locks = lockKeys();
    if (locks) untrack(() => post("lockKeys", locks));
  });
  createEffect(() => post("outputs", outputs().map((output) => output.name)));
  createEffect(() => {
    const asked = launches();
    if (!asked) return;
    if (asked.command) spawn(...asked.command);
    else if (asked.app) launch(asked.app, asked.uris);
  });
}
