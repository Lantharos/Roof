import { feed } from "@lantharos/adler";

export interface Desktop {
  pinned: string[];
  twelveHour: boolean;
  dark: boolean;
}

export interface Network {
  kind: "wireless" | "wired" | "connecting" | "offline";
  strength?: number;
}

export interface Battery {
  present: boolean;
  percent: number;
  charging: boolean;
}

export interface Sound {
  present: boolean;
  muted?: boolean;
  percent?: number;
}

export const desktop = feed<Desktop>("desktop");
export const network = feed<Network>("network");
export const battery = feed<Battery>("battery");
export const sound = feed<Sound>("sound");
export const startOpen = feed<boolean>("start");
export const airplane = feed<boolean>("airplane");
export const bluetooth = feed<boolean>("bluetooth");
