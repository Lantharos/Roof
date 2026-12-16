import { feed } from "@lantharos/adler";

import type { LayoutName } from "../../../../../../../app/layouts.ts";

export interface Desktop {
  dark: boolean;
  layoutNames: LayoutName[];
  recentSources: [string, string][];
  keys: { nextLayout: string[]; previousLayout: string[] };
}

export const desktop = feed<Desktop>("desktop");
