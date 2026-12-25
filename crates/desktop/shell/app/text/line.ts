import { batch, createSignal, type Key } from "@lantharos/adler";

import { clipboardText, copyText } from "../pickers/index.ts";

export interface LineOptions {
  maxLength?: number;
  changed?: (text: string) => void;
}

const inWord = /[\p{L}\p{M}\p{N}_]/u;

function wordEdge(characters: string[], from: number, step: 1 | -1) {
  let at = from;
  const next = () => characters[step > 0 ? at : at - 1];
  while (next() !== undefined && !inWord.test(next()!)) at += step;
  while (next() !== undefined && inWord.test(next()!)) at += step;
  return at;
}

export function textLine({ maxLength = Infinity, changed }: LineOptions = {}) {
  const [text, setText] = createSignal("");
  const [caret, setCaret] = createSignal(0);
  const [anchor, setAnchor] = createSignal(0);
  const characters = () => [...text()];
  const range = (): [number, number] => [Math.min(caret(), anchor()), Math.max(caret(), anchor())];

  function select(from: number, to: number) {
    const end = characters().length;
    const within = (at: number) => Math.max(0, Math.min(end, at));
    batch(() => {
      setAnchor(within(from));
      setCaret(within(to));
    });
  }

  function set(value: string, selected = false) {
    const end = [...value].length;
    batch(() => {
      setText(value);
      setAnchor(selected ? 0 : end);
      setCaret(end);
    });
  }

  function replace(from: number, to: number, inserted: string) {
    const value = characters();
    const room = maxLength - value.length + to - from;
    const added = [...inserted].slice(0, Math.max(0, room));
    if (from === to && !added.length) return;
    value.splice(from, to - from, ...added);
    batch(() => {
      setText(value.join(""));
      select(from + added.length, from + added.length);
      changed?.(text());
    });
  }

  const selecting = () => caret() !== anchor();
  const selectAll = () => select(0, characters().length);
  const pasted = () => clipboardText()?.replace(/[\r\n\t]+/g, " ") ?? "";
  const copy = () => {
    if (selecting()) copyText(characters().slice(...range()).join(""));
  };
  const cut = () => {
    copy();
    replace(...range(), "");
  };
  const paste = () => {
    if (pasted()) replace(...range(), pasted());
  };
  const shortcuts: Record<string, () => void> = { a: selectAll, c: copy, v: paste, x: cut };

  function key(event: Key): boolean {
    if (event.alt || event.logo) return false;
    const [from, to] = range();
    const beside = (step: 1 | -1) => (event.ctrl ? wordEdge(characters(), caret(), step) : caret() + step);
    const move = (at: number) => select(event.shift ? anchor() : at, at);
    const collapse = selecting() && !event.shift && !event.ctrl;
    const shortcut = event.ctrl && shortcuts[event.key.toLowerCase()];
    if (shortcut) shortcut();
    else if (event.key === "Left") move(collapse ? from : beside(-1));
    else if (event.key === "Right") move(collapse ? to : beside(1));
    else if (event.key === "Home") move(0);
    else if (event.key === "End") move(characters().length);
    else if (event.key === "BackSpace") replace(selecting() ? from : Math.max(0, beside(-1)), to, "");
    else if (event.key === "Delete") replace(from, selecting() ? to : Math.min(characters().length, beside(1)), "");
    else if (!event.ctrl && event.text && event.text >= " ") replace(from, to, event.text);
    else return false;
    return true;
  }

  return { text, caret, anchor, set, select, selecting, selectAll, pasted, copy, cut, paste, key };
}

export type TextLine = ReturnType<typeof textLine>;
