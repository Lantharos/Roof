import type { MenuEntry } from "../../../../../app/menu/entries.ts";

export type Preview =
  | { kind: "window"; toplevel: number }
  | { kind: "glyph"; text: string }
  | { kind: "text"; text: string }
  | { kind: "image"; src: string }
  | { kind: "answer" };

export interface Icon {
  src: string;
  symbolic: boolean;
}

export interface SearchItem {
  key: string;
  title: string;
  description: string;
  icon: Icon;
  glyph?: string;
  pinned?: boolean;
  preview?: Preview;
  activate(): void;
  reveal?(): void;
  menu?(): MenuEntry[];
}

export interface Ranked {
  item: SearchItem;
  score: number;
}

export type GroupId = "apps" | "commands" | "windows" | "actions" | "settings" | "clipboard" | "emoji" | "files" | "contents" | "web";

export interface SearchGroup {
  title: string;
  items: SearchItem[];
}

export interface SearchView {
  best: SearchItem | null;
  groups: SearchGroup[];
  pending: boolean;
  fresh: boolean;
}
