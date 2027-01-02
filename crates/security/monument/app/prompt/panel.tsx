import { createEffect, createMemo, createSignal, inputMode, type Accessor, type Style } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { cycle } from "../../../../../app/input/layouts.ts";
import { height, MARGIN, PADDING } from "../../../../desktop/keyboard/app/geometry.ts";
import { Keyboard, type LocalInput } from "../../../../desktop/keyboard/app/keyboard.tsx";
import { group } from "../../../../desktop/keyboard/app/layout.ts";
import { accessibility } from "../feeds.ts";

export type SignInPanel = ReturnType<typeof signInPanel>;

export function signInPanel(available: Accessor<boolean>) {
  const [input, setInput] = createSignal<LocalInput | null>(null);
  const [dismissed, setDismissed] = createSignal(false);
  const touchTyping = () => inputMode().touch && !inputMode().keyboard;
  const enabled = createMemo(() => available() && (touchTyping() || !!accessibility()?.keyboard));
  const shown = createMemo(() => enabled() && !dismissed() && !!input());
  const reserved = () => (shown() ? height() + MARGIN * 2 : 0);

  createEffect(() => {
    if (!enabled()) setDismissed(false);
  });
  createEffect(() => {
    if (shown()) post("layout", { group: group(), purpose: "normal" });
  });

  return {
    input,
    shown,
    reserved,
    hide: () => setDismissed(true),
    show: () => setDismissed(false),
    bind(actions: Omit<LocalInput, "language">) {
      setInput({ ...actions, language: () => cycle(1, true) });
      return () => setInput(null);
    },
    space: (): Style => ({ position: "absolute", inset: [0, 0, reserved(), 0] }),
  };
}

export function SignInKeyboard(props: { panel: SignInPanel }) {
  const { panel } = props;
  const style = (): Style => ({
    position: "absolute",
    inset: [null, MARGIN, MARGIN, MARGIN],
    height: height(),
    padding: [PADDING, PADDING, PADDING, PADDING],
    radius: 22,
    glass: true,
    settle: "arrive",
    starting: { y: height(), opacity: 0 },
  });

  return () =>
    panel.shown() && (
      <view class="flex-col bg-glass-deep" style={style}>
        <Keyboard hide={panel.hide} local={panel.input()!} />
      </view>
    );
}
