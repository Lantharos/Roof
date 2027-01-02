import { createSignal, tw, type Child, type Key, type Style } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { accent } from "../../../../../../app/look/accent.ts";
import { Details } from "./details.tsx";
import type { Alert, Button, Role } from "./feeds.ts";
import { alertField } from "./field.tsx";

const STACKED_FROM = 4;
const BACK = new Set(["ISO_Left_Tab", "Up", "Left"]);
const FORWARD = new Set(["Tab", "Down", "Right"]);
const LEAVES_FIELD = new Set(["Tab", "ISO_Left_Tab", "Up", "Down"]);

const rows = { stacked: tw("flex-col gap-3"), side: tw("flex gap-3") };
const shape = tw("h-[39px] items-center justify-center rounded-full border border-transparent");
const ring = tw("border-ink/40");
const looks: Record<Role, Style> = {
  normal: { ...shape, ...tw("bg-button hover:bg-button-hover active:bg-button-pressed") },
  cancel: { ...shape, ...tw("bg-button hover:bg-button-hover active:bg-button-pressed") },
  default: { ...shape, background: accent.button, hover: { background: accent.buttonHover }, pressed: { background: accent.buttonPressed } },
  destructive: { ...shape, ...tw("bg-danger-wash hover:bg-danger-wash-hover active:bg-danger-wash-hover") },
};
const labels: Record<Role, Style> = {
  normal: tw("text-sm font-medium text-ink"),
  cancel: tw("text-sm font-medium text-ink"),
  default: { ...tw("text-sm font-semibold"), color: accent.onButton },
  destructive: tw("text-sm font-medium text-danger-ink"),
};

export function answer(alert: Alert, index: number | null, field = "") {
  post("alertAnswer", { id: alert.id, index, field });
}

export interface AlertViewProps {
  alert: Pick<Alert, "title" | "message" | "field" | "details" | "buttons">;
  answer: (index: number | null, field: string) => void;
  header?: Child;
  take: (handler: (key: Key) => void) => void;
  style: Style | (() => Style);
}

export function AlertView(props: AlertViewProps) {
  const { alert } = props;
  const roles = alert.buttons.map((button) => button.role);
  const cancelIndex = roles.indexOf("cancel");
  const defaultIndex = roles.indexOf("default");
  const field = alert.field && alertField(alert.field.text, alert.field.placeholder);
  const [focused, setFocused] = createSignal(field ? -1 : Math.max(defaultIndex, 0));
  const [keyboard, setKeyboard] = createSignal(false);
  const choose = (index: number | null) => props.answer(index, field?.text() ?? "");
  const first = field ? -1 : 0;
  const stops = roles.length - first;
  const move = (step: number) => {
    setKeyboard(true);
    setFocused(((focused() - first + step + stops) % stops) + first);
  };

  props.take((key) => {
    if (key.key === "Escape") return cancelIndex >= 0 ? choose(cancelIndex) : choose(null);
    if (key.key === "Return" || key.key === "KP_Enter") {
      if (focused() >= 0) return choose(focused());
      if (defaultIndex >= 0) choose(defaultIndex);
      return;
    }
    if (key.key === "space" && focused() >= 0) return choose(focused());
    if (focused() < 0 && !LEAVES_FIELD.has(key.key)) return field?.type(key);
    if (BACK.has(key.key) || (key.key === "Tab" && key.shift)) return move(-1);
    if (FORWARD.has(key.key)) return move(1);
  });

  const button = (button: Button, index: number) => (
    <view
      style={() => ({ ...looks[button.role], ...(keyboard() && focused() === index ? ring : {}), ...(stacked ? {} : { width: 0, grow: 1 }) })}
      onClick={() => choose(index)}
    >
      <view style={labels[button.role]}>{button.label}</view>
    </view>
  );
  const stacked = roles.length >= STACKED_FROM;

  return (
    <view style={props.style}>
      <view class="flex-col gap-2">
        {props.header}
        {alert.title && <view class="text-[19px] font-semibold text-ink">{alert.title}</view>}
        {alert.message && <view class="text-sm text-muted">{alert.message}</view>}
        {field && <view class="mt-1 flex-col">{field.node(() => focused() < 0, () => setFocused(-1))}</view>}
        {alert.details !== null && <Details text={alert.details} />}
      </view>
      <view style={stacked ? rows.stacked : rows.side}>{alert.buttons.map(button)}</view>
    </view>
  );
}
