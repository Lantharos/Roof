import { For } from "@lantharos/adler";

import { edgeOf, EDGES, type Edge } from "./arrangement/model.ts";
import { createAutoHide, type AutoHide } from "./autohide.ts";
import { StatusCorner } from "./corner.tsx";
import { EdgeLayer } from "./edge.tsx";
import { Islands } from "./islands.tsx";
import { JoinedBar } from "./joined.tsx";
import type { TaskbarLayout } from "./layout.ts";
import { layout, primaryOutput, shownOutputs } from "./screens.ts";
import { TabletBar } from "./tablet/tablet.tsx";

function edgesOf(current: TaskbarLayout): Edge[] {
  if (current.joined) return [current.edge];
  return EDGES.filter((edge) => current.arrangement.some((island) => edgeOf(island.spot) === edge));
}

function Shown(props: { output: number; primary: boolean; current: TaskbarLayout }) {
  const { output, current } = props;
  const hides = new Map<Edge, AutoHide>(edgesOf(current).map((edge) => [edge, createAutoHide(output, edge)]));
  const hideOn = (edge: Edge) => hides.get(edge)!;
  return [
    ...[...hides].map(([edge, hide]) => <EdgeLayer output={output} edge={edge} hide={hide} />),
    current.touch ? (
      <TabletBar output={output} primary={props.primary} current={current} />
    ) : current.joined ? (
      <JoinedBar output={output} current={current} hide={hideOn(current.edge)} />
    ) : (
      <Islands output={output} current={current} hideOn={hideOn} />
    ),
  ];
}

function OnOutput(props: { output: number }) {
  const primary = () => primaryOutput()?.id === props.output;
  return () => {
    const current = layout();
    if (!current) return null;
    if (current.shown) return <Shown output={props.output} primary={primary()} current={current} />;
    return primary() && <StatusCorner output={props.output} current={current} />;
  };
}

export function Taskbars() {
  return (
    <For each={shownOutputs} by={(output) => output.id}>
      {(output) => <OnOutput output={output().id} />}
    </For>
  );
}
