import { createSignal } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

export const BACKSPACE = 0xff08;

const [modifiers, setModifiers] = createSignal<number[]>([]);
export { modifiers };

export function toggleModifier(keyval: number) {
  const held = modifiers();
  setModifiers(held.includes(keyval) ? held.filter((value) => value !== keyval) : [...held, keyval]);
}

export function clearModifiers() {
  if (modifiers().length > 0) setModifiers([]);
}

export function keyDown(keyval: number) {
  post("key", { keyval, pressed: true, modifiers: modifiers() });
}

export function keyUp(keyval: number) {
  post("key", { keyval, pressed: false, modifiers: modifiers() });
}

export function tapKeyval(keyval: number) {
  keyDown(keyval);
  keyUp(keyval);
  clearModifiers();
}

export function type(text: string) {
  if (modifiers().length === 0) {
    post("commit", text);
    return;
  }
  for (const character of text) tapKeyval(keysym(character.codePointAt(0)!));
  clearModifiers();
}

function keysym(codePoint: number): number {
  return codePoint < 0x100 ? codePoint : 0x1000000 + codePoint;
}
