import { trackPanel } from "../extensions/surfaces.ts";
import { panelOutput } from "../taskbar/frame/anchors.ts";
import { createMemo, onScroll, tw, untrack } from "@lantharos/adler";

import type { PanelPlace } from "../panels/frame/placement.ts";
import { allRows, pinnedIds, refreshApps, results } from "./apps.ts";
import { Footer } from "./footer.tsx";
import { Grid } from "./grid.tsx";
import { Header } from "./header.tsx";
import { listenToStartKeys } from "./keys.ts";
import { List } from "./list.tsx";
import {
  closeStart,
  folder,
  query,
  resetStart,
  scrolled,
  setScrolled,
  showingAll,
  showStart,
  startLeaving,
  startShown,
} from "./state.ts";

const LIST_ROOM = 436;
const SCROLL_STEP = 10;
const shown = tw("w-[660px] h-[600px] flex-col gap-3.5 p-5 rounded-3xl glass bg-glass border border-ink/10 starting:opacity-0 starting:translate-y-14");
const closing = tw("w-[660px] h-[600px] flex-col gap-3.5 p-5 rounded-3xl glass bg-glass border border-ink/10 opacity-0 translate-y-14");
const header = tw("flex-col starting:opacity-0 starting:translate-y-3 delay-[24ms]");
const body = tw("grow flex-col starting:opacity-0 starting:translate-y-3 delay-[40ms]");
const footer = tw("flex-col starting:opacity-0 starting:translate-y-3 delay-[56ms]");
const settledView = tw("grow flex-col");
const arrivingView = tw("grow flex-col starting:opacity-0 starting:translate-y-2");

export function toggleStart() {
  if (startShown() && !startLeaving()) return closeStart();
  if (!startShown()) {
    resetStart();
    refreshApps();
  }
  showStart();
}

function Body() {
  const view = createMemo(() => (query() ? "search" : showingAll() ? "all" : `pinned:${folder() ?? ""}`));
  let style = settledView;
  return (
    <view style={body}>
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

function scrollRows() {
  let travelled = 0;
  onScroll((delta) => {
    travelled += delta;
    const rows = Math.trunc(travelled / SCROLL_STEP);
    if (rows === 0) return;
    travelled -= rows * SCROLL_STEP;
    const length = (query() ? results() : allRows()).length;
    setScrolled(Math.min(Math.max(0, length - 1), Math.max(0, scrolled() + rows)));
  });
}

export function Start(props: { place: PanelPlace }) {
  const measure = trackPanel("gust", panelOutput);
  listenToStartKeys();
  scrollRows();
  return (
    <popup side={props.place.side} align={props.place.align} shift={props.place.shift} gap={props.place.gap} onClose={closeStart}>
      <view onLayout={measure} style={() => (startLeaving() ? closing : shown)}>
        <view style={header}>
          <Header />
        </view>
        <Body />
        <view style={footer}>
          <Footer />
        </view>
      </view>
    </popup>
  );
}
