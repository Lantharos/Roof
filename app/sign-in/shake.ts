import { after, createSignal, onCleanup } from "@lantharos/adler";

const STEPS: readonly [number, number][] = [[0, -6], [80, 5], [170, -3], [260, 1.5], [340, 0]];

export function shaker() {
  const [offset, setOffset] = createSignal(0);
  let stops: (() => void)[] = [];
  const clear = () => {
    stops.forEach((stop) => stop());
    stops = [];
  };
  onCleanup(clear);
  const shake = () => {
    clear();
    stops = STEPS.map(([at, x]) => after(at, () => setOffset(x)));
  };
  return { offset, shake };
}
