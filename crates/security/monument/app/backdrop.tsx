import { after, createEffect, createSignal, For, outputs, post, screen, untrack } from "@lantharos/adler";

import { backdrop, desktop } from "./feeds.ts";
import { LiftedFrost } from "./lift.tsx";
import { LockNotice } from "./osd.tsx";
import { Shade } from "./shade.tsx";

const CROSS_FADE_MS = 1000;
const PLAIN_INK = { light: "#1b1b1f", dark: "#ffffff" };

/** The clock's colour over the picture, or over the plain backdrop until there is one. */
export const clockInk = () => backdrop()?.clock ?? PLAIN_INK[desktop()?.dark ? "dark" : "light"];

/** The frosted pictures shown, the last one fading in over the one before. */
function shownPictures() {
  const [pictures, setPictures] = createSignal<string[]>([]);
  createEffect(() => {
    const picture = backdrop()?.picture ?? null;
    untrack(() => {
      if (!picture) return setPictures([]);
      const shown = pictures();
      if (shown.at(-1) === picture) return;
      setPictures([...shown.slice(-1), picture]);
      after(CROSS_FADE_MS, () => pictures().at(-1) === picture && setPictures([picture]));
    });
  });
  return pictures;
}

function Frost() {
  const pictures = shownPictures();
  return (
    <LiftedFrost>
      <view class="absolute inset-0 bg-paper starting:scale-[1.04] ease-smooth">
        <For each={pictures} by={(picture) => picture}>
          {(picture) => <image class="absolute inset-0 starting:opacity-0 ease-smooth" src={picture()} fit="cover" />}
        </For>
      </view>
    </LiftedFrost>
  );
}

export function Backdrop({ ready }: { ready?: () => boolean }) {
  createEffect(() => {
    const { width, height } = screen();
    const shown = desktop();
    if (!width || !height || !shown || (ready && !ready())) return;
    const { material, clockColor, places, picture } = shown.lockLook;
    post("backdrop", { width, height, dark: shown.dark, picture: picture ?? shown.wallpaper, focus: picture ? null : shown.wallpaperFocus, material, clockColor, clockPlace: places.clock });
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
