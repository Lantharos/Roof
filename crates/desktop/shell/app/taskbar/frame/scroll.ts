import { stepWorkspace } from "@lantharos/adler/shell";

const DETENT = 15;
const RESET_MS = 180;
const SPACING_MS = 160;

let accumulated = 0;
let lastScroll = 0;
let lastStep = 0;

export function scrollWorkspaces(delta: number) {
  const now = Date.now();
  if (now - lastScroll > RESET_MS) accumulated = 0;
  lastScroll = now;
  accumulated += delta / DETENT;
  if (Math.abs(accumulated) < 1 || now - lastStep < SPACING_MS) return;
  stepWorkspace(Math.sign(accumulated));
  accumulated = 0;
  lastStep = now;
}
