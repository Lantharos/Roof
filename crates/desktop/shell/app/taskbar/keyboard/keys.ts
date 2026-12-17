import { controlToplevel, createEffect, feed, onKey, untrack } from "@lantharos/adler";

import type { Edge } from "../frame/model.ts";
import { closePreviews, cardFocus, previewed, setCardFocus } from "../previews/state.ts";
import { layout, primaryOutput } from "../frame/screens.ts";
import { focusedEntry, focusFirst, leaveFocus, moveFocus } from "./focus.ts";

interface FocusRequest {
  count: number;
  backward: boolean;
}

const OPEN_KEYS: Record<Edge, string> = { bottom: "Up", top: "Down", left: "Right", right: "Left" };
const requests = feed<FocusRequest>("focus");

function step(key: string, edge: Edge): number {
  const across = edge === "left" || edge === "right";
  if (key === (across ? "Up" : "Left")) return -1;
  if (key === (across ? "Down" : "Right")) return 1;
  return 0;
}

function onCard(key: string, edge: Edge, index: number) {
  const ids = previewed();
  const moved = step(key, edge);
  if (moved) return setCardFocus(Math.min(ids.length - 1, Math.max(0, index + moved)));
  if (key === "Escape") return closePreviews();
  if (key === "Return" || key === "space") {
    const id = ids[index];
    closePreviews();
    leaveFocus();
    if (id !== undefined) controlToplevel(id, "activate");
  }
}

export function navigateWithKeyboard() {
  createEffect(() => {
    const request = requests();
    const output = untrack(primaryOutput)?.id;
    if (request && output !== undefined) focusFirst(output, request.backward);
  });

  onKey((key) => {
    const current = focusedEntry();
    const edge = layout(current?.output)?.edge;
    if (!current || !edge) return;
    const card = cardFocus();
    if (card !== null) return onCard(key.key, edge, card);
    const tab = key.key === "Tab" || key.key === "ISO_Left_Tab";
    const moved = tab ? (key.shift || key.key === "ISO_Left_Tab" ? -1 : 1) : step(key.key, edge);
    if (moved) return moveFocus(moved);
    if (key.key === OPEN_KEYS[edge] && current.open?.()) return setCardFocus(0);
    if (key.key === "Escape") return leaveFocus();
    if (key.key === "Return" || key.key === "space") {
      leaveFocus();
      current.activate();
    }
  });
}
