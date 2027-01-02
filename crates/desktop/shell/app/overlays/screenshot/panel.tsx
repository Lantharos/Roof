import { tw, type Child, type Style } from "@lantharos/adler";

import { locked } from "../../feeds.ts";
import { tooltip } from "../../../../../../app/focus/tooltip.tsx";
import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import { Glyph } from "../../glyph.tsx";
import { capture, cast, close, draw, mode, pointer, setCast, setDraw, setMode, setPointer, type Mode } from "./state.ts";

const RECORD = "#e01b24";

export const bar = tw("flex items-center gap-2 p-2 rounded-full glass bg-glass-deep");
export const group = tw("flex items-center gap-[3px] p-[3px] rounded-full bg-fill-10");
export const separator = tw("w-px h-6 bg-fill-15");

const CLEAR = "#00000000";

export const toggle = (checked: boolean, plate: "type" | "plain"): Style => {
  const lit = palette[plate === "type" ? "fill-18" : "checked"];
  return { ...tw("flex items-center justify-center px-3 py-1.5 rounded-full"), background: checked ? lit : CLEAR, hover: { background: lit } };
};

interface ToolProps {
  label: string;
  style: Style | (() => Style);
  checked?: () => boolean;
  press: () => void;
  children: Child;
}

export function Tool(props: ToolProps) {
  const tip = tooltip(() => props.label);
  return (
    <view class="items-center" onHover={tip.hover}>
      <view style={props.style} accessibility={() => ({ role: "button", label: props.label, checked: props.checked?.() })} onClick={props.press}>
        {props.children}
      </view>
      {tip.view}
    </view>
  );
}

export function Toggle(props: { icon: string; label: string; checked: () => boolean; set: () => void; plate: "type" | "plain" }) {
  return (
    <Tool label={props.label} style={() => toggle(props.checked(), props.plate)} checked={props.checked} press={props.set}>
      <Glyph name={props.icon} />
    </Tool>
  );
}

const TYPES: [Mode, string, string][] = [
  ["area", "screenshot-ui-area", "screenshot-area"],
  ["screen", "screenshot-ui-display", "screenshot-screen"],
  ["window", "screenshot-ui-window", "screenshot-window"],
];

const shutter = tw("group px-1");

function Shutter() {
  const ring: Style = { ...tw("size-[26px] rounded-full border-2 border-ink p-0.5"), round: true };
  const dot = (): Style => ({ ...tw("w-full h-full rounded-full"), round: true, background: cast() ? RECORD : palette.ink, groupHover: { opacity: 0.85 } });
  return (
    <Tool label={t("screenshot-capture")} style={shutter} press={capture}>
      <view style={ring}>
        <view style={dot} />
      </view>
    </Tool>
  );
}

export function Close() {
  return (
    <Tool label={t("screenshot-close")} style={toggle(false, "plain")} press={close}>
      <Glyph name="window-close" />
    </Tool>
  );
}

export function Panel(props: { measured: (width: number, height: number) => void }) {
  return (
    <view style={bar} onLayout={props.measured}>
      <view style={group}>
        {TYPES.filter(([type]) => type !== "window" || !locked()).map(([type, icon, label]) => (
          <view style={() => ({ opacity: type === "window" && cast() ? 0.4 : 1 })}>
            <Toggle icon={icon} label={t(label)} checked={() => mode() === type} set={() => setMode(type)} plate="type" />
          </view>
        ))}
      </view>
      <view style={separator} />
      {!locked() && (
        <view style={group}>
          <Toggle icon="camera-photo" label={t("screenshot-shoot")} checked={() => !cast()} set={() => setCast(false)} plate="type" />
          <Toggle icon="camera-web" label={t("screenshot-record")} checked={cast} set={() => setCast(true)} plate="type" />
        </view>
      )}
      <Toggle icon="screenshot-ui-show-pointer" label={t("screenshot-show-pointer")} checked={pointer} set={() => setPointer(!pointer())} plate="plain" />
      {() => !cast() && <Toggle icon="screenshot-ui-pen" label={t("screenshot-draw")} checked={draw} set={() => setDraw(!draw())} plate="plain" />}
      <view style={separator} />
      <Shutter />
      <Close />
    </view>
  );
}
