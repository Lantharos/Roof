import { createMemo, symbol, tw } from "@lantharos/adler";

import { accent } from "../look/accent.ts";
import { palette } from "../look/palette.ts";

export interface Notice {
  serial: number;
  icon: string;
  label?: string;
  level?: number;
  max?: number;
  levels?: Record<string, number>;
}

export const HIDE_MS = 1500;
export const FADE_MS = 200;
/** How far above the taskbar, or the edge, what shows for a moment sits. */
export const OSD_GAP = 12;
const LEVEL_MS = 83;
const BAR = 180;
const ICON = 20;

const pill = tw("flex items-center gap-3 pl-4 pr-[18px] py-2.5 rounded-full glass bg-glass-deep");
const caption = tw("text-[13px] text-ink");
const rail = tw("relative h-1.5 rounded-full bg-fill-16 overflow-hidden");
const round = tw("rounded-full");

export const levelOf = (notice: Notice, output: string) => (notice.levels ? notice.levels[output] : notice.level);

export const shownOn = (notice: Notice, output: string) => !notice.levels || output in notice.levels;

function Level(props: { level: () => number; max: () => number }) {
  const width = (value: number) => (BAR * Math.min(value, props.max())) / props.max();
  const normal = () => width(Math.min(props.level(), 1));
  const over = () => Math.max(0, width(props.level()) - width(1));
  const ease = { settle: "smooth" as const, settleDuration: LEVEL_MS };
  return (
    <view style={{ ...rail, width: BAR }}>
      <view style={() => ({ position: "absolute", inset: [0, null, 0, 0], width: normal(), ...round, background: accent.primary, ...ease })} />
      {() =>
        props.max() > 1 && (
          <view style={{ position: "absolute", inset: [0, null, 0, width(1)], width: 2, background: palette["fill-38"] }} />
        )
      }
      <view style={() => ({ position: "absolute", inset: [0, null, 0, width(1) + 2], width: over(), ...round, background: palette.danger, ...ease })} />
    </view>
  );
}

export function Osd(props: { notice: () => Notice; level: () => number | undefined; shown: () => boolean }) {
  const style = () => ({ ...pill, opacity: props.shown() ? 1 : 0, settle: "smooth" as const, settleDuration: FADE_MS, starting: { opacity: 0 } });
  const hasLabel = createMemo(() => props.notice().label !== undefined);
  const hasLevel = createMemo(() => props.level() !== undefined);
  const hasDetails = createMemo(() => hasLabel() || hasLevel());
  return (
    <view style={style}>
      <image style={{ width: ICON, height: ICON, shrink: 0 }} src={() => symbol(props.notice().icon)} fit="contain" tint={palette.ink} />
      {() =>
        hasDetails() && (
          <view class="flex-col justify-center gap-1.5">
            {() => hasLabel() && <view style={caption}>{() => props.notice().label}</view>}
            {() => hasLevel() && <Level level={() => props.level() ?? 0} max={() => props.notice().max ?? 1} />}
          </view>
        )
      }
    </view>
  );
}
