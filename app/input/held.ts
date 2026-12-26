import type { Modifiers } from "@lantharos/adler";

const NAMES: Record<string, keyof Modifiers> = {
  shift: "shift",
  control: "ctrl",
  primary: "ctrl",
  ctrl: "ctrl",
  alt: "alt",
  super: "logo",
  meta: "logo",
};

export function modifiersOf(accelerator: string): Modifiers {
  const mask: Modifiers = { shift: false, ctrl: false, alt: false, logo: false };
  for (const [, name] of accelerator.matchAll(/<(\w+)>/g)) {
    const modifier = NAMES[name!.toLowerCase()];
    if (modifier) mask[modifier] = true;
  }
  return mask;
}

export function holdsAny(mask: Modifiers, held: Modifiers): boolean {
  return (Object.keys(mask) as (keyof Modifiers)[]).some((modifier) => mask[modifier] && held[modifier]);
}

export function hasModifiers(mask: Modifiers): boolean {
  return Object.values(mask).some(Boolean);
}
