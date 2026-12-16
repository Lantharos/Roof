import type { AppInfo } from "@lantharos/adler";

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
  activate(): void;
}

export interface Ranked {
  item: SearchItem;
  score: number;
}
