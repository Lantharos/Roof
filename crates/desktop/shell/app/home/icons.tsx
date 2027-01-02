import { createMemo, For, forgetImage, onCleanup, symbol, untrack, type Style } from "@lantharos/adler";
import { post, spawn } from "@lantharos/adler/shell";
import { t } from "../../../../../app/i18n/index.ts";
import { desktopMenu } from "./menu.tsx";
import { selection } from "./selection.ts";
import { palette } from "../../../../../app/look/palette.ts";
import { Glyph } from "../glyph.tsx";
import { controls } from "../extensions/state.ts";
import { fileActions } from "./actions.tsx";
import { arrange, remember, type Item } from "./places.ts";
import { home, pref, screens, type File } from "./state.ts";

function files() {
  const data = home()?.files;
  if (!data || !pref("desktop/icons")) return [];
  const result: File[] = [];
  if (pref("desktop/home", true)) result.push({ uri: data.home, kind: "user-home", name: t("home-folder"), group: "special", modified: 0 });
  if (pref("desktop/trash", true)) result.push({ uri: "trash:///", kind: "user-trash", name: t("home-trash"), group: "special", modified: 0 });
  const sorted = pref("desktop/sort", "name");
  const names = new Intl.Collator(undefined, { numeric: true });
  return result.concat(data.entries.filter(file => file.group === "files" || pref("desktop/" + file.group, true))
    .sort((a, b) => (sorted === "kind" ? a.kind.localeCompare(b.kind) : sorted === "modified" ? b.modified - a.modified : 0)
      || names.compare(a.name, b.name)));
}

const boxes = createMemo(() => JSON.stringify((controls() ?? []).filter(item => item.kind === "widget").map(item => item.box)));
const geometry = createMemo(() => pref("desktop/icons") && JSON.stringify([home()?.files, home()?.prefs, screens(), boxes()]));
const icons = createMemo(() => {
  geometry();
  return untrack(() => arrange(files()));
});
export function dropped(output: number, uris: string[], x: number, y: number) {
  const known = new Set(icons().map(item => item.uri));
  const moved = uris.filter(uri => known.has(uri));
  const first = icons().find(item => item.uri === moved[0]);
  if (first) remember(moved, { output, x: x - first.width / 2, y: y - first.height / 2 });
  return uris.filter(uri => !known.has(uri));
}

function moveInto(folder: Item, uris: string[]) {
  const group = new Map(icons().map(item => [item.uri, item.group]));
  const local = folder.group === "files" || folder.kind === "user-home";
  const moved = local ? uris.filter(uri => group.get(uri) === "files") : [];
  const copied = uris.filter(uri => !moved.includes(uri) && (group.get(uri) ?? "files") === "files");
  if (moved.length) post("desktop-transfer", { folder: folder.uri, uris: moved, cut: true });
  if (copied.length) post("desktop-transfer", { folder: folder.uri, uris: copied, cut: false });
}

function glyph(file: File) {
  if (file.group === "special") return file.kind;
  if (file.group === "drives") return "drive-harddisk";
  if (file.group === "network") return "folder-remote";
  if (file.kind === "folder") return "folder";
  return file.symbols?.find(name => symbol(name)) ?? "text-x-generic";
}

export function iconSelection(output: number, rename: (file: File) => void) {
  const items = createMemo(() => icons().filter(item => item.output === output));
  return { ...selection(output, items, rename), items };
}
type Selection = ReturnType<typeof iconSelection>;

function Icon({ current, chosen }: { current: () => Item; chosen: Selection }) {
  const actions = fileActions(current, current().output, chosen.selected);
  const menu = desktopMenu(current().output, () => [
    { label: t("home-open"), run: chosen.launch },
    ...actions.entries(),
    ...(current().group === "files" ? [
      { label: t("gust-search-cut"), run: () => chosen.copy(true) },
      { label: t("gust-search-copy"), run: () => chosen.copy() },
      { label: t("desktop-icons-duplicate"), run: () => chosen.paste(true) },
    ] : []),
    ...(current().group === "files" && chosen.selected().length === 1 ? [{ label: t("home-rename"), run: chosen.rename }] : []),
    ...(current().group === "files" ? [{ label: t("home-move-trash"), run: chosen.trash }] : []),
  ]);
  const selected = () => chosen.selected().includes(current().uri);
  const context = (x: number, y: number) => {
    if (!selected()) chosen.select([current().uri]);
    actions.load();
    menu.open(x + current().x, y + current().y);
  };
  const style = (): Style => {
    const { x, y, width, height } = current();
    return { width, height, background: selected() ? palette.plate : undefined, inset: [y, null, null, x] };
  };
  return <view class="absolute flex-col items-center justify-center rounded-xl hover:bg-fill-14 gap-1" style={style}
    onClick={() => chosen.click(current().uri)} onMenu={context}
    onFiles={["folder", "user-home", "user-trash"].includes(current().kind) || ["drives", "network"].includes(current().group) ? {
      drop(uris) {
        if (uris.length === 0 || uris.includes(current().uri)) return;
        if (current().kind === "user-trash") spawn("gio", "trash", "--", ...uris);
        else moveInto(current(), uris);
      },
    } : undefined}
    givesFiles={() => ({ uris: selected() ? chosen.selected() : [current().uri] })}>
    <Artwork current={current} />
    {menu.layer}
    {actions.dialog}
  </view>;
}

function Thumbnail({ path, size }: { path: string; size: number }) {
  onCleanup(() => forgetImage(path));
  return <image src={path} class="rounded-lg shrink-0" style={{ width: size, height: size }} fit="contain" />;
}

function Artwork({ current }: { current: () => Item }) {
  const picture = createMemo(() => current().thumbnail && current().modified + ":" + current().thumbnail);
  const drawing = createMemo(() => glyph(current()));
  return <>
    {() => picture()
      ? <Thumbnail path={untrack(current).thumbnail!} size={untrack(current).size} />
      : <Glyph name={drawing()} size={untrack(current).size} tint="#ffffff" />}
    <view class="rounded-lg py-0.5 px-1.5" style={{ background: "#00000060", maxWidth: current().width }}>
      <view class="truncate text-[13px]" style={{ color: "#ffffff" }}>{() => current().name}</view>
    </view>
  </>;
}

export function Icons({ chosen }: { chosen: Selection }) {
  return <>
    <For each={chosen.items} by={item => item.uri + item.size}>{item => <Icon current={item} chosen={chosen} />}</For>
    {() => {
      const box = chosen.rectangle();
      return box && <view class="absolute bg-fill-20 border border-ink/10 rounded-lg"
        style={{ inset: [box.top, null, null, box.left], width: box.width, height: box.height }} />;
    }}
  </>;
}
