import { onKey } from "@lantharos/adler";

import { allRows, cells, results } from "./apps.ts";
import { setPower } from "./footer.tsx";
import { activateCell, COLUMNS } from "./grid.tsx";
import { open } from "./launch.ts";
import { appRows } from "./list.tsx";
import {
  closeStart,
  folder,
  highlighted,
  powerOpen,
  query,
  setFolder,
  setHighlighted,
  setQuery,
  setScrolled,
  setShowingAll,
  showingAll,
} from "./state.ts";

function back() {
  if (powerOpen()) setPower(false);
  else if (query()) setQuery("");
  else if (folder() !== null) setFolder(null);
  else if (showingAll()) setShowingAll(false);
  else closeStart();
  setHighlighted(-1);
  setScrolled(0);
}

function activate() {
  if (query() || showingAll()) {
    const entry = appRows(query() ? results() : allRows())[Math.max(0, highlighted())];
    if (entry?.kind === "app") open(entry.app);
    else if (entry) entry.item.activate();
  } else {
    const target = cells()[highlighted()];
    if (target) activateCell(target);
  }
}

function count(): number {
  if (query()) return appRows(results()).length;
  return showingAll() ? appRows(allRows()).length : cells().length;
}

function move(step: number) {
  const last = count() - 1;
  if (last >= 0) setHighlighted(highlighted() < 0 ? 0 : Math.min(last, Math.max(0, highlighted() + step)));
}

export function listenToStartKeys() {
  onKey((key) => {
    const grid = !query() && !showingAll();
    const steps: Record<string, number> = grid
      ? { Left: -1, Right: 1, Up: -COLUMNS, Down: COLUMNS }
      : { Up: -1, Down: 1 };
    if (key.key === "Escape") return back();
    if (key.key === "Return" || key.key === "KP_Enter") return activate();
    if (key.key in steps) return move(steps[key.key]!);
    if (key.key === "BackSpace") setQuery(query().slice(0, -1));
    else if (key.text && key.text >= " " && !key.ctrl && !key.alt && !key.logo) setQuery(query() + key.text);
    else return;
    setHighlighted(query() ? 0 : -1);
    setScrolled(0);
  });
}
