import { symbol, tw } from "@lantharos/adler";
import { Caret, textCursor } from "../../../../../app/text-input.tsx";

import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import { context } from "./pins/menu.tsx";
import { selecting, editEntries, editName } from "./search/edit.ts";
import { query, renaming, setFolder, setHighlighted, setQuery, setScrolled, setShowingAll, showingAll } from "./state.ts";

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
  return (
    <view class="h-10 grow min-w-0 flex items-center gap-3 px-4 rounded-full bg-field lens" onHover={textCursor()} onClick={() => editName(null)} onMenu={(x, y) => { if (renaming() !== null) editName(null); menu.show(x, y); }}>
      {menu.view}
      <image class="size-4" src={symbol("system-search")} fit="contain" tint={palette.quiet} />
      <view class="grow min-w-0 items-center overflow-hidden">
        {() => query() && <view class="pb-0.5 text-sm text-ink truncate" style={() => ({ background: selecting() && renaming() === null ? palette.plate : undefined })}>{query}</view>}
        {() => renaming() === null && !selecting() && <Caret watch={query} />}
        {() => !query() && <view class="pb-0.5 text-sm text-quiet pl-px">{() => t("gust-search-placeholder")}</view>}
      </view>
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
