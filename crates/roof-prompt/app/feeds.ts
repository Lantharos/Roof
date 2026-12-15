import { feed } from "@lantharos/adler";

export interface ShortcutsPrompt {
  kind: "shortcuts";
  appId: string;
  title: string;
}

export interface CapturePrompt {
  kind: "capture";
  screenshot: boolean;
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

export type Prompt = ShortcutsPrompt | CapturePrompt | AccessPrompt;

export interface Desktop {
  dark: boolean;
}

export const prompt = feed<Prompt>("prompt");
export const desktop = feed<Desktop>("desktop");
