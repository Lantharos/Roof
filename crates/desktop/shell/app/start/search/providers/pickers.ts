import { after } from "@lantharos/adler";
import { t } from "../../../../../../../app/i18n/index.ts";
import { clipboardEntries, copyEmoji, copyEntry, emojiMatches, insertEmoji, pasteEntry, type ClipboardEntry } from "../../../pickers/index.ts";
import { closeStart } from "../../state.ts";
import { symbolIcon } from "../icons.ts";
import type { Ranked, SearchItem } from "../item.ts";
import { fold, rank, searchable, type Query } from "../ranking.ts";

const line = (text: string) => text.trim().replace(/\s+/g, " ").slice(0, 120);
const dismiss = (run: () => void) => () => { closeStart(); after(180, run); };

function clip(entry: ClipboardEntry): SearchItem {
  const activate = dismiss(() => pasteEntry(entry));
  return {
    key: "clipboard:" + entry.id, icon: symbolIcon("edit-paste"),
    title: entry.kind === "text" ? line(entry.text) : t("clipboard-image", { width: entry.width, height: entry.height }),
    description: t("gust-search-clipboard-text"), activate,
    preview: entry.kind === "text" ? { text: entry.text } : { src: entry.src },
    menu: () => [
      { label: t("clipboard-paste"), run: activate },
      { label: t("clipboard-copy"), run: dismiss(() => copyEntry(entry)) },
    ],
  };
}

export function clipboard(search: Query): Ranked[] {
  const entries = clipboardEntries();
  if (t("gust-search-clipboard-keywords").split(",").some(word => fold(word.trim()).startsWith(search.text)))
    return entries.slice(0, 3).map((entry, i) => ({ item: clip(entry), score: 3.5 + i / 100 }));
  const texts = entries.flatMap(entry => entry.kind === "text" ? [searchable({ entry }, String(entry.id), line(entry.text), [])] : []);
  return rank(texts, search, 1.5, () => 0).slice(0, 3).map(({ entry, score }) => ({ item: clip(entry.entry), score }));
}

export function emoji(search: Query): Ranked[] {
  if (search.text.length < 3) return [];
  return emojiMatches(search.text, 4).map(({ name, text }, i) => {
    const activate = dismiss(() => insertEmoji(text));
    return { score: 3.6 + i / 100, item: {
      key: "emoji:" + text, title: name, description: "", icon: symbolIcon("face-smile"), preview: { glyph: text }, activate,
      menu: () => [
        { label: t("gust-search-emoji-insert"), run: activate },
        { label: t("clipboard-copy"), run: dismiss(() => copyEmoji(text)) },
      ],
    } };
  });
}
