import { after, createEffect, createMemo, createSignal, forgetImage, onCleanup, untrack } from "@lantharos/adler";
import { t } from "../../../../../../app/i18n/index.ts";
import { act } from "../../extensions/state.ts";
import { Calendar } from "./calendar.tsx";
import { Clock, Moon } from "./clocks.tsx";
import { Data } from "./data.tsx";
import { papers, type Widget } from "./model.ts";

function Photo({ current }: Widget) {
  const { control, options, builtin, kind } = current();
  const period = Math.max(1, Number(options?.interval) || 5) * 60_000;
  const slot = () => Math.floor(Date.now() / period);
  const [index, set] = createSignal(builtin === "stack" ? slot() : 0);
  if (builtin === "stack" && kind === "widget") {
    let stop = () => {};
    const wait = () => {
      stop = after(period - (Date.now() % period), () => {
        act(control, "sample");
        set(slot());
        wait();
      });
    };
    wait();
    onCleanup(() => stop());
  }
  const pictures = () => (current().data as string[] | undefined) ?? [];
  const src = createMemo(() => {
    const list = pictures();
    return list.length ? list[index() % list.length]! : undefined;
  });
  let previous: string | undefined;
  createEffect(() => {
    const next = src();
    if (previous && previous !== next) forgetImage(previous);
    previous = next;
  });
  onCleanup(() => {
    if (previous) forgetImage(previous);
  });
  const hasPhoto = createMemo(() => src() !== undefined);
  return <view class="w-full h-full items-center justify-center" onFiles={kind === "widget" ? {
    drop: uris => {
      if (uris[0]) act(control, "options", { ...options, source: uris[0] });
    },
  } : undefined}>
    {() => hasPhoto()
      ? <image class="w-full h-full" src={() => src()!} fit="cover" />
      : <view class="text-xs text-quiet">{t("widget-drop")}</view>}
  </view>;
}

export function Builtin({ current, edit }: Widget & { edit?: () => void }) {
  return untrack(() => {
    const { builtin, control, options, kind } = current();
    if (builtin === "photo" || builtin === "stack") return <Photo current={current} />;
    if (builtin === "sticky") return <view class="flex-col w-full h-full p-4 gap-1 rounded-3xl" onClick={edit}
      style={{ background: papers[options?.paper as keyof typeof papers] ?? papers.yellow, color: "#2a2620" }}>
      {options?.title && <view class="text-base font-bold truncate">{options.title}</view>}
      <view class="text-sm">{options?.text || t("widget-write")}</view>
    </view>;
    function body() {
      switch (builtin) {
        case "clock": case "analog": case "world": return <Clock current={current} />;
        case "moon": return <Moon />;
        case "month": case "agenda": case "countdown": return <Calendar current={current} />;
        case "quick": return <view class="flex-col w-full h-full gap-1">
          <view class="grow text-sm" onClick={edit}>{options?.text || t("widget-write")}</view>
          {kind !== "catalog" && options?.text &&
            <view class="size-7 items-center justify-center rounded-full bg-fill-14 hover:bg-fill-20"
              onClick={() => act(control, "pin", options.text)}>+</view>}
        </view>;
        default: return <Data current={current} />;
      }
    }
    return <view class="w-full h-full flex-col p-4 items-center justify-center text-ink">{body()}</view>;
  });
}
