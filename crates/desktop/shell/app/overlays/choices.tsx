import { createSignal, onKey, tw } from "@lantharos/adler";

const button = tw("h-[39px] grow items-center justify-center rounded-full border border-transparent bg-button hover:bg-button-hover active:bg-button-pressed");
const focusedButton = tw("h-[39px] grow items-center justify-center rounded-full border border-ink/35 bg-button hover:bg-button-hover active:bg-button-pressed");

const BACK = new Set(["ISO_Left_Tab", "Up", "Left"]);
const FORWARD = new Set(["Tab", "Down", "Right"]);
const ACTIVATE = new Set(["Return", "KP_Enter", "space"]);

export interface Choice {
  label: string;
  pick: () => void;
}

export function Button(props: { choice: Choice; focused: () => boolean }) {
  return (
    <view style={() => (props.focused() ? focusedButton : button)} onClick={props.choice.pick}>
      <view class="text-sm font-medium text-ink">{props.choice.label}</view>
    </view>
  );
}

export function navigateChoices(choices: () => Choice[], first: number, cancel: () => void) {
  const [focused, setFocused] = createSignal(first);
  const move = (step: number) => setFocused((focused() + step + choices().length) % choices().length);

  onKey((key) => {
    if (key.key === "Escape") return cancel();
    if (BACK.has(key.key) || (key.key === "Tab" && key.shift)) return move(-1);
    if (FORWARD.has(key.key)) return move(1);
    if (ACTIVATE.has(key.key)) choices()[focused()].pick();
  });

  return (index: number) => () => focused() === index;
}
