import { symbol, tw } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import { query, setFolder, setHighlighted, setQuery, setScrolled, setShowingAll, showingAll } from "./state.ts";

const viewButton = tw("w-11 h-10 items-center justify-center rounded-full bg-field hover:bg-field-hover active:bg-field-pressed");

export function toggleView() {
  setQuery("");
  setFolder(null);
  setScrolled(0);
  setHighlighted(-1);
  setShowingAll(!showingAll());
}

function Field() {
  return (
    <view class="h-10 grow flex items-center gap-3 px-4 rounded-full bg-field lens">
      <image class="size-4" src={symbol("system-search")} fit="contain" tint={palette.quiet} />
      {() =>
        query() ? (
          <view class="flex items-center">
            <view class="text-sm text-ink">{query()}</view>
            <view class="w-[1px] h-4 bg-ink" />
          </view>
        ) : (
          <view class="flex items-center">
            <view class="w-[1px] h-4 bg-ink" />
            <view class="text-sm text-quiet">{() => t("gust-search-placeholder")}</view>
          </view>
        )
      }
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
