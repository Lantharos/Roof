import { createMemo, createSignal, For, spawn, untrack, type Style } from "@lantharos/adler";
import { t } from "../../../../../app/i18n/index.ts";
import { desktopMenu } from "./menu.tsx";
import { selection } from "./selection.ts";
import { palette } from "../../../../../app/palette.ts";
import { Glyph } from "../glyph.tsx";
import { controls } from "../extensions/state.ts";
import { apply, home, pref, primary, type File } from "./state.ts";

type Spot = { x: number; y: number };
type Item = Spot & File & { width: number; height: number; size: number };

function files() {
  const data = home()?.files;
  if (!data || !pref("desktop/icons")) return [];
  const result: File[] = [];
  if (pref("desktop/home", true)) result.push({ uri: data.home, kind: "user-home", name: t("home-folder"), group: "special", modified: 0 });
  if (pref("desktop/trash", true)) result.push({ uri: "trash:///", kind: "user-trash", name: t("home-trash"), group: "special", modified: 0 });
  const sorted = pref("desktop/sort", "name");
  return result.concat(data.entries.filter(file => file.group === "files" || pref("desktop/" + file.group, true))
    .sort((a, b) => (sorted === "kind" ? a.kind.localeCompare(b.kind) : sorted === "modified" ? b.modified - a.modified : 0)
      || a.name.localeCompare(b.name, undefined, { numeric: true })));
}

type Positions = Record<string, [number, number]>;
const places = () => JSON.parse(String(pref("desktop/places", "{}"))) as Record<string, Positions>;
function connector() {
  const screen = primary()!;
  return screen.name + "@" + screen.width + "x" + screen.height;
}
function remember(file: File, point: Spot) {
  const all = places();
  const key = connector();
  all[key] = { ...all[key], [file.uri]: [point.x, point.y] };
  apply({ "desktop/places": JSON.stringify(all) });
}
const free = () => pref("desktop/arrangement") === "free";
const geometry = createMemo(() => JSON.stringify([
  home()?.files, home()?.prefs, primary(), (controls() ?? []).filter(item => item.kind === "widget").map(item => item.box),
]));
const icons = createMemo(() => {
  geometry();
  return untrack(layout);
});

function layout(): Item[] {
  const screen = primary();
  if (!screen) return [];
  const widgets = (controls() ?? []).flatMap(item => item.kind === "widget" && item.box?.output === screen.id ? [item.box] : []);
  const { work } = screen;
  const saved = free() ? places()[connector()] ?? {} : {};
  const size = pref("desktop/size");
  const grid = size === "small" ? 32 : size === "large" ? 60 : 44;
  const width = grid + 54;
  const height = grid + 48;
  const items: Item[] = [];
  const left = work.x + 10;
  const top = work.y + 10;
  const right = work.x + work.width - width - 10;
  const bottom = work.y + work.height - height - 10;
  const fits = (x: number, y: number) => !widgets.some(box =>
    x + width > box.left && x < box.left + box.width && y + height > box.top && y < box.top + box.height)
    && !items.some(item => Math.abs(item.x - x) < width && Math.abs(item.y - y) < height);
  let x = left;
  let y = top;
  for (const file of files().sort((a, b) => Number(!!saved[b.uri]) - Number(!!saved[a.uri]))) {
    const pair = saved[file.uri];
    const place = pair && { x: pair[0], y: pair[1] };
    const item = { ...file, width, height, size: grid };
    if (place && place.x >= left && place.y >= top && place.x <= right && place.y <= bottom && fits(place.x, place.y)) {
      items.push({ ...item, ...place });
      continue;
    }
    while (x <= right && !fits(x, y)) {
      y += height;
      if (y > bottom) { y = top; x += width; }
    }
    if (x > right) break;
    items.push({ ...item, x, y });
  }
  return items;
}

function glyph(file: File) {
  if (file.group === "special") return file.kind;
  if (file.group === "drives") return "drive-harddisk";
  if (file.group === "network") return "folder-remote";
  if (file.kind === "folder") return "folder";
  if (["jpg", "png", "webp", "jpeg", "svg"].includes(file.kind)) return "image-x-generic";
  return "text-x-generic";
}

export function iconSelection(rename: (file: File) => void) {
  return selection(icons, rename);
}
type Selection = ReturnType<typeof iconSelection>;

function Icon({ current, chosen }: { current: () => Item; chosen: Selection }) {
  const menu = desktopMenu(primary()!.id, () => [
    { label: t("home-open"), run: chosen.launch },
    ...(current().group === "files" ? [
      { label: t("gust-search-cut"), run: () => chosen.copy(true) },
      { label: t("gust-search-copy"), run: () => chosen.copy() },
      { label: t("desktop-icons-duplicate"), run: () => chosen.paste(true) },
    ] : []),
    ...(current().group === "files" && chosen.selected().length === 1 ? [{ label: t("home-rename"), run: chosen.rename }] : []),
    ...(current().group === "files" ? [{ label: t("home-move-trash"), run: chosen.trash }] : []),
    ...(["drives", "network"].includes(current().group) ? [{
      label: t("home-disconnect"), run: () => spawn("gio", "mount", "-u", current().uri),
    }] : []),
  ]);
  const [drag, setDrag] = createSignal<Spot | undefined>(undefined);
  const selected = () => chosen.selected().includes(current().uri);
  const context = (x: number, y: number) => {
    if (!selected()) chosen.select([current().uri]);
    menu.open(x + current().x, y + current().y);
  };
  const style = (): Style => {
    const { x, y, width, height } = current();
    const point = drag() ?? { x, y };
    return { width, height, background: selected() ? palette.plate : undefined, inset: [point.y, null, null, point.x] };
  };
  const move = {
    move(dx: number, dy: number) {
      const { x, y, width, height } = current();
      const area = primary()!.work;
      setDrag({
        x: Math.max(area.x + 10, Math.min(area.x + area.width - width - 10, x + dx)),
        y: Math.max(area.y + 10, Math.min(area.y + area.height - height - 10, y + dy)),
      });
    },
    end() {
      if (drag()) remember(current(), drag()!);
      setDrag(undefined);
    },
  };
  return <view class="absolute flex-col items-center justify-center rounded-xl hover:bg-fill-14 gap-1" style={style}
    onClick={() => chosen.click(current().uri)} onMenu={context} onDrag={free() ? move : undefined}
    onFiles={["folder", "user-home", "user-trash"].includes(current().kind) || ["drives", "network"].includes(current().group) ? {
      drop(uris) {
        if (uris.length === 0 || uris.includes(current().uri)) return;
        if (current().kind === "user-trash") spawn("gio", "trash", "--", ...uris);
        else spawn("gio", "copy", "--interactive", "--", ...uris, current().uri);
      },
    } : undefined}
    givesFiles={free() ? undefined : () => ({ uris: selected() ? chosen.selected() : [current().uri] })}>
    <Glyph name={glyph(current())} size={current().size} tint="#ffffff" />
    <view class="rounded-lg py-0.5 px-1.5" style={{ background: "#00000060", maxWidth: current().width }}>
      <view class="truncate text-[13px]" style={{ color: "#ffffff" }}>{() => current().name}</view>
    </view>
    {menu.layer}
  </view>;
}

export function Icons({ chosen }: { chosen: Selection }) {
  return <>
    <For each={icons} by={item => item.uri + item.size + free()}>{item => <Icon current={item} chosen={chosen} />}</For>
    {() => {
      const box = chosen.rectangle();
      return box && <view class="absolute bg-fill-20 border border-ink/10 rounded-lg"
        style={{ inset: [box.top, null, null, box.left], width: box.width, height: box.height }} />;
    }}
  </>;
}
