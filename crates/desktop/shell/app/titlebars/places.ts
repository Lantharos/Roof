import { controlToplevel, type Direction, type Toplevel } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { adjacentDesktop } from "../windows/workspaces.ts";

const DISPLAY_MOVES: [Direction, string][] = [
  ["up", "title-bar-menu-monitor-up"],
  ["down", "title-bar-menu-monitor-down"],
  ["left", "title-bar-menu-monitor-left"],
  ["right", "title-bar-menu-monitor-right"],
];

function workspaceEntries(window: Toplevel): MenuEntry[] {
  if (window.fullscreen || (!window.sticky && window.workspace === null)) return [];
  const sticky = {
    label: t("title-bar-menu-always-on-visible-workspace"),
    checked: window.sticky,
    run: () => controlToplevel(window.id, window.sticky ? "notSticky" : "sticky"),
  };
  if (window.sticky || window.workspace === null) return [sticky];
  const index = window.workspace;
  const moves: [number | null, string][] = [
    [adjacentDesktop(index, -1), "title-bar-menu-workspace-left"],
    [adjacentDesktop(index, 1), "title-bar-menu-workspace-right"],
  ];
  return [
    sticky,
    ...moves
      .filter((move): move is [number, string] => move[0] !== null)
      .map(([target, label]) => ({ label: t(label), run: () => controlToplevel(window.id, `workspace:${target}`) })),
  ];
}

function displayEntries(window: Toplevel): MenuEntry[] {
  const moves = DISPLAY_MOVES.filter(([direction]) => window.displays.includes(direction));
  if (moves.length === 0) return [];
  return ["separator", ...moves.map(([direction, label]) => ({ label: t(label), run: () => controlToplevel(window.id, `display:${direction}`) }))];
}

export function placeEntries(window: Toplevel): MenuEntry[] {
  return [...workspaceEntries(window), ...displayEntries(window)];
}
