import { createMemo, createSignal } from "@lantharos/adler";
import { act, controls, type Control } from "../extensions/state.ts";

export type Value = boolean | string | number | null | [string, string[]][] | [number, number];
export type Values = Record<string, Value>;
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
}
export interface Theme { id: string; name: string; user: boolean; settings: Values }
interface Home extends Control {
  prefs: Values;
  themes?: Theme[];
  themeError?: boolean;
  themeSaving?: boolean;
  part: string;
  screens: Screen[];
  files?: { home: string; folder: string | null; entries: File[] };
}

export const home = createMemo(() => controls()?.find(item => item.kind === "home") as Home | undefined);
export const pref = (key: string, initial: Value = "") => home()?.prefs[key] ?? initial;
export const section = createMemo(() => home()?.part);
export const editing = createMemo(() => !!section());
const [target, setTarget] = createSignal<number | undefined>(undefined);
export const screens = () => home()?.screens ?? [];
export const primary = () => screens().find(screen => screen.main) ?? screens()[0];
export const display = () => screens().find(screen => screen.id === target()) ?? primary();

export function change(action: string, value?: unknown) {
  const panel = home();
  if (panel) act(panel.control, action, value);
}
export const apply = (values: Values) => change("set", "desktop/sort" in values && values["desktop/sort"] !== pref("desktop/sort", "name")
  ? { ...values, "desktop/places": "{}" } : values);
export function customise(section: string, output?: number) {
  setTarget(output);
  change("edit", section);
}
