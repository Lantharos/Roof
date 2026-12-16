import { feed } from "@lantharos/adler";

export interface Keys {
  switchWindows: string[];
  switchWindowsBackward: string[];
  switchGroup: string[];
  switchGroupBackward: string[];
  closeInSwitcher: string[];
}

export interface Desktop {
  dark: boolean;
  keys: Keys;
  windowsFromWorkspace: boolean;
  groupFromWorkspace: boolean;
}

export const desktop = feed<Desktop>("desktop");
