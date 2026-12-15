import { createSignal, every, onCleanup, type Accessor } from "@lantharos/adler";

const TICK = 1000;

export function countdown(total: number, done: () => void): Accessor<number> {
  const [left, setLeft] = createSignal(total);
  if (total <= 0) return left;
  const started = Date.now();
  const stop = every(TICK, () => {
    const remaining = total - (Date.now() - started) / 1000;
    setLeft(remaining);
    if (remaining > 0) return;
    stop();
    done();
  });
  onCleanup(stop);
  return left;
}
