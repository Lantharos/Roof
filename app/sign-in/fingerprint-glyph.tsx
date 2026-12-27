import { after, createEffect, createSignal, every, onCleanup, untrack, type Accessor, type Style } from "@lantharos/adler";

import { palette } from "../look/palette.ts";
import { check, ridges } from "./glyph.ts";
import { isRetry } from "./fingerprint.ts";

const BREATH_PERIOD = 3400;
const BREATH_STAGGER = 140;
const FILL_TIME = 300;
const FILL_STAGGER = 90;
const DRAIN_TIME = 240;
const DRAIN_STAGGER = 50;
const COLLAPSE_TIME = 220;
const COLLAPSE_STAGGER = 34;
const CHECK_DELAY = 230;
const CHECK_TIME = 260;
const TINT_TIME = 160;
const TINT_HOLD = 700;
const RETRY_HOLD = 520;
const COLLAPSED = 0.12;
const RETRY_RIDGES = 2;

export const matchShown = FILL_TIME + CHECK_DELAY + CHECK_TIME;

type Lit = { ridges: number; draining: boolean };

/**
 * The fingerprint reader's ridges: they breathe while it listens, light up
 * as a finger is read, turn red when it isn't recognized and fold into a
 * check when it is.
 */
export function FingerprintGlyph(props: { state: Accessor<string>; size: number }) {
  const [lit, setLit] = createSignal<Lit>({ ridges: 0, draining: false });
  const [tinted, setTinted] = createSignal(false);
  const [collapsed, setCollapsed] = createSignal(false);
  const [breathing, setBreathing] = createSignal(false);
  const [inhaled, setInhaled] = createSignal(false);
  const timers: (() => void)[] = [];
  const hold = (milliseconds: number, then: () => void) => timers.push(after(milliseconds, then));
  const cancelHolds = () => timers.splice(0).forEach((cancel) => cancel());
  onCleanup(cancelHolds);

  const drain = () => {
    setLit({ ridges: 0, draining: true });
    setBreathing(true);
  };

  createEffect(() => {
    const state = props.state();
    untrack(() => {
      cancelHolds();
      setCollapsed(false);
      setTinted(false);
      if (isRetry(state)) {
        setBreathing(false);
        setLit({ ridges: RETRY_RIDGES, draining: false });
        hold(RETRY_HOLD, drain);
      } else if (state === "no-match") {
        setBreathing(false);
        setLit({ ridges: ridges.length, draining: false });
        hold(FILL_TIME, () => {
          drain();
          setTinted(true);
          hold(TINT_HOLD, () => setTinted(false));
        });
      } else if (state === "match") {
        setBreathing(false);
        setLit({ ridges: ridges.length, draining: false });
        hold(FILL_TIME, () => setCollapsed(true));
      } else {
        setLit({ ridges: 0, draining: false });
        setBreathing(state === "scanning");
      }
    });
  });

  createEffect(() => {
    if (!breathing()) return setInhaled(false);
    setInhaled(true);
    onCleanup(every(BREATH_PERIOD / 2, () => setInhaled(!inhaled())));
  });

  const glyphOpacity = () => (props.state() === "unavailable" ? 0.25 : props.state() === "preparing" ? 0.59 : 1);
  const ridgeStyle = (index: number): Style => {
    const folded = collapsed();
    const outerFirst = (ridges.length - 1 - index) * COLLAPSE_STAGGER;
    return {
      position: "absolute",
      inset: [0, 0, 0, 0],
      scale: folded ? COLLAPSED : 1,
      opacity: folded ? 0 : 1,
      delay: folded ? outerFirst : 0,
      settle: "smooth",
      settleDuration: COLLAPSE_TIME,
    };
  };
  const base = (index: number, danger: boolean): Style => {
    const breath = breathing() ? (inhaled() ? 1 : 0.6) : 1;
    const shown = tinted() === danger;
    return {
      position: "absolute",
      inset: [0, 0, 0, 0],
      opacity: shown ? (danger ? 0.9 : 0.5) * breath : 0,
      delay: breathing() ? index * BREATH_STAGGER : 0,
      settle: "smooth",
      settleDuration: breathing() ? BREATH_PERIOD / 2 : TINT_TIME,
    };
  };
  const shine = (index: number): Style => {
    const { ridges: count, draining } = lit();
    const on = index < count;
    return {
      position: "absolute",
      inset: [0, 0, 0, 0],
      opacity: on ? 0.95 : 0,
      delay: on ? index * FILL_STAGGER : draining ? (ridges.length - 1 - index) * DRAIN_STAGGER : 0,
      settle: "smooth",
      settleDuration: on ? FILL_TIME : DRAIN_TIME,
    };
  };
  const checkStyle = (): Style => ({
    position: "absolute",
    inset: [0, 0, 0, 0],
    opacity: collapsed() ? 0.95 : 0,
    scale: collapsed() ? 1 : 0.6,
    delay: collapsed() ? CHECK_DELAY : 0,
    settle: "smooth",
    settleDuration: CHECK_TIME,
  });

  return (
    <view style={() => ({ width: props.size, height: props.size, shrink: 0, opacity: glyphOpacity(), settle: "smooth" })}>
      {ridges.map((ridge, index) => (
        <view style={() => ridgeStyle(index)}>
          <image style={() => base(index, false)} src={ridge} fit="contain" tint={palette.ink} />
          <image style={() => base(index, true)} src={ridge} fit="contain" tint={palette["danger-ink"]} />
          <image style={() => shine(index)} src={ridge} fit="contain" tint={palette.ink} />
        </view>
      ))}
      <image style={checkStyle} src={check} fit="contain" tint={palette.ink} />
    </view>
  );
}
