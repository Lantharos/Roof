import { after, createSignal, onCleanup, symbol, tw, type Style } from "@lantharos/adler";

import { palette } from "../../../../app/look/palette.ts";
import type { ModelKey } from "./feeds.ts";
import { GAP } from "./geometry.ts";

const LONG_PRESS = 500;
const SYMBOLIC = /-symbolic$/;

const character = tw("items-center justify-center rounded-xl bg-button active:bg-button-pressed text-[20px] font-semibold text-ink");
const functional = tw("items-center justify-center rounded-xl bg-action active:bg-action-pressed text-[15px] font-semibold text-ink");
const latched = tw("items-center justify-center rounded-xl bg-checked active:bg-checked-hover text-[15px] font-semibold text-ink");
const alternate = tw("items-center justify-center rounded-xl bg-button active:bg-button-pressed text-[20px] font-semibold text-ink");

export interface KeyHandlers {
  tap(): void;
  down?(): void;
  up?(): void;
  hold?(): void;
}

interface Press {
  x: number;
  y: number;
  width: number;
  height: number;
  dx: number;
  dy: number;
  held: boolean;
}

function within({ x, y, width, height, dx, dy }: Press): boolean {
  const left = x + dx + GAP / 2;
  const top = y + dy + GAP / 2;
  return left >= 0 && top >= 0 && left < width + GAP && top < height + GAP;
}

export function keyLook(key: ModelKey, isLatched: () => boolean): () => Style {
  const isFunctional = !!key.action || !!key.keyval;
  return () => (isLatched() ? latched : isFunctional ? functional : character);
}

export function Key(props: {
  model: ModelKey;
  unit: () => number;
  look: () => Style;
  icon?: () => string | undefined;
  alternates?: string[];
  chooseInline?: (choices: string[]) => void;
  onAlternate?: (text: string) => void;
  handlers: KeyHandlers;
}) {
  const { model: key, unit, handlers } = props;
  const [held, setHeld] = createSignal(false);
  let cancelHold: (() => void) | null = null;
  let settle: (() => void) | null = null;
  let press: Press | null = null;
  let pressing = false;
  onCleanup(() => release());

  const style = () => ({
    ...props.look(),
    width: (key.width ?? 1) * unit() - GAP,
    height: (key.height ?? 1) * unit() - GAP,
    margin: [GAP / 2, GAP / 2, GAP / 2, (key.leftOffset ?? 0) * unit() + GAP / 2] as [number, number, number, number],
  });

  const release = () => {
    cancelHold?.();
    cancelHold = null;
    const released = press;
    press = null;
    if (released) handlers.up?.();
    return released;
  };

  const settled = () => {
    settle = after(0, () => {
      settle = null;
      pressing = false;
    });
  };

  const drag = {
    start(x: number, y: number, width: number, height: number) {
      settle?.();
      settle = null;
      pressing = true;
      press = { x, y, width, height, dx: 0, dy: 0, held: false };
      handlers.down?.();
      cancelHold = after(LONG_PRESS, () => {
        cancelHold = null;
        if (!handlers.hold && !props.alternates?.length) return;
        press!.held = true;
        handlers.hold?.();
        if (props.alternates?.length) {
          if (props.chooseInline) props.chooseInline(props.alternates);
          else setHeld(true);
        }
      });
    },
    move(dx: number, dy: number) {
      if (press) Object.assign(press, { dx, dy });
    },
    end() {
      const released = release();
      settled();
      if (released && !released.held && within(released)) handlers.tap();
    },
    cancel() {
      release();
      settled();
    },
  };

  const click = () => {
    if (!pressing) handlers.tap();
  };

  const icon = () => props.icon?.() ?? key.iconName;

  return (
    <view style={style} onDrag={drag} onClick={click}>
      {() => {
        const name = icon();
        return name ? (
          <image style={{ width: 22, height: 22 }} src={symbol(name.replace(SYMBOLIC, ""))} fit="contain" tint={palette.ink} />
        ) : (
          key.label ?? key.strings?.[0] ?? ""
        );
      }}
      {() =>
        held() && (
          <popup side="top" grab={false} gap={6} onClose={() => setHeld(false)}>
            <view class="flex-row p-1.5 rounded-2xl glass bg-glass-deep starting:opacity-0 starting:translate-y-2">
              {props.alternates!.map((text) => (
                <view
                  style={{ ...alternate, width: unit() - GAP, height: unit() - GAP, margin: [GAP / 2, GAP / 2, GAP / 2, GAP / 2] }}
                  onClick={() => {
                    setHeld(false);
                    props.onAlternate?.(text);
                  }}
                >
                  <view>{text}</view>
                </view>
              ))}
            </view>
          </popup>
        )
      }
    </view>
  );
}
