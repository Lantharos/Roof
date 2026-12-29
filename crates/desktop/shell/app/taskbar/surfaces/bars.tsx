import { createMemo, For, untrack } from "@lantharos/adler";

import { barOn, layout, primaryOutput, shownOutputs } from "../frame/screens.ts";
import { fades, type Bar } from "../frame/layout.ts";
import { EDGES, type Edge } from "../frame/model.ts";
import { createAutoHide } from "../hiding/autohide.ts";
import { EdgeLayer } from "../hiding/edge.tsx";
import { StatusCorner, type CornerLayout } from "./corner.tsx";
import { EdgeGradient } from "./gradient.tsx";
import { held } from "./held.ts";
import { Islands } from "./islands.tsx";
import { JoinedSurface } from "./joined.tsx";
import { layOut, type Laying } from "./laying.ts";

const kindOf = (bar: Bar) => `${bar.joined ? "joined" : "separate"} ${fades(bar)}`;

function OnEdge(props: { output: number; edge: Edge; primary: () => boolean; laying: Laying }) {
  const { output, edge, laying } = props;
  const stored = createMemo(() => (layout(output) ? JSON.stringify(barOn(output, edge) ?? null) : undefined));
  const bar = held(() => {
    const text = stored();
    return text === undefined ? undefined : (JSON.parse(text) as Bar | null);
  }, kindOf);
  const key = createMemo(() => {
    const current = bar.shown();
    return current?.joined ? kindOf(current) : current;
  });
  return () => {
    if (!key()) return null;
    const live = () => bar.shown()!;
    const current = untrack(live);
    const hide = createAutoHide(output, edge);
    const fade = bar.fade();
    return [
      <EdgeLayer output={output} edge={edge} hide={hide} />,
      fades(current) && <EdgeGradient output={output} bar={live} hide={hide} fade={fade} />,
      current.joined ? (
        <JoinedSurface output={output} primary={props.primary()} current={live} hide={hide} fade={fade} />
      ) : (
        <Islands output={output} bar={current} laying={laying} hide={hide} fade={fade} />
      ),
    ];
  };
}

function Corner(props: { output: number; primary: () => boolean }) {
  const stored = createMemo(() => {
    const current = layout(props.output);
    if (!current) return undefined;
    const { shown, startButton, main: { edge, metrics } } = current;
    return JSON.stringify(shown || !props.primary() ? null : { startButton, edge, metrics });
  });
  const corner = held(() => {
    const text = stored();
    return text === undefined ? undefined : (JSON.parse(text) as CornerLayout | null);
  }, ({ edge }) => edge);
  return () => {
    const current = corner.shown();
    return current ? <StatusCorner output={props.output} current={current} fade={corner.fade()} /> : null;
  };
}

function OnOutput(props: { output: number }) {
  const primary = () => primaryOutput()?.id === props.output;
  const laying = layOut(props.output);
  return [
    ...EDGES.map((edge) => <OnEdge output={props.output} edge={edge} primary={primary} laying={laying} />),
    <Corner output={props.output} primary={primary} />,
  ];
}

export function Taskbars() {
  return (
    <For each={shownOutputs} by={(output) => output.id}>
      {(output) => (
        <view>
          <OnOutput output={output().id} />
        </view>
      )}
    </For>
  );
}
