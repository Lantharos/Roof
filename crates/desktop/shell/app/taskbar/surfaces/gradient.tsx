import type { Accessor } from "@lantharos/adler";

import type { Bar } from "../frame/layout.ts";
import { FADE, fadeDepth } from "../frame/model.ts";
import { alongEdge } from "../frame/place.ts";
import type { AutoHide } from "../hiding/autohide.ts";
import { slide, type Fade } from "./fade.ts";

export function EdgeGradient(props: { output: number; bar: Accessor<Bar>; hide: AutoHide; fade: Fade }) {
  const { output, bar, hide } = props;
  const depth = () => (hide.overlapping() ? bar().clearance : fadeDepth(bar().clearance));
  return (
    <layer class="w-full h-full" place={() => alongEdge(output, bar().edge, depth(), 0, { level: hide.overlapping() ? "top" : "bottom", input: false })}>
      <view style={() => ({ ...slide(bar().edge, depth(), hide), ...props.fade.style(), background: FADE, backgroundFade: bar().edge })} />
    </layer>
  );
}
