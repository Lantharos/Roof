import { createMemo } from "@lantharos/adler";
import { app, toplevels, feed, post } from "@lantharos/adler/shell";

import { language } from "../../../../../app/i18n/index.ts";
import { desktop } from "../feeds.ts";
import { writeSetting } from "../panels/quick/state.ts";
import { annotate } from "./catalog/annotations.ts";
import { buildCatalog, type EmojiGroups, withTone } from "./catalog/catalog.ts";
import type { CharacterTable } from "./catalog/characters.ts";
import { SearchIndex } from "./catalog/search.ts";

export type ClipboardEntry =
  | { id: number; kind: "text"; text: string }
  | { id: number; kind: "image"; width: number; height: number; src: string };

interface Files {
  cut: boolean;
  uris: string[];
}

interface CatalogData {
  groups: EmojiGroups;
  characters: CharacterTable;
  annotations: Parameters<typeof annotate>[1];
}

const history = feed<ClipboardEntry[]>("clipboard-history");
const files = feed<Files>("clipboard-files");
const text = feed<string>("clipboard-text");
const data = feed<CatalogData>("picker-data");
export const tones = ["none", "light", "medium-light", "medium", "medium-dark", "dark"];
export const tone = () => Math.max(0, tones.indexOf(desktop()?.emojiTone ?? "none"));
export const recent = () => desktop()?.emojiRecent ?? [];

let requested = "";
export function emojis() {
  if (requested !== language()) {
    requested = language();
    post("picker", { action: "catalog", language: requested });
  }
  return catalog();
}

const catalog = createMemo(() => {
  const files = data();
  if (!files) return;
  const items = buildCatalog(files.groups, files.characters);
  annotate(items, files.annotations);
  return { items, index: new SearchIndex(items.items) };
});

export function emojiMatches(query: string, limit: number) {
  const results = emojis()?.index.search(query) ?? [];
  return results.slice(0, limit).map((item) => ({ text: withTone(item, tone()), name: item.name }));
}

export const clipboardEntries = () => history() ?? [];
export const clipboardText = () => text() ?? undefined;
export const clipboardFiles = () => files() ?? null;
export const hasFiles = () => !!files()?.uris.length;
export const copyFiles = (uris: string[], cut: boolean) => post("picker", { action: "files", uris, cut });
export const pasteEntry = (entry: ClipboardEntry) => post("picker", { action: "select", id: entry.id, paste: true, terminal: terminal() });
export const copyEntry = (entry: ClipboardEntry) => post("picker", { action: "select", id: entry.id, paste: false, terminal: false });

export const copyText = (text: string) => post("picker", { action: "text", text });
export const insertText = (text: string) => post("picker", { action: "type", text });

function rememberEmoji(text: string) {
  const remembered = [text, ...recent().filter((value) => value !== text)].slice(0, 9);
  writeSetting("/com/lantharos/luft/emoji-recent", JSON.stringify(remembered));
}

export function copyEmoji(text: string) {
  rememberEmoji(text);
  copyText(text);
}

export function insertEmoji(text: string) {
  rememberEmoji(text);
  insertText(text);
}

function terminal() {
  const active = toplevels().find((window) => window.activated);
  return active ? app(active.appId).categories.includes("TerminalEmulator") : false;
}
