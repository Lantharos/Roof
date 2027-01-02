import { createMemo, For, type Style } from "@lantharos/adler";
import { type Output, type Toplevel } from "@lantharos/adler/shell";

import { accent } from "../../../../../../app/look/accent.ts";
import { Glyph } from "../../glyph.tsx";
import { arrange } from "./grid.ts";
import { Shot } from "./shot.tsx";
import { chosenWindow, screenOutput, setChosenWindow, setScreenOutput, shotsOfWindows, shownWindows } from "./state.ts";

const WHITE = "#ffffff";
const CLEAR = "#00000000";
const MARGIN = 100;
const PANEL_ROOM = 200;
const WINDOW_BORDER = 6;
const WINDOW_RADIUS = 18;
const CHECK = 48;

export function ScreenChooser(props: { output: () => Output }) {
  const style = (): Style => {
    const checked = screenOutput() === props.output().id;
    return {
      position: "absolute",
      inset: [0, 0, 0, 0],
      background: checked ? CLEAR : "#00000080",
      borderWidth: checked ? 2 : 0,
      borderColor: WHITE,
      hover: { background: checked ? CLEAR : "#0000004d" },
      pressed: { background: checked ? CLEAR : "#000000b3" },
    };
  };
  return <view style={style} onClick={() => setScreenOutput(props.output().id)} />;
}

function WindowCard(props: { window: () => Toplevel; place: () => { x: number; y: number; width: number; height: number } }) {
  const checked = () => chosenWindow() === props.window().id;
  const frame = (): Style => {
    const { x, y, width, height } = props.place();
    return {
      position: "absolute",
      inset: [y - WINDOW_BORDER, null, null, x - WINDOW_BORDER],
      width: width + 2 * WINDOW_BORDER,
      height: height + 2 * WINDOW_BORDER,
      radius: WINDOW_RADIUS,
      borderWidth: WINDOW_BORDER,
      borderColor: checked() ? accent.primary : CLEAR,
    };
  };
  const shot = () => shotsOfWindows()?.[props.window().identifier];
  const inside = () => {
    const { width, height } = props.place();
    const taken = shot();
    if (!taken) return { x: 0, y: 0, width, height };
    const scale = Math.min(width / taken.width, height / taken.height);
    const [fitted, tall] = [taken.width * scale, taken.height * scale];
    return { x: (width - fitted) / 2, y: (height - tall) / 2, width: fitted, height: tall };
  };
  return (
    <view style={frame} onClick={() => setChosenWindow(props.window().id)}>
      <view class="w-full h-full relative items-center justify-center rounded-xl" style={{ clip: true }}>
        <Shot of={shot} place={inside} />
        {() =>
          checked() && [
            <view style={{ position: "absolute", inset: [0, 0, 0, 0], background: accent.primary, opacity: 0.2 }} />,
            <view style={{ width: CHECK, height: CHECK, radius: CHECK / 2, background: accent.primary, align: "center", justify: "center" }}>
              <Glyph name="object-select" size={24} tint="#000000" />
            </view>,
          ]
        }
      </view>
    </view>
  );
}

export function WindowChooser(props: { output: () => Output }) {
  const placed = createMemo(() => {
    const output = props.output();
    const windows = shownWindows()
      .filter((window) => window.place?.output === output.id)
      .map((window) => ({ window, box: window.place! }));
    const bottom = output.main ? PANEL_ROOM : MARGIN;
    const room = { x: MARGIN, y: MARGIN, width: output.width - 2 * MARGIN, height: output.height - MARGIN - bottom };
    return arrange(windows, room, output.height);
  });
  return (
    <view class="w-full h-full relative glass bg-glass-deep">
      <For each={placed} by={(slot) => slot.window.id}>
        {(slot) => <WindowCard window={() => slot().window} place={() => slot()} />}
      </For>
    </view>
  );
}
