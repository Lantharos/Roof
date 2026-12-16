import { activateWorkspace, createMemo, For, toplevels, workspaces, type Accessor } from "@lantharos/adler";

import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/palette.ts";
import { desktop } from "../../feeds.ts";
import { dragging, dropTarget } from "./drag.ts";
import { ITEM_PADDING, LABEL_HEIGHT, screenOutput, THUMBNAIL_HEIGHT } from "./screen.ts";
import { progress } from "./state.ts";
import { thumbnailRects, thumbnailWidth } from "./strip-layout.ts";

const TAP_MS = 83;

function Windows(props: { index: Accessor<number> }) {
  const scale = () => thumbnailWidth() / (screenOutput()?.width ?? 1);
  const shown = createMemo(() =>
    toplevels().filter((window) => window.workspace === props.index() && !window.minimized && window.place?.output === screenOutput()?.id),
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

function Thumbnail(props: { index: Accessor<number> }) {
  const background = () => {
    const drag = dragging();
    if (drag && dropTarget(drag) === props.index()) return palette["fill-28"];
    return workspaces().active === props.index() ? palette["fill-18"] : undefined;
  };
  return (
    <view
      style={() => {
        const rect = thumbnailRects()[props.index()]!;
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
      onClick={() => activateWorkspace(props.index())}
    >
      <view style={() => ({ width: thumbnailWidth(), height: THUMBNAIL_HEIGHT, radius: 8, clip: true })}>
        {() => desktop()?.wallpaper && <image class="w-full h-full" src={desktop()!.wallpaper!} fit="cover" />}
        <Windows index={props.index} />
      </view>
      <view style={{ height: LABEL_HEIGHT, fontSize: 12, color: palette.ink, textAlign: "center", justify: "center" }}>{() => t("task-view-desktop", { number: props.index() + 1 })}</view>
    </view>
  );
}

export function Strip() {
  const indices = createMemo(() => Array.from({ length: workspaces().count }, (_, index) => index));
  return <For each={indices} by={(index) => index}>{(index) => <Thumbnail index={index} />}</For>;
}
