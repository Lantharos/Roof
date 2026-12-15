import { post } from "@lantharos/adler";

import type { MenuEntry } from "../../../../app/menu/entries.ts";

export const powerEntries = (): MenuEntry[] => [
  { label: "Sleep", run: () => post("power", "suspend") },
  { label: "Restart…", run: () => post("power", "restart") },
  { label: "Power off…", run: () => post("power", "power-off") },
];
