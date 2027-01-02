import { createEffect } from "@lantharos/adler";
import { feed, post, spawn } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import type { Control } from "../controls/controls.tsx";
import { accessibility } from "../feeds.ts";
import { blackout } from "../shade.tsx";
import type { Greeter, Person, Session } from "./feeds.ts";

interface PowerChoices {
  suspend: boolean;
  restart: boolean;
  powerOff: boolean;
}

const powerChoices = feed<PowerChoices>("powerChoices");

export function preferredSession(greeter: Greeter, person: Person | null): Session | null {
  const named = (id?: string | null) => greeter.sessions.find((session) => session.id === id);
  return named(person?.session) ?? named(greeter.defaultSession) ?? null;
}

export function sessionControl(greeter: () => Greeter | undefined, chosen: () => Session | null, choose: (session: Session) => void): Control {
  return {
    face: () => <view class="text-[13px] font-medium text-menu-ink">{() => chosen()?.name ?? ""}</view>,
    entries: () =>
      (greeter()?.sessions ?? []).map((session) => ({ label: session.name, checked: session.id === chosen()?.id, run: () => choose(session) })),
    shown: () => (greeter()?.sessions.length ?? 0) > 1,
  };
}

export const powerEntries = (): MenuEntry[] => {
  const can = powerChoices();
  const entries: [boolean | undefined, MenuEntry][] = [
    [can?.suspend, { label: t("greeter-suspend"), run: () => post("power", "suspend") }],
    [can?.restart, { label: t("greeter-restart"), run: () => blackout(() => post("power", "restart")) }],
    [can?.powerOff, { label: t("greeter-power-off"), run: () => blackout(() => post("power", "power-off")) }],
  ];
  return entries.filter(([allowed]) => allowed).map(([, entry]) => entry);
};

/** Starts the screen reader when it's turned on; it ends itself when turned off. */
export function followScreenReader() {
  let reading = false;
  createEffect(() => {
    const wanted = accessibility()?.screenReader ?? false;
    if (wanted && !reading) spawn("orca", "--replace");
    reading = wanted;
  });
}
