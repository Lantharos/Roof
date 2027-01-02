import { boardShown, setBoard, trackBoard } from "../../windows/board.ts";
import { onSwipe, settleWorkspaces, slideWorkspaces, workspaces } from "@lantharos/adler/shell";

import { panStrip } from "../../windows/tiling.ts";
import { desktop, locked } from "../../feeds.ts";
import { followTaskView, opened, progress, settleTaskView } from "./state.ts";

const FLING = 0.4;
const PROJECTION_SECONDS = 0.332;

function destination(start: number, position: number, velocity: number, last: number) {
  let target = Math.round(position + velocity * PROJECTION_SECONDS);
  if (target === start && Math.abs(velocity) >= FLING) target += Math.sign(velocity);
  return Math.max(0, Math.min(last, target));
}

export function followSwipes() {
  let direction = 1;
  let start = 0;
  let active = false;
  const slide: Parameters<typeof onSwipe>[2] = (phase, distance, velocity) => {
    if (phase === "begin") {
      active = !locked() && !opened();
      start = workspaces().active;
      direction = desktop()?.naturalScroll === false ? 1 : -1;
      return;
    }
    if (!active) return;
    const position = start + distance * direction;
    if (phase === "update" && !locked()) return slideWorkspaces(position);
    active = false;
    const last = workspaces().count - 1;
    if (phase === "cancel" || locked()) return settleWorkspaces(Math.min(start, last), 0);
    const speed = velocity * direction;
    settleWorkspaces(destination(start, position, speed, last), position < 0 || position > last ? 0 : speed);
  };
  onSwipe(3, "horizontal", (phase, distance, velocity) => {
    if (!opened() && panStrip(phase, distance, velocity)) return;
    slide(phase, distance, velocity);
  });
  onSwipe(4, "horizontal", (phase, distance, velocity) => {
    if (desktop()?.tiling.mode === "scrolling") slide(phase, distance, velocity);
  });
  let boardStart = 0;
  let vertical: "board" | "tasks" | undefined;
  onSwipe(4, "vertical", (phase, distance, velocity) => {
    if (phase === "begin") {
      active = !locked();
      start = progress();
      boardStart = Number(boardShown());
      vertical = opened() || !desktop()?.board ? "tasks" : undefined;
      direction = desktop()?.board || desktop()?.naturalScroll === false ? 1 : -1;
      return;
    }
    if (!active) return;
    if (!vertical && distance !== 0) vertical = boardShown() || distance < 0 ? "board" : "tasks";
    if (vertical === "board") {
      const position = Math.max(0, Math.min(1, boardStart - distance));
      if (phase === "update" && !locked()) return trackBoard(position);
      active = false;
      const target = phase === "cancel" || locked() ? boardStart : destination(boardStart, position, -velocity, 1);
      setBoard(target === 1);
      return;
    }
    const position = Math.max(0, Math.min(1, start + distance * direction));
    if (phase === "update" && !locked()) {
      if (position > 0 || opened()) followTaskView(position);
      return;
    }
    active = false;
    const target = phase === "cancel" ? start : destination(start, position, velocity * direction, 1);
    settleTaskView(!locked() && target === 1);
  });
}
