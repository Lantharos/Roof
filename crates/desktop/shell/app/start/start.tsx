import { installed } from "./installed.ts";
import { adopt } from "./pins/layout.ts";
import { Palette } from "./palette/palette.tsx";
import { paletteMode } from "./palette/model.ts";
import { unrestricted } from "./search/access.ts";
import { trackPanel } from "../extensions/surfaces.ts";
import { panelOutput } from "../taskbar/frame/anchors.ts";
import { createMemo, tw, untrack } from "@lantharos/adler";

import type { PanelPlace } from "../panels/frame/placement.ts";
import { allRows, pinnedIds, refreshApps, results } from "./apps.ts";
import { Footer } from "./footer.tsx";
import { Grid } from "./grid.tsx";
import { Header } from "./header.tsx";
import { listenToStartKeys } from "./keys.ts";
import { List } from "./list.tsx";
import {
  folder,
  query,
  resetStart,
  showingAll,
  start,
  startShown,
} from "./state.ts";

const LIST_ROOM = 436;

const shown = tw("w-[660px] h-[600px] flex-col gap-3.5 p-5 rounded-3xl glass bg-glass border border-ink/10");
const settledView = tw("grow flex-col");
const arrivingView = tw("grow flex-col starting:opacity-0 starting:translate-y-2");

function prepareStart() {
  if (!startShown()) {
    resetStart();
    refreshApps();
    if (unrestricted()) adopt(installed());
  }
}

export function preparePull() {
  if (paletteMode()) return false;
  prepareStart();
  return true;
}

export function toggleStart() {
  prepareStart();
  start.toggle();
}

function Body() {
  const view = createMemo(() => (query() ? "search" : showingAll() ? "all" : `pinned:${folder() ?? ""}`));
  let style = settledView;
  return (
    <view class="grow flex-col">
      {() => {
        const current = view();
        const shownStyle = style;
        style = arrivingView;
        return untrack(() => (
          <view style={shownStyle}>
            {current.startsWith("pinned:") ? (
              <Grid />
            ) : (
              <List rows={current === "search" ? results : allRows} room={LIST_ROOM} pinned={(id) => pinnedIds().has(id)} />
            )}
          </view>
        ));
      }}
    </view>
  );
}

export function Start(props: { place: PanelPlace }) {
  const measure = trackPanel("gust", panelOutput);
  listenToStartKeys();
  if (paletteMode()) return <Palette measure={measure} />;
  return (
    <popup {...props.place} fluid={start.fluid} onClose={start.dismissed}>
      <view onLayout={measure} style={shown}>
        <view class="flex-col">
          <Header />
        </view>
        <Body />
        <view class="flex-col">
          <Footer />
        </view>
      </view>
    </popup>
  );
}
