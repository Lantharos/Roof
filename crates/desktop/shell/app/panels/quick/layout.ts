import { spawn } from "@lantharos/adler";

import { desktop } from "../../feeds.ts";
import { writeSetting } from "./state.ts";

const ORDER = "/com/lantharos/kestrel/quick-tile-order";
const REMOVED = "/com/lantharos/kestrel/quick-tiles-removed";

const list = (ids: string[]) => `[${ids.map((id) => `'${id}'`).join(", ")}]`;

export function ordered(defaults: string[]): string[] {
  const stored = (desktop()?.tileOrder ?? []).filter((id) => defaults.includes(id));
  return [...stored, ...defaults.filter((id) => !stored.includes(id))];
}

export const removed = () => new Set(desktop()?.tilesRemoved ?? []);

export function saveOrder(ids: string[]) {
  writeSetting(ORDER, list(ids));
}

export function removeTile(id: string) {
  writeSetting(REMOVED, list([...removed(), id]));
}

export function restoreTile(id: string) {
  writeSetting(REMOVED, list([...removed()].filter((other) => other !== id)));
}

export function resetTiles() {
  spawn("dconf", "reset", ORDER);
  spawn("dconf", "reset", REMOVED);
}
