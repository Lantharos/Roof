import { feed } from "@lantharos/adler/shell";

import type { Notice } from "../../../../../../app/controls/osd.tsx";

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

export interface Field {
  active: boolean;
  activations: number;
}

export type Heard =
  | { event: "partial" | "typed"; text: string }
  | { event: "level"; level: number }
  | { event: "quiet" }
  | { event: "started"; session: number }
  | { event: "stopped"; session: number; text: string }
  | { event: "failed"; session: number; reason: "not-installed" | "other" }
  | { event: "failed"; session: number; reason: "unsupported"; language: string };

export interface DictationSettings {
  enabled: boolean;
  dictate: string[];
  copilot: { seen: boolean; hold: boolean; press: "search" | "app" | "nothing"; app: string | null };
}

export const field = feed<Field>("field");
export const speech = feed<Heard[]>("speech");
export const dictationSettings = feed<DictationSettings>("dictation-settings");
