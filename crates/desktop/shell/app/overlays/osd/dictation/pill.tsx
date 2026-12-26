import { For, tw } from "@lantharos/adler";

import { palette } from "../../../../../../../app/look/palette.ts";
import { Spinner } from "../../../../../../../app/controls/spinner.tsx";
import { BARS, levels, stage, text } from "./pill-state.ts";

const HEIGHT = 36;
const WAVE = 22;
const BAR = 3;
const GAP = 2.5;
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
        {now === "listening" ? <Waveform /> : <Spinner size={18} />}
        {() => now === "listening" && text() && <view style={caption}>{text()}</view>}
      </view>
    );
  };
}
