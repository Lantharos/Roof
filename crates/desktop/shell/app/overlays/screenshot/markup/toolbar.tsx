import { tw, type Style } from "@lantharos/adler";

import { t } from "../../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../../app/palette.ts";
import { Glyph } from "../../../glyph.tsx";
import { bar, group, separator, Tip, Toggle, toggle } from "../panel.tsx";
import { close } from "../state.ts";
import { color, paintWith, save, setTool, SWATCHES, tool, undo, undoable, type Tool } from "./state.ts";

const CLEAR = "#00000000";
const DIMMED = 110 / 255;

const TOOLS: [Tool, string, string][] = [
  ["pen", "screenshot-ui-pen", "screenshot-markup-pen"],
  ["highlighter", "screenshot-ui-highlighter", "screenshot-markup-highlighter"],
  ["eraser", "screenshot-ui-eraser", "screenshot-markup-eraser"],
  ["crop", "screenshot-ui-crop", "screenshot-markup-crop"],
];

const pill = tw("flex items-center justify-center py-2 px-3.5 rounded-full");

function Swatch(props: { swatch: string }) {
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
    <view style={style} onClick={() => color() && paintWith(props.swatch)}>
      <view style={{ ...tw("size-[20px] rounded-full"), background: props.swatch, borderWidth: 1, borderColor: palette["ink-18"] }} />
    </view>
  );
}

function Undo() {
  const style = (): Style => ({ ...pill, background: CLEAR, hover: undoable() ? { background: palette.checked } : {} });
  return (
    <Tip label={t("screenshot-markup-undo")}>
      <view style={style} onClick={undo}>
        {() => <Glyph name="edit-undo" tint={undoable() ? palette.ink : palette["ink-35"]} />}
      </view>
    </Tip>
  );
}

function Save() {
  return (
    <Tip label={t("screenshot-markup-save")}>
      <view style={{ ...pill, margin: [0, 2, 0, 2], background: palette.ink, hover: { background: palette["ink-82"] } }} onClick={save}>
        <Glyph name="object-select" tint={palette.paper} />
      </view>
    </Tip>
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
        {SWATCHES.map((swatch) => (
          <Swatch swatch={swatch} />
        ))}
      </view>
      <view style={separator} />
      <Undo />
      <Save />
      <Tip label={t("screenshot-close")}>
        <view style={toggle(false, "plain")} onClick={close}>
          <Glyph name="window-close" />
        </view>
      </Tip>
    </view>
  );
}
