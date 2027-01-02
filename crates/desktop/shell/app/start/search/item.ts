import type { MenuEntry } from "../../../../../../app/menu/entries.ts";
import type { AppInfo } from "@lantharos/adler/shell";

export interface Icon {
  src: string;
  symbolic: boolean;
}

export interface SearchItem {
  key: string;
  title: string;
  description: string;
  icon: Icon;
  app?: AppInfo;
  menu?: () => MenuEntry[];
  reveal?: () => void;
  preview?: { window: number } | { glyph: string } | { text: string } | { src: string } | "answer";
  activate(): void;
}

export interface Ranked {
  item: SearchItem;
  score: number;
}
