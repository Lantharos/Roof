import { createEffect, For, outputs, post, screen } from "@lantharos/adler";

import { backdrop, desktop } from "./feeds.ts";
import { LiftedFrost } from "./lift.tsx";
import { LockNotice } from "./osd.tsx";
import { Shade } from "./shade.tsx";

function Frost() {
  return (
    <LiftedFrost>
      <view class="absolute inset-0 bg-paper starting:scale-[1.04] ease-smooth">
        {() => {
          const picture = backdrop()?.picture;
          return picture && <image class="absolute inset-0 starting:opacity-0 ease-smooth" src={picture} fit="cover" />;
        }}
      </view>
    </LiftedFrost>
  );
}

export function Backdrop() {
  createEffect(() => {
    const { width, height } = screen();
    const shown = desktop();
    if (!width || !height || !shown) return;
    const { material, clockColor, places } = shown.lockLook;
    post("backdrop", { width, height, dark: shown.dark, picture: shown.wallpaper, material, clockColor, clockPlace: places.clock });
  });
  return <Frost />;
}

export function Covers() {
  return (
    <For each={() => outputs().filter((output) => !output.main)} by={(output) => output.id}>
      {(output) => (
        <cover output={output().id} class="w-full h-full relative">
          <Frost />
          <Shade />
          <LockNotice output={() => output().name} />
        </cover>
      )}
    </For>
  );
}
