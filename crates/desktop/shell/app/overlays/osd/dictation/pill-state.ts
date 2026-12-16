import { createSignal } from "@lantharos/adler";

export const BARS = 11;
const FLOOR_RISE = 0.004;
const PEAK_FALL = 0.008;
const NOISE_MARGIN = 0.04;
const LEAST_SPAN = 0.18;
const LOUDNESS_CURVE = 0.8;
const TAIL = 64;

export type Stage = "hidden" | "listening" | "processing";

const silent = () => Array.from({ length: BARS }, () => 0);
const [stage, setStage] = createSignal<Stage>("hidden");
const [levels, setLevels] = createSignal<number[]>(silent());
const [text, setText] = createSignal("");
let floor = 1;
let peak = 0;

const clampUnit = (value: number) => Math.min(1, Math.max(0, value));

export { levels, stage, text };

export const pill = {
  listen() {
    floor = 1;
    peak = 0;
    setLevels(silent());
    setText("");
    setStage("listening");
  },
  level(level: number) {
    floor = Math.min(level, floor + FLOOR_RISE);
    peak = Math.max(level, peak - PEAK_FALL);
    const span = Math.max(peak - floor, LEAST_SPAN);
    const loudness = clampUnit((level - floor - NOISE_MARGIN) / span) ** LOUDNESS_CURVE;
    setLevels((shown) => [...shown.slice(1), loudness]);
  },
  heard(heard: string) {
    setText(heard.length > TAIL ? `…${heard.slice(-TAIL)}` : heard);
  },
  processing() {
    setStage("processing");
  },
  hide() {
    setStage("hidden");
  },
};
