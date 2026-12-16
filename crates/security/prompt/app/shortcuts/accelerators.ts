import type { Key } from "@lantharos/adler";

import { formats, t } from "../../../../../app/i18n/index.ts";

const MODIFIERS: Record<string, string> = {
  ctrl: "ctrl", control: "ctrl", primary: "ctrl", shift: "shift", alt: "alt", mod1: "alt",
  super: "super", mod4: "super", logo: "super", meta: "meta", hyper: "hyper",
};
const TYPING_MODIFIERS = new Set(["shift", "mod2", "lock"]);
const EDITING_LETTERS = new Set(["a", "c", "v", "x", "y", "z"]);
const EDITING_KEYS = new Set(["left", "right", "up", "down", "home", "end", "page_up", "page_down", "prior", "next", "backspace", "delete",
  "insert", "tab", "return", "escape", "space", "f4"]);
const BARE_KEY = /^(f\d{1,2}|kp_.+)$/;
const MODIFIER_KEY = /^(Shift|Control|Alt|Super|Meta|Hyper|ISO_Level3)_[LR]$|^Caps_Lock$/;
const LABEL_ORDER = ["super", "ctrl", "alt", "shift", "meta", "hyper"];
const KEY_NAMES: Record<string, string> = {
  super: "keys-super", ctrl: "keys-ctrl", alt: "keys-alt", shift: "keys-shift", meta: "keys-meta", hyper: "keys-hyper",
  return: "keys-enter", escape: "keys-escape", space: "keys-space", tab: "keys-tab", backspace: "keys-backspace",
  delete: "keys-delete", insert: "keys-insert", home: "keys-home", end: "keys-end", page_up: "keys-page-up", prior: "keys-page-up",
  page_down: "keys-page-down", next: "keys-page-down", print: "keys-print-screen",
};
const HELD: [keyof Key, string][] = [["ctrl", "<Control>"], ["alt", "<Alt>"], ["shift", "<Shift>"], ["logo", "<Super>"]];

interface Parsed {
  modifiers: string[];
  key: string;
}

function parse(accelerator: string): Parsed {
  const modifiers = [...accelerator.matchAll(/<([^>]+)>/g)].map((match) => MODIFIERS[match[1].toLowerCase()] ?? match[1].toLowerCase());
  return { modifiers: [...new Set(modifiers)].sort(), key: accelerator.replace(/<[^>]+>/g, "") };
}

function keyLabel(key: string): string {
  const named = KEY_NAMES[key.toLowerCase()];
  if (named) return t(named);
  return key.length === 1 ? key.toUpperCase() : key;
}

export function canonical(accelerator: string): string {
  const { modifiers, key } = parse(accelerator);
  return [...modifiers, key.toLowerCase()].join("+");
}

export function label(accelerator: string): string {
  const { modifiers, key } = parse(accelerator);
  return [...LABEL_ORDER.filter((modifier) => modifiers.includes(modifier)), key].map(keyLabel).join("+");
}

export function labels(accelerators: string[]): string {
  return new Intl.ListFormat(formats(), { type: "unit", style: "short" }).format(accelerators.map(label));
}

export function claimable(accelerator: string): boolean {
  const { modifiers, key } = parse(accelerator);
  const held = modifiers.filter((modifier) => !TYPING_MODIFIERS.has(modifier));
  const name = key.toLowerCase();
  if (!name) return false;
  if (!held.length) return BARE_KEY.test(name);
  if (held.length === 1 && held[0] === "ctrl" && EDITING_LETTERS.has(name)) return false;
  return !(held.every((modifier) => modifier === "ctrl" || modifier === "alt") && EDITING_KEYS.has(name));
}

export function fromKey(key: Key): string | null {
  const name = key.key.length === 1 ? key.key.toLowerCase() : key.key;
  if (!name || MODIFIER_KEY.test(name)) return null;
  return HELD.filter(([held]) => key[held]).map(([, text]) => text).join("") + name;
}
