import { tw, type Style } from "@lantharos/adler";

import { t } from "../../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../../app/look/palette.ts";
import { Glyph } from "../../../glyph.tsx";
import { bar, Close, group, separator, Toggle, Tool } from "../panel.tsx";
import { color, paintWith, save, setTool, tool, undo, undoable, type Tool as Kind } from "./state.ts";

const CLEAR = "#00000000";
const DIMMED = 110 / 255;

const TOOLS: [Kind, string, string][] = [
  ["pen", "screenshot-ui-pen", "screenshot-markup-pen"],
  ["highlighter", "screenshot-ui-highlighter", "screenshot-markup-highlighter"],
  ["eraser", "screenshot-ui-eraser", "screenshot-markup-eraser"],
  ["crop", "screenshot-ui-crop", "screenshot-markup-crop"],
];

const COLORS: Record<string, string> = {
  "#e62e33": "screenshot-markup-red",
  "#ffd60a": "screenshot-markup-yellow",
  "#33bf59": "screenshot-markup-green",
  "#3d7afa": "screenshot-markup-blue",
  "#1a1a1f": "screenshot-markup-black",
  "#ffffff": "screenshot-markup-white",
};

const pill = tw("flex items-center justify-center py-2 px-3.5 rounded-full");

function Swatch(props: { swatch: string; label: string }) {
  const style = (): Style => {
    const painting = color();
    const checked = painting === props.swatch;
    return {
      ...tw("p-1 rounded-full"),
      background: checked ? palette.checked : CLEAR,
      hover: painting ? { background: checked ? palette.checked : palette.action } : {},
      opacity: painting ? 1 : DIMMED,
    };
  };
  return (
    <view style={style} accessibility={() => ({ role: "button", label: props.label, checked: color() === props.swatch, disabled: !color() })} onClick={() => color() && paintWith(props.swatch)}>
      <view style={{ ...tw("size-[20px] rounded-full"), background: props.swatch, borderWidth: 1, borderColor: palette["ink-18"] }} />
    </view>
  );
}

function Undo() {
  const style = (): Style => ({ ...pill, background: CLEAR, hover: undoable() ? { background: palette.checked } : {} });
  return (
    <Tool label={t("screenshot-markup-undo")} style={style} press={undo}>
      {() => <Glyph name="edit-undo" tint={undoable() ? palette.ink : palette["ink-35"]} />}
    </Tool>
  );
}

const saveButton: Style = { ...pill, margin: [0, 2, 0, 2], background: palette.ink, hover: { background: palette["ink-82"] } };

function Save() {
  return (
    <Tool label={t("screenshot-markup-save")} style={saveButton} press={save}>
      <Glyph name="object-select" tint={palette.paper} />
    </Tool>
  );
}

export function Toolbar(props: { measured: (width: number, height: number) => void }) {
  return (
    <view style={bar} onLayout={props.measured}>
      <view style={group}>
        {TOOLS.map(([kind, icon, label]) => (
          <Toggle icon={icon} label={t(label)} checked={() => tool() === kind} set={() => setTool(kind)} plate="type" />
        ))}
      </view>
      <view style={separator} />
      <view class="flex items-center gap-0.5 px-0.5">
        {Object.entries(COLORS).map(([swatch, label]) => (
          <Swatch swatch={swatch} label={t(label)} />
        ))}
      </view>
      <view style={separator} />
      <Undo />
      <Save />
      <Close />
    </view>
  );
}
