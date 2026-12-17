import { createMemo, createSignal, For, spawn, untrack, type Style } from "@lantharos/adler";
import { t } from "../../../../../app/i18n/index.ts";
import { desktopMenu } from "./menu.tsx";
import { selection } from "./selection.ts";
import { palette } from "../../../../../app/palette.ts";
import { Glyph } from "../glyph.tsx";
import { controls } from "../extensions/state.ts";
import { arrange, dragged, free, remember, type Item, type Spot } from "./places.ts";
import { home, pref, screens, type File } from "./state.ts";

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

const geometry = createMemo(() => JSON.stringify([
  home()?.files, home()?.prefs, screens(), (controls() ?? []).filter(item => item.kind === "widget").map(item => item.box),
]));
const icons = createMemo(() => {
  geometry();
  return untrack(() => arrange(files()));
});
const [dragging, showDrag] = createSignal<{ item: Item; spot: Spot } | undefined>(undefined);

export function dropped(output: number, uris: string[]) {
  const known = new Set(icons().map(item => item.uri));
  const moved = uris.filter(uri => known.has(uri));
  remember(moved, { output, x: 10, y: 10 });
  return uris.filter(uri => !known.has(uri));
}

function glyph(file: File) {
  if (file.group === "special") return file.kind;
  if (file.group === "drives") return "drive-harddisk";
  if (file.group === "network") return "folder-remote";
  if (file.kind === "folder") return "folder";
  if (["jpg", "png", "webp", "jpeg", "svg"].includes(file.kind)) return "image-x-generic";
  return "text-x-generic";
}

export function iconSelection(output: number, rename: (file: File) => void) {
  const items = createMemo(() => icons().filter(item => item.output === output));
  return { ...selection(output, items, rename), items };
}
type Selection = ReturnType<typeof iconSelection>;

function Icon({ current, chosen }: { current: () => Item; chosen: Selection }) {
  const menu = desktopMenu(current().output, () => [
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
    const point = drag() ?? current();
    if (point.output !== current().output) return { width, height, opacity: 0, inset: [y, null, null, x] };
    return { width, height, background: selected() ? palette.plate : undefined, inset: [point.y, null, null, point.x] };
  };
  const move = {
    move(dx: number, dy: number) {
      const item = current();
      const spot = dragged(item, dx, dy);
      setDrag(spot);
      showDrag(spot.output !== item.output ? { item, spot } : undefined);
    },
    end() {
      if (drag()) remember([current().uri], drag()!);
      showDrag(undefined);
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
    <Artwork current={current} />
    {menu.layer}
  </view>;
}

function Artwork({ current }: { current: () => Item }) {
  return <>
    <Glyph name={glyph(current())} size={current().size} tint="#ffffff" />
    <view class="rounded-lg py-0.5 px-1.5" style={{ background: "#00000060", maxWidth: current().width }}>
      <view class="truncate text-[13px]" style={{ color: "#ffffff" }}>{() => current().name}</view>
    </view>
  </>;
}

export function Icons({ output, chosen }: { output: number; chosen: Selection }) {
  return <>
    <For each={chosen.items} by={item => item.uri + item.size + free()}>{item => <Icon current={item} chosen={chosen} />}</For>
    {() => {
      const moving = dragging();
      if (!moving || moving.spot.output !== output) return;
      const { item, spot } = moving;
      return <view class="absolute flex-col items-center justify-center gap-1" style={{
        width: item.width, height: item.height, inset: [spot.y, null, null, spot.x],
      }}><Artwork current={() => item} /></view>;
    }}
    {() => {
      const box = chosen.rectangle();
      return box && <view class="absolute bg-fill-20 border border-ink/10 rounded-lg"
        style={{ inset: [box.top, null, null, box.left], width: box.width, height: box.height }} />;
    }}
  </>;
}
