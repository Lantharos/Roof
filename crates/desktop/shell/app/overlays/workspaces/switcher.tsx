import { after, createMemo, createSignal, For, tw } from "@lantharos/adler";
import { onWorkspacePointed, outputs, type LayerPlace, type Workspaces } from "@lantharos/adler/shell";

import { FADE_MS, OSD_GAP } from "../../../../../../app/controls/osd.tsx";
import { palette } from "../../../../../../app/look/palette.ts";

const SHOWN_MS = 600;
const CELL = 32;
const GAP = 12;
const PADDING: [number, number, number, number] = [10, 14, 10, 14];
const pill = tw("flex items-center rounded-full glass bg-glass-deep");

const [pointed, setPointed] = createSignal<Workspaces | null>(null);
const [shown, setShown] = createSignal(false);
let stopHiding = () => {};

function show(workspaces: Workspaces) {
  stopHiding();
  setPointed(workspaces);
  setShown(true);
  stopHiding = after(SHOWN_MS, () => {
    setShown(false);
    stopHiding = after(FADE_MS, () => setPointed(null));
  });
}

export function followWorkspaceSwitcher() {
  onWorkspacePointed(show);
}

function Dot(props: { active: () => boolean }) {
  const size = () => (props.active() ? CELL / 3 : CELL / 6);
  return (
    <view class="items-center justify-center" style={{ width: CELL, height: CELL }}>
      <view
        style={() => ({
          width: size(),
          height: size(),
          radius: CELL,
          background: props.active() ? palette["ink-75"] : palette.focus,
        })}
      />
    </view>
  );
}

export function WorkspaceSwitcher() {
  const main = createMemo(() => outputs().find((output) => output.main));
  const open = createMemo(() => !!pointed() && !!main());
  const count = () => pointed()?.count ?? 1;
  const indices = createMemo(() => Array.from({ length: count() }, (_, index) => index));
  const place = (): LayerPlace => ({
    output: main()?.id,
    level: "overlay",
    anchor: ["bottom"],
    width: count() * CELL + (count() - 1) * GAP + PADDING[1] * 2,
    height: CELL + PADDING[0] * 2,
    margin: [0, 0, OSD_GAP, 0],
    input: false,
  });
  return () =>
    open() && (
      <layer class="w-full h-full" place={place}>
        <view
          style={() => ({
            ...pill,
            gap: GAP,
            padding: PADDING,
            opacity: shown() ? 1 : 0,
            settle: "smooth" as const,
            settleDuration: FADE_MS,
            starting: { opacity: 0 },
          })}
        >
          <For each={indices} by={(index) => index}>
            {(index) => <Dot active={() => index() === pointed()?.active} />}
          </For>
        </view>
      </layer>
    );
}
