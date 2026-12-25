import { symbol, tw } from "@lantharos/adler";
import { textCursor } from "../../../../../app/text-input.tsx";

import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import { context } from "./pins/menu.tsx";
import { editEntries, editName } from "./search/edit.ts";
import { lineView } from "../text/view.tsx";
import { renaming, searchLine, setFolder, setHighlighted, setQuery, setScrolled, setShowingAll, showingAll } from "./state.ts";

const PADDING = 16;
const ICON = 16;
const GAP = 12;

const viewButton = tw("w-11 h-10 items-center justify-center rounded-full bg-field hover:bg-field-hover active:bg-field-pressed");

export function toggleView() {
  editName(null);
  setQuery("");
  setFolder(null);
  setScrolled(0);
  setHighlighted(-1);
  setShowingAll(!showingAll());
}

export function Field() {
  const menu = context(-2, editEntries);
  const { view, placing } = lineView({ line: searchLine, fontSize: 14, focused: () => !renaming(), placeholder: () => t("gust-search-placeholder") });
  return (
    <view class="h-10 grow min-w-0 flex items-center rounded-full bg-field lens" style={{ gap: GAP, padding: [0, PADDING, 0, PADDING] }} onHover={textCursor()}
      onClick={() => editName(null)} onDrag={placing(PADDING + ICON + GAP)} onMenu={(x, y) => { editName(null); menu.show(x, y); }}>
      {menu.view}
      <image style={{ width: ICON, height: ICON, shrink: 0 }} src={symbol("system-search")} fit="contain" tint={palette.quiet} />
      <view class="grow min-w-0 flex-col pb-0.5">{view}</view>
    </view>
  );
}

export function Header() {
  return (
    <view class="flex items-center gap-2">
      <Field />
      <view style={viewButton} onClick={toggleView}>
        <image
          class="size-4"
          src={() => symbol(showingAll() ? "view-app-grid" : "view-list-bullet")}
          fit="contain"
          tint={palette.ink}
        />
      </view>
    </view>
  );
}
