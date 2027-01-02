import { activateInputProperty, type InputProperty } from "@lantharos/adler/shell";

import type { MenuEntry } from "../../../../../app/menu/entries.ts";

const MODE_KEY = "InputMode";
const graphemes = new Intl.Segmenter(undefined, { granularity: "grapheme" });

export function modeSymbol(properties: InputProperty[]): string | undefined {
  for (const property of properties) {
    if (property.key === MODE_KEY) {
      const count = [...graphemes.segment(property.symbol)].length;
      return count > 0 && count < 3 ? property.symbol : undefined;
    }
    const nested = property.kind === "menu" ? modeSymbol(property.children) : undefined;
    if (nested) return nested;
  }
  return undefined;
}

export function propertyEntries(properties: InputProperty[]): MenuEntry[] {
  return properties.map((property): MenuEntry => {
    const { key, label, checked, sensitive: enabled } = property;
    switch (property.kind) {
      case "separator":
        return "separator";
      case "menu":
        return { label, enabled, children: () => propertyEntries(property.children) };
      case "radio":
        return { label, enabled, checked, run: () => checked || activateInputProperty(key, true) };
      case "toggle":
        return { label, enabled, checked, run: () => activateInputProperty(key, !checked) };
      case "normal":
        return { label, enabled, run: () => activateInputProperty(key, checked) };
    }
  });
}
