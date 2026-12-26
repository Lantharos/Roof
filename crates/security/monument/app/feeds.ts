import { feed } from "@lantharos/adler";

import type { Battery } from "../../../../app/session/battery.ts";
import type { LayoutName } from "../../../../app/input/layouts.ts";
import type { Look } from "../../../../app/look/scheme.ts";
import type { Notice } from "../../../../app/controls/osd.tsx";
import type { LockLook } from "./faces/look.ts";

export interface Desktop extends Look {
  twelveHour: boolean;
  showSeconds: boolean;
  wallpaper: string | null;
  wallpaperFocus: [number, number] | null;
  lockLook: LockLook;
  layoutNames: LayoutName[];
  keys: { nextLayout: string[]; previousLayout: string[] };
}

export interface Account {
  name: string;
  icon: string | null;
}

export interface Backdrop {
  picture: string | null;
  clock: string;
}

export const desktop = feed<Desktop>("desktop");
export const battery = feed<Battery>("battery");
export const account = feed<Account>("account");
export const backdrop = feed<Backdrop>("backdrop");
export const ways = feed<{ ways: string[]; last: string | null }>("ways");
export const session = feed<{ unlocked: boolean }>("session");
export const notice = feed<Notice>("osd");
export const powerMenu = feed<number>("powerMenu");
export const powerRefused = feed<object>("powerRefused");

export interface Accessibility {
  screenReader: boolean;
  zoom: boolean;
  keyboard: boolean;
  highContrast: boolean;
  dwellClick: boolean;
  largerText: boolean;
}

export const accessibility = feed<Accessibility>("accessibility");
