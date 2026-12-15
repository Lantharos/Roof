import { feed } from "@lantharos/adler";

import type { Notice } from "../../../app/osd.tsx";

export interface Key {
  name: string;
  accelerators: string[];
  repeats: boolean;
  lockScreen: boolean;
  unmaskable: boolean;
}

export interface Launch {
  serial: number;
  app?: string;
  uris: string[];
  focus?: boolean;
  command?: string[];
}

export const keys = feed<Key[]>("keys");
export const notice = feed<Notice>("osd");
export const launches = feed<Launch>("launch");
export const desktop = feed<{ dark: boolean }>("desktop");
