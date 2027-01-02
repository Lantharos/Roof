import { feed } from "@lantharos/adler/shell";

import type { LayoutName } from "../../../../app/input/layouts.ts";
import type { Look } from "../../../../app/look/scheme.ts";

export interface Desktop extends Look {
  layoutNames: LayoutName[];
  screenKeyboard: boolean;
  keySounds: boolean;
}

export interface Field {
  active: boolean;
  hidden: boolean;
  activations: number;
  purpose: number;
  hints: number;
  before: string;
}

export type KeyAction = "hide" | "languageMenu" | "emoji" | "modifier" | "delete" | "levelSwitch";

export interface ModelKey {
  strings?: string[];
  label?: string;
  iconName?: string;
  keyval?: string;
  action?: KeyAction;
  level?: string;
  width?: number;
  height?: number;
  leftOffset?: number;
}

export interface ModelLevel {
  level: string;
  rows: ModelKey[][];
}

export type EmojiEntry = string | [label: string, light: string];

export const desktop = feed<Desktop>("desktop");
export const field = feed<Field>("field");
export const touchTyping = feed<boolean>("touchTyping");
export const levels = feed<{ levels: ModelLevel[] }>("levels");
export const emoji = feed<{ group: string; emoji: EmojiEntry[] }[]>("emoji");
