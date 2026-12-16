import { post, symbol } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { palette } from "../../../../../app/palette.ts";
import type { Control } from "../controls/controls.tsx";
import { blackout } from "../shade.tsx";
import type { Greeter, Person, Session } from "./feeds.ts";

const PREFERRED = "kestrel";

export function preferredSession(greeter: Greeter, person: Person | null): Session | null {
  const wanted = [person?.session, greeter.defaultSession, PREFERRED];
  return wanted.map((id) => greeter.sessions.find((session) => session.id === id)).find(Boolean) ?? greeter.sessions[0] ?? null;
}

export function sessionControl(greeter: () => Greeter | undefined, chosen: () => Session | null, choose: (session: Session) => void): Control {
  return {
    face: () => <image class="size-4" src={symbol("video-display")} fit="contain" tint={palette["menu-ink"]} />,
    entries: () =>
      (greeter()?.sessions ?? []).map((session) => ({ label: session.name, checked: session.id === chosen()?.id, run: () => choose(session) })),
    shown: () => (greeter()?.sessions.length ?? 0) > 1,
  };
}

export const powerEntries = (): MenuEntry[] => [
  { label: t("greeter-suspend"), run: () => post("power", "suspend") },
  { label: t("greeter-restart"), run: () => blackout(() => post("power", "restart")) },
  { label: t("greeter-power-off"), run: () => blackout(() => post("power", "power-off")) },
];
