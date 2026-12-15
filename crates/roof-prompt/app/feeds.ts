import { feed } from "@lantharos/adler";

export interface ShortcutsPrompt {
  kind: "shortcuts";
  appId: string;
  title: string;
}

export type Prompt = ShortcutsPrompt;

export interface Desktop {
  dark: boolean;
}

export const prompt = feed<Prompt>("prompt");
export const desktop = feed<Desktop>("desktop");
