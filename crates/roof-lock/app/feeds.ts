import { feed } from "@lantharos/adler";

import type { Battery } from "../../../app/battery.ts";
import type { LayoutName } from "../../../app/layouts.ts";
import type { Notice } from "../../../app/osd.tsx";

export interface Desktop {
  dark: boolean;
  twelveHour: boolean;
  wallpaper: string | null;
  lockMaterial: string;
  layoutNames: LayoutName[];
  keys: { nextLayout: string[]; previousLayout: string[] };
}

export interface Account {
  name: string;
  icon: string | null;
}

export interface Backdrop {
  picture: string | null;
  clock: string | null;
}

export type Reply =
  | { kind: "question"; text: string; secret: boolean }
  | { kind: "message"; text: string; error: boolean }
  | { kind: "failed"; refused: boolean; why: string }
  | { kind: "success" };

export const desktop = feed<Desktop>("desktop");
export const battery = feed<Battery>("battery");
export const account = feed<Account>("account");
export const backdrop = feed<Backdrop>("backdrop");
export const reply = feed<Reply>("unlock");
export const session = feed<{ unlocked: boolean }>("session");
export const notice = feed<Notice>("osd");
export const powerMenu = feed<number>("powerMenu");

export interface Accessibility {
  screenReader: boolean;
  zoom: boolean;
  keyboard: boolean;
  highContrast: boolean;
  dwellClick: boolean;
  largerText: boolean;
}

export const accessibility = feed<Accessibility>("accessibility");
