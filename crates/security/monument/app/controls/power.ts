import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";

export const powerEntries = (): MenuEntry[] => [
  { label: t("lock-screen-suspend"), run: () => post("power", "suspend") },
  { label: t("lock-screen-restart"), run: () => post("power", "restart") },
  { label: t("lock-screen-power-off"), run: () => post("power", "power-off") },
];
