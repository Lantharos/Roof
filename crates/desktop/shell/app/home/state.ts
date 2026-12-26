import { createMemo } from "@lantharos/adler";
import { act, controls, type Control } from "../extensions/state.ts";

type Value = boolean | string;
type Values = Record<string, Value>;
export interface Screen {
  x: number;
  y: number;
  id: number;
  main: boolean;
  name: string;
  width: number;
  height: number;
  work: { x: number; y: number; width: number; height: number };
}
export interface File {
  uri: string;
  name: string;
  group: string;
  modified: number;
  kind: string;
  symbols?: string[];
  thumbnail?: string | null;
}
interface Home extends Control {
  prefs: Values;
  screens: Screen[];
  files?: { home: string; folder: string | null; entries: File[] };
}

export const home = createMemo(() => controls()?.find(item => item.kind === "home") as Home | undefined);
export const pref = (key: string, initial: Value = "") => home()?.prefs[key] ?? initial;
export const screens = () => home()?.screens ?? [];

export function apply(values: Values) {
  const panel = home();
  if (panel) act(panel.control, "set", values);
}
