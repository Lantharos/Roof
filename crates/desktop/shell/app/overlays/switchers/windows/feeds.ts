import { feed } from "@lantharos/adler/shell";

import type { Look } from "../../../../../../../app/look/scheme.ts";

export interface Keys {
  switchWindows: string[];
  switchWindowsBackward: string[];
  switchGroup: string[];
  switchGroupBackward: string[];
  closeInSwitcher: string[];
}

export interface Desktop extends Look {
  keys: Keys;
  windowsFromWorkspace: boolean;
  groupFromWorkspace: boolean;
}

export const desktop = feed<Desktop>("desktop");
