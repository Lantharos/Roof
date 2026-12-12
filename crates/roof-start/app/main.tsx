import { onScroll, quit, render } from "@lantharos/adler";

import { allRows, pinnedIds, results } from "./apps.ts";
import { Confirm } from "./confirm.tsx";
import { Footer } from "./footer.tsx";
import { Grid } from "./grid.tsx";
import { Header } from "./header.tsx";
import { listenToKeys } from "./keys.ts";
import { List } from "./list.tsx";
import { followScheme } from "../../../app/scheme.ts";
import { desktop } from "./feeds.ts";
import { confirming, query, scrolled, setScrolled, showingAll } from "./state.ts";

const LIST_ROOM = 436;
const SCROLL_STEP = 10;

function Body() {
  return (
    <view class="grow flex-col">
      {() =>
        query() ? (
          <List rows={results} room={LIST_ROOM} pinned={(id) => pinnedIds().has(id)} />
        ) : showingAll() ? (
          <List rows={allRows} room={LIST_ROOM} pinned={(id) => pinnedIds().has(id)} />
        ) : (
          <Grid />
        )
      }
    </view>
  );
}

let travelled = 0;
onScroll((delta) => {
  travelled += delta;
  const rows = Math.trunc(travelled / SCROLL_STEP);
  if (rows === 0) return;
  travelled -= rows * SCROLL_STEP;
  const length = (query() ? results() : allRows()).length;
  setScrolled(Math.min(Math.max(0, length - 1), Math.max(0, scrolled() + rows)));
});

function Start() {
  return (
    <view class="w-full h-full flex-col items-center justify-end pb-[60px]" onClick={quit}>
      <view class="w-[660px] h-[600px] flex-col gap-3.5 p-5 rounded-3xl glass bg-glass border border-ink/10" onClick={() => {}}>
        <Header />
        <Body />
        <Footer />
      </view>
    </view>
  );
}

followScheme(desktop);
listenToKeys();
render(() => (
  <view class="w-full h-full">
    {() => {
      const action = confirming();
      return action ? <Confirm action={action} /> : <Start />;
    }}
  </view>
));
