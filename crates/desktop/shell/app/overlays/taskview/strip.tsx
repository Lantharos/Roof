import { createMemo, For, type Accessor } from "@lantharos/adler";
import { activateWorkspace, feed, toplevels, workspaces } from "@lantharos/adler/shell";

import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import { desktop } from "../../feeds.ts";
import { desktopNumber, fullscreenWindows } from "../../windows/workspaces.ts";
import { dragging, dropTarget } from "./drag.ts";
import { ITEM_PADDING, LABEL_HEIGHT, screenOutput } from "./screen.ts";
import { progress } from "./state.ts";
import { thumbnailHeight, thumbnailRects, thumbnailWidth, type ThumbnailRect } from "./strip-layout.ts";

const TAP_MS = 83;
const picture = feed<{ source: string | null; preview: string | null }>("workspace-picture");
const wallpaper = createMemo(() => picture()?.source === desktop()?.wallpaper ? picture()?.preview : null);

function Windows(props: { index: Accessor<number> }) {
  const scale = () => thumbnailWidth() / (screenOutput()?.width ?? 1);
  const shown = createMemo(() =>
    toplevels().filter((window) => (window.workspace === null || window.workspace === props.index()) && !window.minimized && window.place?.output === screenOutput()?.id),
  );
  return (
    <For each={shown} by={(window) => window.id}>
      {(window) => (
        <preview
          toplevel={window().id}
          style={() => {
            const place = window().place!;
            return { position: "absolute", inset: [place.y * scale(), null, null, place.x * scale()], width: place.width * scale(), height: place.height * scale() };
          }}
        />
      )}
    </For>
  );
}

function Thumbnail(props: { rect: Accessor<ThumbnailRect> }) {
  const index = () => props.rect().index;
  const owner = () => fullscreenWindows().get(index());
  const icon = () => owner()?.icon || owner()?.windowIcon;
  const background = () => {
    const drag = dragging();
    if (drag && dropTarget(drag) === index()) return palette["fill-28"];
    return workspaces().active === index() ? palette["fill-18"] : undefined;
  };
  return (
    <view
      style={() => {
        const rect = props.rect();
        return {
          position: "absolute",
          inset: [rect.y, null, null, rect.x],
          width: rect.width,
          height: rect.height,
          direction: "column",
          gap: ITEM_PADDING,
          padding: [ITEM_PADDING, ITEM_PADDING, ITEM_PADDING, ITEM_PADDING],
          radius: 14,
          background: background(),
          hover: { background: palette.hover },
          opacity: progress(),
          settle: "smooth",
          settleDuration: TAP_MS,
          starting: { opacity: 0 },
        };
      }}
      onClick={() => activateWorkspace(index())}
    >
      <view style={() => ({ width: thumbnailWidth(), height: thumbnailHeight(), radius: 8, clip: true })}>
        {() => wallpaper() && <image class="w-full h-full" src={wallpaper()!} fit="cover" />}
        <Windows index={index} />
      </view>
      <view style={{ height: LABEL_HEIGHT, direction: "row", align: "center", justify: "center", gap: 5 }}>
        {() => icon() && <image style={{ width: 14, height: 14 }} src={icon()!} fit="contain" />}
        <view class="truncate" style={{ fontSize: 12, color: palette.ink }}>
          {() => owner()?.name || owner()?.title || t("task-view-desktop", { number: desktopNumber(index()) })}
        </view>
      </view>
    </view>
  );
}

export function Strip() {
  return <For each={thumbnailRects} by={(rect) => rect.index}>{(rect) => <Thumbnail rect={rect} />}</For>;
}
