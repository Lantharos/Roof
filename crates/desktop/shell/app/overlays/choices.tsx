import { createSignal, onKey, tw } from "@lantharos/adler";

import { Spinner } from "../../../../../app/controls/spinner.tsx";

const button = tw("h-[39px] grow items-center justify-center rounded-full border border-transparent bg-button hover:bg-button-hover active:bg-button-pressed");
const focusedButton = tw("h-[39px] grow items-center justify-center rounded-full border border-ink/35 bg-button hover:bg-button-hover active:bg-button-pressed");
const inertButton = tw("h-[39px] grow items-center justify-center rounded-full border border-transparent bg-button opacity-50");
const label = tw("text-sm font-medium text-ink");
const hiddenLabel = tw("text-sm font-medium text-ink opacity-0");

const BACK = new Set(["ISO_Left_Tab", "Up", "Left"]);
const FORWARD = new Set(["Tab", "Down", "Right"]);
const ACTIVATE = new Set(["Return", "KP_Enter", "space"]);

export interface Choice {
  label: string;
  pick: () => void;
}

const never = () => false;

export function Button(props: { choice: Choice; focused: () => boolean; inert?: () => boolean; working?: () => boolean }) {
  const { choice, focused, inert = never, working = never } = props;
  const style = () => (inert() && !working() ? inertButton : focused() ? focusedButton : button);
  return (
    <view style={style} onClick={() => inert() || choice.pick()}>
      <view style={() => (working() ? hiddenLabel : label)}>{choice.label}</view>
      {() => working() && <view class="absolute inset-0 items-center justify-center"><Spinner size={16} /></view>}
    </view>
  );
}

export function navigateChoices(choices: () => Choice[], first: number, cancel: () => void, inert = never) {
  const [focused, setFocused] = createSignal(first);
  const move = (step: number) => setFocused((focused() + step + choices().length) % choices().length);

  onKey((key) => {
    if (inert()) return;
    if (key.key === "Escape") return cancel();
    if (BACK.has(key.key) || (key.key === "Tab" && key.shift)) return move(-1);
    if (FORWARD.has(key.key)) return move(1);
    if (ACTIVATE.has(key.key)) choices()[focused()].pick();
  });

  return (index: number) => () => focused() === index;
}
