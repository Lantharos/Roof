import { createMemo, open } from "@lantharos/adler";
import { feed, spawn } from "@lantharos/adler/shell";
import { t } from "../../../../../../../app/i18n/index.ts";
import { copyText } from "../../../pickers/index.ts";
import { closeStart } from "../../state.ts";
import { access } from "../access.ts";
import { symbolIcon } from "../icons.ts";
import type { Ranked, SearchItem } from "../item.ts";
import { rank, searchable, type Query } from "../ranking.ts";

const names = feed<{ query: string; found: [string, boolean, number][] }>("file-names");
const mentions = feed<{ query: string; found: [string, string][] }>("file-contents");
const recent = feed<string[]>("recent-files");
const base = (path: string) => path.slice(path.lastIndexOf("/") + 1);
const indexed = createMemo(() => (recent() ?? []).map(path => searchable({ path }, "file:" + path, base(path), [])));

function location(path: string) {
  const dir = path.slice(0, path.lastIndexOf("/"));
  const home = access()?.home;
  return home && (dir === home || dir.startsWith(home + "/")) ? "~" + dir.slice(home.length) : dir;
}

function item(path: string, folder: boolean, description = location(path)): SearchItem {
  const uri = "file://" + path.split("/").map(encodeURIComponent).join("/");
  const activate = () => { closeStart(); open(uri); };
  const reveal = folder ? undefined : () => {
    closeStart();
    spawn("busctl", "--user", "call", "org.freedesktop.FileManager1", "/org/freedesktop/FileManager1",
      "org.freedesktop.FileManager1", "ShowItems", "ass", "1", uri, "");
  };
  const copy = () => { closeStart(); copyText(path); };
  const image = /\.(png|jpe?g|gif|webp|avif|svg)$/i.test(path);
  return {
    key: "file:" + path, title: base(path), description, activate, reveal,
    icon: symbolIcon(folder ? "folder" : image ? "image-x-generic" : "text-x-generic"),
    menu: () => [
      { label: t("gust-open"), run: activate },
      ...(reveal ? [{ label: t("gust-search-file-reveal"), run: reveal }] : []),
      { label: t("gust-search-file-copy-path"), run: copy },
    ],
  };
}

export function files(text: string, search: Query) {
  const ranked: Ranked[] = rank(indexed(), search, 0.6, () => 0).slice(0, 6)
    .map(({ entry, score }) => ({ item: item(entry.path, false), score }));
  const seen = new Set(ranked.map(hit => hit.item.key));
  const matches = names();
  if (matches?.query === text) for (const [path, folder, score] of matches.found) {
    if (ranked.length >= 6) break;
    if (seen.has("file:" + path)) continue;
    seen.add("file:" + path);
    ranked.push({ item: item(path, folder), score: score + 0.8 });
  }
  const contents = mentions();
  const snippets = contents?.query === text ? contents.found.filter(([path]) => !seen.has("file:" + path))
    .slice(0, 4).map(([path, text]) => item(path, false, text)) : [];
  return { ranked, snippets };
}
