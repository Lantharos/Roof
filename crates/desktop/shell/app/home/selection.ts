import { createSignal, onModifiers, open, type Drag, type Key } from "@lantharos/adler";
import { post, spawn } from "@lantharos/adler/shell";

import { clipboardFiles, copyFiles, hasFiles } from "../pickers/index.ts";
import { home, screens, type File } from "./state.ts";
import { isEnter } from "../../../../../app/input/keys.ts";

export interface Item extends File {
  x: number;
  y: number;
  width: number;
  height: number;
}

export function selection(output: number, items: () => Item[], renameFile: (file: File) => void) {
  const [selected, select] = createSignal<string[]>([]);
  const [rectangle, setRectangle] = createSignal<{ left: number; top: number; width: number; height: number } | undefined>(undefined);
  let last = "";
  let time = 0;
  let modifiers = { shift: false, ctrl: false };
  onModifiers(next => modifiers = next);

  const clear = () => select([]);
  const chosen = () => items().filter(item => selected().includes(item.uri));
  const launch = () => chosen().forEach(item => open(item.uri));
  function rename() {
    const files = chosen();
    if (files.length === 1 && files[0]!.group === "files") renameFile(files[0]!);
  }
  const files = () => chosen().filter(item => item.group === "files").map(item => item.uri);
  function copy(cut = false) {
    const uris = files();
    if (uris.length) copyFiles(uris, cut);
  }
  const canPaste = () => !!home()?.files?.folder && hasFiles();
  function paste(duplicate = false) {
    const folder = home()?.files?.folder;
    const offered = duplicate ? { uris: files(), cut: false } : clipboardFiles();
    if (folder && offered?.uris.length) post("desktop-transfer", { folder, ...offered, output: screens().length > 1 ? output : undefined });
  }
  const trash = () => {
    const files = chosen().filter(item => item.group === "files");
    if (files.length) spawn("gio", "trash", "--", ...files.map(item => item.uri));
    clear();
  };
  function click(uri: string) {
    const now = Date.now();
    if (modifiers.ctrl) {
      select(selected().includes(uri) ? selected().filter(other => other !== uri) : [...selected(), uri]);
    } else if (modifiers.shift && last) {
      const ids = items().map(item => item.uri);
      const a = ids.indexOf(last);
      const b = ids.indexOf(uri);
      select(ids.slice(Math.max(0, Math.min(a, b)), Math.max(a, b) + 1));
    } else if (last === uri && now - time <= 400) {
      open(uri);
      time = 0;
      return;
    } else select([uri]);
    last = uri;
    time = now;
  }
  function key(event: Key) {
    if (event.key === "Escape") clear();
    if (isEnter(event)) launch();
    if (event.key === "F2") rename();
    if (event.key === "Delete") trash();
    if (event.ctrl && event.key === "c") copy();
    if (event.ctrl && event.key === "x") copy(true);
    if (event.ctrl && event.key === "v") paste();
    if (event.ctrl && event.key === "d") paste(true);
    if (event.ctrl && event.key === "a") select(items().map(item => item.uri));
    const direction: Record<string, [number, number]> = { Left: [-1, 0], Right: [1, 0], Up: [0, -1], Down: [0, 1] };
    const step = direction[event.key];
    if (!step || !items().length) return;
    const from = chosen().find(item => item.uri === last) ?? chosen().at(-1);
    const next = from ? items().filter(item => (item.x - from.x) * step[0] + (item.y - from.y) * step[1] > 0)
      .sort((a, b) => Math.hypot(a.x - from.x, a.y - from.y) - Math.hypot(b.x - from.x, b.y - from.y))[0] : items()[0];
    if (next) {
      select(event.shift ? [...new Set([...selected(), next.uri])] : [next.uri]);
      last = next.uri;
    }
  }

  let startX = 0;
  let startY = 0;
  let previous: string[] = [];
  const drag: Drag = {
    start(x, y) {
      startX = x;
      startY = y;
      previous = modifiers.ctrl ? selected() : [];
    },
    move(dx, dy) {
      const left = Math.min(startX, startX + dx);
      const top = Math.min(startY, startY + dy);
      const width = Math.abs(dx);
      const height = Math.abs(dy);
      setRectangle({ left, top, width, height });
      select([...new Set([...previous, ...items().filter(item =>
        item.x < left + width && item.x + item.width > left && item.y < top + height && item.y + item.height > top,
      ).map(item => item.uri)])]);
    },
    end() { setRectangle(undefined); },
  };
  return { drag, rectangle, click, clear, selected, select, key, launch, trash, rename, paste, canPaste, copy };
}
