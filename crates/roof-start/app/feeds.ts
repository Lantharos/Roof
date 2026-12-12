import { feed } from "@lantharos/adler";

export interface Folder {
  name: string;
  apps: string[];
}

export interface StartLayout {
  items: string[];
  folders: Record<string, Folder>;
}

export interface Desktop {
  start: StartLayout | null;
  dark: boolean;
}

export interface Account {
  name: string;
  icon: string | null;
}

export const desktop = feed<Desktop>("desktop");
export const account = feed<Account>("account");
