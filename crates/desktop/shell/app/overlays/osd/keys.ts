import { createEffect, createMemo, lockKeys, onCleanup, untrack } from "@lantharos/adler";
import { controlToplevel, displaysOn, launch, outputs, post, run, shortcut } from "@lantharos/adler/shell";

import { recentWindows } from "../../../../../../app/session/windows.ts";
import { keys, launches, type Key, type Launch } from "./feeds.ts";

function bind(key: Key) {
  const options = { repeats: key.repeats, lockScreen: key.lockScreen, unmaskable: key.unmaskable };
  const power = key.name === "power";
  const pressed = (output?: string) => {
    if (power && !displaysOn()) return;
    post("key", { name: key.name, output });
  };
  for (const accelerator of key.accelerators) onCleanup(shortcut(accelerator, { pressed }, options));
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
  createEffect(() => post("displays", { on: displaysOn() }));
  createEffect(() => post("outputs", outputs().map(({ name }) => name)));
  createEffect(() => {
    const asked = launches();
    if (asked) untrack(() => open(asked));
  });
}

function open(asked: Launch) {
  if (asked.command) return run(...asked.command);
  if (!asked.app) return;
  const running = asked.focus && recentWindows().find((window) => window.appId === asked.app);
  if (running) controlToplevel(running.id, "activate");
  else launch(asked.app, asked.uris);
}
