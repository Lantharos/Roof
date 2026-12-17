import { createEffect, createMemo, feed, onCleanup, post } from "@lantharos/adler";

const files = feed<Record<string, string>>("wallpaper-previews");

export function requestPreviews(paths: () => string[]) {
  const requested = createMemo(() => JSON.stringify([...new Set(paths())]));
  createEffect(() => post("wallpaper-previews", JSON.parse(requested())));
  onCleanup(() => post("wallpaper-previews", []));
}

export function Preview({ path, width, height }: { path: string; width: number; height: number }) {
  const file = createMemo(() => files()?.[path]);
  return <view class="bg-fill-12" style={{ width, height }}>
    {() => file() && <image class="w-full h-full" src={file()!} fit="cover" />}
  </view>;
}
