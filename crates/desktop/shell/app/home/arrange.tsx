import { createMemo, createSignal, symbol } from "@lantharos/adler";
import { accent } from "../../../../../app/accent.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import { controls, taskbarKeys } from "../extensions/catalog.ts";
import {
  BUILT_IN_ELEMENTS, DEFAULT_ARRANGEMENT, PRESETS, completeArrangement, edgeOf, elementTo,
  islandAt, islandOf, islandTo, isVerticalEdge, mainEdge, moveBar, parseArrangement, presetArrangement,
  sameArrangement, spotNear, SPOTS, layIslands, stepElement, stepIsland, storeArrangement,
  type Arrangement, type Direction, type IslandBox, type PresetName, type Spot,
} from "../taskbar/frame/model.ts";
import { apply, display, pref } from "./state.ts";

const frame = { width: 616, height: 332, thickness: 38, margin: 8, rightToLeft: false };
const targets = layIslands(SPOTS.map(spot => ({
  spot, length: isVerticalEdge(edgeOf(spot)) ? 68 : 140,
})), frame);
const arrows: Record<string, Direction> = { Left: [-1, 0], Right: [1, 0], Up: [0, -1], Down: [0, 1] };
const icons: Record<string, string> = {
  gust: "view-app-grid", dock: "view-list", tray: "pan-up", status: "audio-volume-high", clock: "preferences-system-time",
};

function name(id: string) {
  switch (id) {
    case "gust": return t("home-arrange-start");
    case "dock": return t("home-arrange-apps");
    case "tray": return t("home-arrange-tray");
    case "status": return t("home-arrange-status");
    case "clock": return t("home-clock");
    default: return controls()?.find(control => control.id === id)?.name ?? id;
  }
}

function initial() {
  const stored = pref("taskbar-arrangement");
  const existing = Array.isArray(stored) && typeof stored[0] !== "number"
    ? parseArrangement(stored as [string, string[]][]) : DEFAULT_ARRANGEMENT;
  const extensions: string[] = JSON.parse(taskbarKeys());
  return completeArrangement(existing, [...BUILT_IN_ELEMENTS, ...extensions]);
}

export function Arrange({ close }: { close: () => void }) {
  const [style, setStyle] = createSignal(String(pref("taskbar-style", "bar")));
  const [draft, setDraft] = createSignal(initial());
  const [selected, select] = createSignal("gust");
  const [group, together] = createSignal(false);
  const [hover, target] = createSignal<Spot | null>(null);
  const joined = () => style() !== "separate";
  const arrangement = createMemo(() => joined() ? moveBar(draft(), mainEdge(draft())) : draft());
  const current = () => islandOf(arrangement(), selected())!.spot;
  const save = () => {
    apply({ "taskbar-arrangement": storeArrangement(arrangement()), "taskbar-style": style() });
    close();
  };

  function set(next: Arrangement) {
    const edge = mainEdge(next);
    if (joined() && next.some(island => edgeOf(island.spot) !== edge)) setStyle("separate");
    setDraft(next);
  }
  function place(spot: Spot, index = Infinity) {
    const source = arrangement();
    set(group() ? islandTo(source, current(), spot, joined()) : elementTo(source, selected(), spot, index, false));
  }

  function Slot({ box }: { box: IslandBox }) {
    const { spot, x, y, width, height } = box;
    const vertical = isVerticalEdge(box.edge);
    const items = () => islandAt(arrangement(), spot)?.elements ?? [];
    const length = vertical ? height : width;
    const cell = () => Math.min(30, (length - 6) / Math.max(1, items().length));
    const inset = () => (length - cell() * items().length) / 2;

    function drag(id: string, i: number) {
      let startX = 0, startY = 0, index = 0;
      return {
        start(left: number, top: number) {
          select(id);
          const offset = inset() + i * cell();
          startX = x + (vertical ? 4 : offset) + left;
          startY = y + (vertical ? offset : 4) + top;
        },
        move(dx: number, dy: number) {
          const px = startX + dx, py = startY + dy;
          const aim = targets.find(box => px >= box.x && px < box.x + box.width && py >= box.y && py < box.y + box.height)?.spot
            ?? spotNear(targets, px, py, 52);
          target(aim);
          if (!aim) return;
          const to = targets.find(other => other.spot === aim)!;
          const side = isVerticalEdge(to.edge);
          const count = islandAt(arrangement(), aim)?.elements.length ?? 0;
          const extent = side ? to.height : to.width;
          const size = Math.min(30, (extent - 6) / Math.max(count, 1));
          const along = (side ? py - to.y : px - to.x) - (extent - count * size) / 2;
          index = aim === spot ? Math.floor(along / size) : Math.round(along / size);
        },
        end() {
          const aim = hover();
          target(null);
          if (aim) place(aim, index);
        },
      };
    }

    return <view style={() => ({
      position: "absolute", inset: [y, null, null, x], width, height, radius: 19,
      direction: vertical ? "column" : "row", align: "center", justify: "center",
      background: hover() === spot ? accent.button : items().length ? palette.plate : palette["fill-6"],
      hover: { background: palette["fill-18"] },
    })}>
      {() => items().length ? items().map((id, i) =>
        <view style={() => ({
          width: vertical ? 30 : cell(), height: vertical ? cell() : 30, radius: 15, align: "center", justify: "center",
          background: selected() === id || group() && spot === current() ? accent.button : undefined,
        })} onClick={() => select(id)} onDrag={drag(id, i)}>
          {() => <image src={symbol(icons[id] ?? "application-x-addon")} fit="contain"
            style={{ width: Math.min(16, cell()), height: Math.min(16, cell()) }}
            tint={selected() === id || group() && spot === current() ? accent.onButton : palette.ink} />}
        </view>) :
        <view class="w-full h-full items-center justify-center" onClick={() => place(spot)}>
          <image class="size-4" src={symbol("list-add")} tint={palette.quiet} fit="contain" />
        </view>}
    </view>;
  }

  function preset(key: PresetName, label: string) {
    const next = () => presetArrangement(key, draft());
    const chosen = () => sameArrangement(next(), arrangement()) && (!PRESETS[key].style || PRESETS[key].style === style());
    return <view class="rounded-full px-3 py-2 text-[13px] font-medium hover:bg-fill-12"
      style={() => ({ background: chosen() ? palette.plate : undefined })}
      onClick={() => {
        setDraft(next());
        setStyle(PRESETS[key].style ?? style());
      }}>{label}</view>;
  }

  return <layer class="w-full h-full items-center justify-center" place={() => ({
    output: display()!.id, level: "top", width: 656, height: 460, exclusiveZone: 0, keyboard: "exclusive",
  })} onKey={key => {
    const direction = arrows[key.key];
    if (key.key === "Escape") close();
    else if (key.key === "Return") save();
    else if (key.key === "Tab" || key.key === "ISO_Left_Tab") {
      const ids = arrangement().flatMap(island => island.elements);
      select(ids[(ids.indexOf(selected()) + (key.shift ? -1 : 1) + ids.length) % ids.length]!);
    } else if (direction) {
      set(group() || key.shift ? stepIsland(arrangement(), current(), direction, targets, joined())
        : stepElement(arrangement(), selected(), direction, targets, false, false));
    }
  }}>
    <view class="flex-col items-center gap-3 p-4 rounded-3xl glass bg-glass text-ink w-full h-full">
      <view class="items-center gap-2">
        {preset("classic", t("home-arrange-classic"))}
        {preset("centered", t("home-centered"))}
        {preset("mac", t("home-arrange-split"))}
        {preset("side", t("home-arrange-side"))}
      </view>
      <view class="items-center justify-center overflow-hidden rounded-2xl shrink-0 bg-fill-6" style={{ width: frame.width, height: frame.height }}>
        <view class="items-center flex-col gap-2">
          <view class="text-base font-medium">{() => name(selected())}</view>
          <view class="text-[13px] text-quiet">{t("home-arrange-keys")}</view>
          <view class="rounded-full px-3 py-2 text-[13px] font-medium hover:bg-fill-12"
            style={() => ({ background: group() ? accent.button : palette.plate, color: group() ? accent.onButton : palette.ink })}
            onClick={() => together(!group())}>{t("home-arrange-group")}</view>
        </view>
        {targets.map(box => <Slot box={box} />)}
      </view>
      <view class="w-full items-center justify-end gap-2 text-[13px] font-medium">
        <view class="rounded-full px-4 py-2 hover:bg-fill-12" onClick={close}>{t("home-cancel")}</view>
        <view class="rounded-full px-4 py-2" style={{ background: accent.button, color: accent.onButton }} onClick={save}>{t("home-done")}</view>
      </view>
    </view>
  </layer>;
}
