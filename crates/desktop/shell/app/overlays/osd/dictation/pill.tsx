import { createEffect, createSignal, every, For, onCleanup, tw } from "@lantharos/adler";

import { palette } from "../../../../../../../app/palette.ts";
import { BARS, levels, stage, text } from "./pill-state.ts";

const HEIGHT = 36;
const WAVE = 22;
const BAR = 3;
const GAP = 2.5;
const DOTS = 8;
const SPIN_STEP_MS = 100;
const FADE_MS = 167;

const shell = tw("flex items-center justify-center rounded-full glass bg-glass-deep");
const caption = { ...tw("text-[13.5px] text-ink truncate"), maxWidth: 420, opacity: 0.86 };

function Waveform() {
  return (
    <view style={{ height: WAVE, gap: GAP, align: "center" }}>
      <For each={() => levels().map((_, index) => index)} by={(index) => index}>
        {(index) => {
          const edge = Math.min(index() + 1, BARS - index()) / 3;
          return (
            <view
              style={() => ({
                width: BAR,
                height: BAR + (WAVE - BAR) * levels()[index()],
                radius: BAR / 2,
                background: palette.ink,
                opacity: Math.min(1, edge),
                settle: "follow" as const,
              })}
            />
          );
        }}
      </For>
    </view>
  );
}

function Spinner() {
  const [lead, setLead] = createSignal(0);
  createEffect(() => {
    if (stage() !== "processing") return;
    onCleanup(every(SPIN_STEP_MS, () => setLead((step) => (step + 1) % DOTS)));
  });
  const radius = 6.5;
  return (
    <view style={{ width: 18, height: 18, position: "relative" }}>
      {Array.from({ length: DOTS }, (_, dot) => {
        const angle = (dot / DOTS) * Math.PI * 2;
        return (
          <view
            style={() => ({
              position: "absolute",
              inset: [9 - 1.25 - radius * Math.cos(angle), null, null, 9 - 1.25 + radius * Math.sin(angle)],
              width: 2.5,
              height: 2.5,
              radius: 1.25,
              background: palette.ink,
              opacity: 0.25 + 0.75 * Math.max(0, 1 - ((lead() - dot + DOTS) % DOTS) / 4),
            })}
          />
        );
      })}
    </view>
  );
}

export function DictationPill() {
  return () => {
    const now = stage();
    if (now === "hidden") return null;
    return (
      <view
        style={{
          ...shell,
          height: HEIGHT,
          minWidth: HEIGHT,
          padding: now === "listening" ? [0, 14, 0, 14] : [0, 9, 0, 9],
          gap: 10,
          settle: "snappy",
          starting: { opacity: 0, scale: 0.9 },
          settleDuration: FADE_MS,
        }}
      >
        {now === "listening" ? <Waveform /> : <Spinner />}
        {() => now === "listening" && text() && <view style={caption}>{text()}</view>}
      </view>
    );
  };
}
