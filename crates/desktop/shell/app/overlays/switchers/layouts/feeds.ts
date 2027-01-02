import { feed } from "@lantharos/adler/shell";

import type { LayoutName } from "../../../../../../../app/input/layouts.ts";
import type { Look } from "../../../../../../../app/look/scheme.ts";

export interface Desktop extends Look {
  layoutNames: LayoutName[];
  recentSources: [string, string][];
  keys: { nextLayout: string[]; previousLayout: string[] };
}

export const desktop = feed<Desktop>("desktop");
