import { createEffect, For, screen } from "@lantharos/adler";
import { outputs } from "@lantharos/adler/shell";

import { backdrop, paintBackdrop } from "../../../../app/look/frost.tsx";
import { desktop } from "./feeds.ts";
import { LiftedFrost } from "./lift.tsx";
import { LockNotice } from "./osd.tsx";
import { Shade } from "./shade.tsx";

const PLAIN_INK = { light: "#1b1b1f", dark: "#ffffff" };

/** The clock's colour over the picture, or over the plain backdrop until there is one. */
export const clockInk = () => backdrop()?.clock ?? PLAIN_INK[desktop()?.dark ? "dark" : "light"];

export function Backdrop({ ready }: { ready?: () => boolean }) {
  createEffect(() => {
    const size = screen();
    const shown = desktop();
    if (size.width && size.height && shown && (!ready || ready())) paintBackdrop(size, shown);
  });
  return <LiftedFrost />;
}

export function Covers() {
  return (
    <For each={() => outputs().filter((output) => !output.main)} by={(output) => output.id}>
      {(output) => (
        <cover output={output().id} class="w-full h-full relative">
          <LiftedFrost />
          <Shade />
          <LockNotice output={() => output().name} />
        </cover>
      )}
    </For>
  );
}
