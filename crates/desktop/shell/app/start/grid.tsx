import { symbol, tw } from "@lantharos/adler";
import { type AppInfo } from "@lantharos/adler/shell";
import { textCursor } from "../../../../../app/controls/text-input.tsx";

import { t } from "../../../../../app/i18n/index.ts";
import { scrollFade } from "../../../../../app/controls/scroller.tsx";
import { palette } from "../../../../../app/look/palette.ts";
import { cells, type Cell } from "./apps.ts";
import { desktop } from "../feeds.ts";
import { open } from "./launch.ts";
import { editName } from "./search/edit.ts";
import { lineView } from "../text/view.tsx";
import { folder, folderLine, highlighted, renaming, scrolled } from "./state.ts";

import { accent } from "../../../../../app/look/accent.ts";
import { enter } from "./pins/layout.ts";
import { cellEntries, context } from "./pins/menu.tsx";
import { COLUMNS, PITCH, dragFor, hint, maxScroll } from "./pins/drag.ts";

const NAME_PADDING = 8;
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
    enter(target.id);
  }
}

function CellView(props: { target: Cell; index: number }) {
  const { target, index } = props;
  const menu = context(index, () => cellEntries(target));
  const { held, gesture } = dragFor(target, index);
  return (
    <view style={() => ({
      ...(highlighted() === index || hint(index) === "into" ? lit : cell),
      height: PITCH - 4, shrink: 0, x: held()?.x, y: held()?.y, opacity: held() ? 0.7 : 1,
    })} onClick={() => activateCell(target)} onMenu={menu.show} onDrag={gesture}>
      {target.kind === "app" ? <Icon app={target.app} /> : <FolderPreview apps={target.apps} />}
      <Label text={target.kind === "app" ? target.app.name : target.folder.name} />
      {() => {
        const mode = hint(index);
        return (mode === "before" || mode === "after") && <view class="absolute rounded-full w-1" style={{
          inset: mode === "after" ? [6, -6, 6, null] : [6, null, 6, -6], background: accent.primary,
        }} />;
      }}
      {menu.view}
    </view>
  );
}

function NameField() {
  const { view, placing } = lineView({ line: folderLine, fontSize: 13, fontWeight: 600, focused: renaming, maxWidth: 520 });
  return (
    <view class="h-7 min-w-0 items-center rounded-lg bg-hover" style={{ padding: [0, NAME_PADDING, 0, NAME_PADDING] }} onHover={textCursor()} onDrag={placing(NAME_PADDING)}>
      {view}
    </view>
  );
}

function FolderHeader() {
  const name = () => desktop()?.start?.folders[folder() ?? ""]?.name ?? "";
  return (
    <view class="h-7 items-center gap-2">
      <view class="h-7 items-center px-2.5 rounded-lg hover:bg-hover" style={() => ({
        background: hint(-1) === "out" ? palette.plate : undefined,
      })} onClick={() => enter(null)}>
        <view class="text-[13px] font-semibold text-quiet">{() => t("gust-pinned")}</view>
      </view>
      <image class="size-3" src={symbol("go-next")} fit="contain" tint={palette.quiet} />
      {() => renaming() ? <NameField /> : (
        <view class="h-7 min-w-0 items-center rounded-lg px-2 hover:bg-hover" onHover={textCursor()} onClick={() => editName(name())}>
          <view class="text-[13px] font-semibold text-ink truncate">{name}</view>
        </view>
      )}
    </view>
  );
}

export function Grid() {
  return (
    <view class="grow flex-col gap-1">
      {() => folder() !== null && <FolderHeader />}
      <view class="grow relative overflow-hidden" style={() => ({
        scrollFade: scrollFade(scrolled() * PITCH, (maxScroll() - scrolled()) * PITCH, 28),
      })}>
        {() =>
          cells().length === 0 ? (
            <view class="grow items-center justify-center text-[13px] text-quiet">{() => t("gust-no-pins")}</view>
          ) : (
            <view class="absolute left-0 top-0 flex-col gap-1" style={() => ({ y: -Math.min(maxScroll(), scrolled()) * PITCH })}>
              {rowsOf(cells()).map((row, rowIndex) => (
                <view class="gap-2">
                  {row.map((target, column) => (
                    <CellView target={target} index={rowIndex * COLUMNS + column} />
                  ))}
                </view>
              ))}
            </view>
          )
        }
      </view>
    </view>
  );
}
