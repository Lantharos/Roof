import { controlToplevel, createEffect, createMemo, launch, lockKeys, onCleanup, outputs, post, shortcut, spawn, untrack } from "@lantharos/adler";

import { followRecent, recentWindows } from "../../../../app/windows.ts";
import { keys, launches, type Key, type Launch } from "./feeds.ts";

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
  followRecent();
  createEffect(() => {
    const asked = launches();
    if (asked) untrack(() => open(asked));
  });
}

function open(asked: Launch) {
  if (asked.command) return spawn(...asked.command);
  if (!asked.app) return;
  const running = asked.focus && recentWindows().find((window) => window.appId === asked.app);
  if (running) controlToplevel(running.id, "activate");
  else launch(asked.app, asked.uris);
}
