import { feed } from "@lantharos/adler";

export interface Desktop {
  dark: boolean;
  layouts: string[];
  screenKeyboard: boolean;
}

export interface Field {
  active: boolean;
  activations: number;
  purpose: number;
  hints: number;
  before: string;
  unavailable: boolean;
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
export const touch = feed<boolean>("touch");
export const levels = feed<{ levels: ModelLevel[] }>("levels");
export const emoji = feed<{ group: string; emoji: EmojiEntry[] }[]>("emoji");
