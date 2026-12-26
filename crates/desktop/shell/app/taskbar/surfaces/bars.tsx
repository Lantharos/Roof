import { after, createEffect, createMemo, createSignal, For, onCleanup, untrack, type Accessor } from "@lantharos/adler";

import { edgeOf, EDGES, type Edge } from "../frame/model.ts";
import { createAutoHide, type AutoHide } from "../hiding/autohide.ts";
import { StatusCorner } from "./corner.tsx";
import { EdgeLayer } from "../hiding/edge.tsx";
import { FADE_OUT_MS, fadeOf, type Fade } from "./fade.ts";
import { Islands } from "./islands.tsx";
import { JoinedSurface } from "./joined.tsx";
import type { TaskbarLayout } from "../frame/layout.ts";
import { layout, primaryOutput, shownOutputs } from "../frame/screens.ts";

function edgesOf(current: TaskbarLayout): Edge[] {
  if (current.joined) return [current.edge];
  return EDGES.filter((edge) => current.arrangement.some((island) => edgeOf(island.spot) === edge));
}

function shapeOf(current: TaskbarLayout): string {
  if (!current.shown) return "corner";
  return current.joined ? `joined:${current.edge}` : "islands";
}

function Shown(props: { output: number; primary: boolean; current: TaskbarLayout; live: Accessor<TaskbarLayout>; fade: Fade }) {
  const { output, current, fade } = props;
  const hides = new Map<Edge, AutoHide>(edgesOf(current).map((edge) => [edge, createAutoHide(output, edge)]));
  const hideOn = (edge: Edge) => hides.get(edge)!;
  return [
    ...[...hides].map(([edge, hide]) => <EdgeLayer output={output} edge={edge} hide={hide} />),
    current.joined ? (
      <JoinedSurface output={output} primary={props.primary} current={props.live} hide={hideOn(current.edge)} fade={fade} />
    ) : (
      <Islands output={output} current={current} hideOn={hideOn} fade={fade} />
    ),
  ];
}

function OnOutput(props: { output: number }) {
  const primary = () => primaryOutput()?.id === props.output;
  const currentLayout = createMemo(() => layout(props.output));
  const [held, setHeld] = createSignal(untrack(currentLayout));
  const [leaving, setLeaving] = createSignal(false);
  let swapped = false;
  let stopFade = () => {};
  createEffect(() => {
    const next = currentLayout();
    if (untrack(leaving)) return;
    const shown = untrack(held);
    if (!next || !shown || shapeOf(shown) === shapeOf(next)) {
      setHeld(next);
      return;
    }
    setLeaving(true);
    stopFade = after(FADE_OUT_MS, () => {
      swapped = true;
      setLeaving(false);
      setHeld(currentLayout());
    });
  });
  onCleanup(() => stopFade());
  const key = createMemo(() => {
    const current = held();
    return current && (current.joined && current.shown ? shapeOf(current) : current);
  });
  const live = () => held()!;
  return () => {
    if (!key()) return null;
    const current = untrack(live);
    const fade = fadeOf(leaving, swapped);
    if (current.shown) return <Shown output={props.output} primary={primary()} current={current} live={live} fade={fade} />;
    return primary() && <StatusCorner output={props.output} current={current} fade={fade} />;
  };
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
