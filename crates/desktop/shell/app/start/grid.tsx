import { symbol, tw, type AppInfo } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import { cells, type Cell } from "./apps.ts";
import { desktop } from "../feeds.ts";
import { entryFile, open } from "./launch.ts";
import { folder, highlighted, setFolder, setHighlighted } from "./state.ts";

export const COLUMNS = 6;
const cell = tw("w-[96px] flex-col items-center gap-2 pt-3 pb-2 px-1 rounded-xl hover:bg-tile active:bg-tile-pressed");
const lit = tw("w-[96px] flex-col items-center gap-2 pt-3 pb-2 px-1 rounded-xl bg-tile hover:bg-tile active:bg-tile-pressed");

function Label(props: { text: string }) {
  return <view class="w-[84px] h-[30px] text-xs text-center text-ink">{props.text}</view>;
}

function Icon(props: { app: AppInfo }) {
  return props.app.icon ? (
    <image class="size-9" src={props.app.icon} fit="contain" />
  ) : (
    <image class="size-9" src={symbol("application-x-executable")} fit="contain" tint={palette.ink} />
  );
}

function FolderPreview(props: { apps: AppInfo[] }) {
  return (
    <view class="size-9 flex flex-wrap gap-0.5 p-[3px] rounded-[9px] bg-plate">
      {props.apps.slice(0, 4).map((entry) => (entry.icon ? <image class="size-[14px]" src={entry.icon} fit="contain" /> : <view class="size-[14px]" />))}
    </view>
  );
}

function rowsOf(all: Cell[]): Cell[][] {
  return Array.from({ length: Math.ceil(all.length / COLUMNS) }, (_, row) => all.slice(row * COLUMNS, (row + 1) * COLUMNS));
}

export function activateCell(target: Cell) {
  if (target.kind === "app") open(target.app);
  else {
    setFolder(target.id);
    setHighlighted(-1);
  }
}

function CellView(props: { target: Cell; index: number }) {
  const { target, index } = props;
  return (
    <view style={() => (highlighted() === index ? lit : cell)} onClick={() => activateCell(target)} givesFiles={target.kind === "app" ? entryFile(target.app) : undefined}>
      {target.kind === "app" ? <Icon app={target.app} /> : <FolderPreview apps={target.apps} />}
      <Label text={target.kind === "app" ? target.app.name : target.folder.name} />
    </view>
  );
}

function FolderHeader() {
  return (
    <view class="h-7 flex items-center gap-2">
      <view class="h-7 items-center px-2.5 rounded-lg hover:bg-hover" onClick={() => setFolder(null)}>
        <view class="text-[13px] font-semibold text-quiet">{() => t("gust-pinned")}</view>
      </view>
      <view class="text-[13px] font-semibold text-ink">{() => desktop()?.start?.folders[folder() ?? ""]?.name ?? ""}</view>
    </view>
  );
}

export function Grid() {
  return (
    <view class="grow flex-col gap-1">
      {() => folder() !== null && <FolderHeader />}
      {() =>
        cells().length === 0 ? (
          <view class="grow items-center justify-center text-[13px] text-quiet">{() => t("gust-no-pins")}</view>
        ) : (
          <view class="flex-col gap-1">
            {rowsOf(cells()).map((row, rowIndex) => (
              <view class="flex gap-2">
                {row.map((target, column) => (
                  <CellView target={target} index={rowIndex * COLUMNS + column} />
                ))}
              </view>
            ))}
          </view>
        )
      }
    </view>
  );
}
