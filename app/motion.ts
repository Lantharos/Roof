import { after, fluidCloseMs, motion, untrack } from "@lantharos/adler";

export function afterFluid(done: () => void) {
  if (untrack(motion) === "full") return after(fluidCloseMs, done);
  done();
  return () => {};
}
