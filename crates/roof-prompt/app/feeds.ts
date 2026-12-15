import { feed } from "@lantharos/adler";

export interface ShortcutsPrompt {
  kind: "shortcuts";
  appId: string;
  title: string;
}

export interface CapturePrompt {
  kind: "capture";
  purpose: "screenshot" | "screencast" | "remote";
  appId: string;
  displays: boolean;
  windows: boolean;
  multiple: boolean;
}

export interface AccessPrompt {
  kind: "access";
  appId: string;
  title: string;
  subtitle: string;
  body: string;
  grant: string;
  deny: string;
  icon: string;
}

export interface PickPrompt {
  kind: "pick";
}

export interface Loupe {
  grid: string[];
  color: string;
}

export type Prompt = ShortcutsPrompt | CapturePrompt | AccessPrompt | PickPrompt;

export interface Desktop {
  dark: boolean;
}

export const prompt = feed<Prompt>("prompt");
export const desktop = feed<Desktop>("desktop");
export const loupe = feed<Loupe>("loupe");
