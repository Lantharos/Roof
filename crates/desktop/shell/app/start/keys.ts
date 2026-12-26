import { onCleanup, onKey, onScroll, type Key } from "@lantharos/adler";
import { focusing, leaveFocus, moveFocus } from "../../../../../app/focus/focus.ts";
import { cells } from "./apps.ts";
import { setPower } from "./footer.tsx";
import { activateCell } from "./grid.tsx";
import { open } from "./launch.ts";
import { appRows, revealRow, scrollList } from "./list.tsx";
import { choices, choose, columns, listing, pageRows, paletteGrid, paletteMode, sheet } from "./palette/model.ts";
import { COLUMNS, maxScroll } from "./pins/drag.ts";
import { enter, rename } from "./pins/layout.ts";
import { editName } from "./search/edit.ts";
import { menuOpen, openMenu } from "./pins/menu.tsx";
import {
  category, closeStart, folder, folderLine, highlighted, powerOpen, query, renaming, scrolled, searchLine, setHighlighted,
  setQuery, setScrolled, setShowingAll, showingAll,
} from "./state.ts";

const MODIFIER = /^(Shift|Control|Alt|Super|Meta|Hyper|ISO_Level)/;

const pinned = () => !paletteMode() && !query() && !showingAll();
const grid = () => pinned() || paletteGrid();

function back() {
  if (powerOpen()) setPower(false);
  else if (query()) setQuery("");
  else if (folder() !== null) enter(null);
  else if (showingAll()) setShowingAll(false);
  else if (category() !== "all") choose("all");
  else closeStart();
  setHighlighted(-1);
  setScrolled(0);
}

function activate(reveal: boolean) {
  const at = highlighted();
  if (paletteGrid()) {
    const app = sheet()[at];
    if (app) open(app);
  } else if (!pinned()) {
    const entry = appRows(listing())[at];
    if (entry?.kind === "app") open(entry.app);
    else if (entry) {
      if (reveal) entry.item.reveal?.();
      else entry.item.activate();
    }
  } else {
    const target = cells()[highlighted()];
    if (target) activateCell(target);
  }
}

function move(step: number) {
  const length = paletteGrid() ? sheet().length : pinned() ? cells().length : appRows(listing()).length;
  if (!length) return;
  const index = highlighted() < 0 ? 0 : Math.min(length - 1, Math.max(0, highlighted() + step));
  setHighlighted(index);
  if (grid()) {
    const row = Math.floor(index / (pinned() ? COLUMNS : columns()));
    const page = pinned() ? 4 : pageRows();
    setScrolled(Math.max(row - page + 1, Math.min(row, scrolled())));
  } else {
    revealRow(index);
  }
}

function editFolder(key: Key) {
  if (key.key === "Escape") editName(null);
  else if (key.key === "Return" || key.key === "KP_Enter") {
    if (folder()) rename(folder()!, folderLine.text());
    editName(null);
  } else folderLine.key(key);
}

export function listenToStartKeys() {
  onCleanup(leaveFocus);
  let travelled = 0;
  onScroll(delta => {
    if (menuOpen()) return;
    if (!grid()) return scrollList(delta);
    travelled += delta;
    const rows = Math.trunc(travelled / 10);
    if (!rows) return;
    travelled -= rows * 10;
    const max = paletteGrid() ? Math.ceil(sheet().length / columns()) - pageRows() : maxScroll();
    setScrolled(Math.max(0, Math.min(max, scrolled() + rows)));
  });
  onKey(key => {
    if (menuOpen()) return;
    if (renaming()) return editFolder(key);
    const tab = key.key === "Tab" || key.key === "ISO_Left_Tab";
    if (tab && !paletteMode()) {
      if (!focusing() && highlighted() < 0 && !key.shift && key.key === "Tab") return move(1);
      setHighlighted(-1);
      moveFocus(key);
      return;
    }
    if (focusing() && !["Escape", "Up", "Down"].includes(key.key) && moveFocus(key)) return;
    if (MODIFIER.test(key.key)) return;
    leaveFocus();
    if (key.key === "Menu" || (key.shift && key.key === "F10")) return openMenu();
    if (key.key === "Escape") return back();
    if (key.key === "Return" || key.key === "KP_Enter") return activate(key.ctrl);
    if (tab && !query()) {
      const names = choices();
      const at = names.indexOf(category());
      return choose(names[(at + (key.shift ? -1 : 1) + names.length) % names.length]!);
    }
    const stride = paletteGrid() ? columns() : COLUMNS;
    const page = grid() ? stride * (paletteGrid() ? pageRows() : 4) : 5;
    const steps: Record<string, number> = { Up: grid() ? -stride : -1, Down: grid() ? stride : 1, Page_Up: -page, Page_Down: page };
    if (grid() && !key.ctrl && !key.shift) Object.assign(steps, { Left: -1, Right: 1 });
    if (key.key in steps) return move(steps[key.key]!);
    searchLine.key(key);
  });
}
