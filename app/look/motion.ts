import { after, fluidCloseMs, motion, untrack } from "@lantharos/adler";

export function afterFluid(done: () => void, ms = fluidCloseMs) {
  if (untrack(motion) === "full") return after(ms, done);
  done();
  return () => {};
}
