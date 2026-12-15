import { createEffect, post, screen } from "@lantharos/adler";

import { backdrop, desktop } from "./feeds.ts";

export function Backdrop() {
  createEffect(() => {
    const { width, height } = screen();
    const shown = desktop();
    if (width && height && shown) post("backdrop", { width, height, dark: shown.dark, picture: shown.wallpaper });
  });
  return (
    <view class="absolute inset-0 bg-paper starting:scale-[1.04] ease-smooth">
      {() => {
        const picture = backdrop()?.picture;
        return picture && <image class="absolute inset-0 starting:opacity-0 ease-smooth" src={picture} fit="cover" />;
      }}
    </view>
  );
}
