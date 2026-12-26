import { createMemo, symbol, untrack } from "@lantharos/adler";
import { t } from "../../../../../../app/i18n/index.ts";
import { scrollFade } from "../../../../../../app/controls/scroller.tsx";
import { palette } from "../../../../../../app/look/palette.ts";
import { panelOutput } from "../../taskbar/frame/anchors.ts";
import { Field } from "../header.tsx";
import { entryFile, open } from "../launch.ts";
import { appRows, List } from "../list.tsx";
import { appEntries, context } from "../pins/menu.tsx";
import { category, closeStart, highlighted, query, scrolled, startLeaving } from "../state.ts";
import { choices, choose, columns, listing, pageRows, paletteGrid, room, sheet, width } from "./model.ts";

const labels: Record<string, string> = {
  all: "gust-category-all",
  open: "gust-category-open",
  office: "gust-category-office",
  graphics: "gust-category-graphics",
  audiovideo: "gust-category-audiovideo",
  game: "gust-category-game",
  development: "gust-category-development",
  education: "gust-category-education",
  science: "gust-category-science",
  network: "gust-category-network",
  utility: "gust-category-utility",
  system: "gust-category-system",
};

function Chips() {
  return <view class="items-center flex-wrap gap-1">
    {() => choices().map(name =>
      <view class="rounded-full px-3 py-2 text-[13px] font-medium hover:bg-hover" onClick={() => choose(name)}
        style={() => ({ background: name === category() ? palette.plate : undefined, color: name === category() ? palette.ink : palette.quiet })}>
        {t(labels[name]!)}
      </view>)}
  </view>;
}

function Sheet() {
  const pitch = () => sheet().length > pageRows() * columns() ? Math.max(96, (room() - 32) / pageRows()) : 116;
  const more = () => sheet().length > (scrolled() + pageRows()) * columns();
  return <view class="flex-col overflow-hidden" style={() => ({
    height: room(), scrollFade: scrollFade(scrolled() * pitch(), more() ? 32 : 0, 32),
  })}>
    <view class="flex-wrap shrink-0">
    {() => {
      const start = scrolled() * columns();
      return sheet().slice(start, start + (pageRows() + 1) * columns()).map((app, offset) => {
        const index = start + offset;
        const menu = context(index, () => appEntries(app));
        return <view class="flex-col items-center justify-center gap-2 rounded-xl hover:bg-tile active:bg-tile-pressed"
          style={() => ({ height: pitch(), width: Math.floor((width() - 42) / columns()), background: index === highlighted() ? palette.row : undefined })}
          onClick={() => open(app)} onMenu={menu.show} givesFiles={entryFile(app)}>
          <image class="size-12" src={app.icon || symbol("application-x-executable")} tint={app.icon ? undefined : palette.ink} fit="contain" />
          <view class="w-[92px] h-[34px] text-[13px] text-ink text-center">{app.name}</view>
          {menu.view}
        </view>;
      });
    }}
    </view>
  </view>;
}

function Preview() {
  const item = createMemo(() => {
    const selected = appRows(listing())[Math.max(highlighted(), 0)];
    return selected?.kind === "result" ? selected.item : null;
  });
  return () => {
    const current = item();
    const data = current?.preview;
    if (!data) return null;
    return <view class="w-[248px] flex-col items-center gap-3 py-6 px-3">
      {data === "answer" ? null :
        "window" in data ? <preview class="w-[224px] h-[150px]" toplevel={data.window} /> :
        "glyph" in data ? <view class="text-[82px] text-ink">{data.glyph}</view> :
        "src" in data ? <image class="w-[224px] h-[150px]" src={data.src} fit="contain" /> :
        <view class="text-sm text-ink">{data.text.slice(0, 600)}</view>}
      {(data === "answer" || !("text" in data)) && <>
        <view class="text-xl font-semibold text-center text-ink">{current.title}</view>
        <view class="text-sm text-center text-quiet">{current.description}</view>
      </>}
    </view>;
  };
}

export function Palette(props: { measure: (width: number, height: number) => void }) {
  const showCategories = createMemo(() => paletteGrid() || !query());
  return <layer class="relative w-full h-full items-center justify-center" place={() => ({
    output: panelOutput() ?? undefined, anchor: ["top", "bottom", "left", "right"], width: 0, height: 0, exclusiveZone: -1,
    level: "overlay", keyboard: "exclusive",
  })}>
    <view class="absolute inset-0" onClick={closeStart} onMenu={closeStart} />
    <view class="flex-col gap-3.5 p-5 rounded-3xl glass bg-glass border border-ink/10 starting:opacity-0 starting:translate-y-3"
      onLayout={props.measure} style={() => ({ width: width(), opacity: startLeaving() ? 0 : 1 })}>
      <view class="items-center"><Field /></view>
      {() => showCategories() && <Chips />}
      {() => paletteGrid() ? untrack(Sheet) :
        <view class="gap-2 overflow-hidden" style={{ height: room() }}>
          <List pinned={() => false} />
          <Preview />
        </view>}
    </view>
  </layer>;
}
