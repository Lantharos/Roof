import { createSignal, type Key } from "@lantharos/adler";
import { t } from "../../../../../../app/i18n/index.ts";
import { clipboardText, copyText } from "../../pickers/index.ts";
import { query, renaming, setCategory, setHighlighted, setQuery, setRenaming, setScrolled } from "../state.ts";

const [selected, select] = createSignal(false);
const current = () => renaming() ?? query();
export const selecting = () => !!current() && selected();

export function editName(name: string | null) {
  setRenaming(name);
  select(name !== null);
}

function replace(text: string) {
  select(false);
  if (renaming() !== null) {
    setRenaming([...text].slice(0, 80).join(""));
    return;
  }
  setQuery(text);
  setCategory("all");
  setHighlighted(text ? 0 : -1);
  setScrolled(0);
}

function insert(text: string) {
  replace((selecting() ? "" : current()) + text);
}

function copied() {
  return clipboardText()?.replace(/\s+/g, " ") ?? "";
}

function copy(cut: boolean) {
  if (!selecting()) return;
  copyText(current());
  if (cut) replace("");
}

export function editEntries() {
  return [
    { label: t("gust-search-cut"), enabled: selecting(), run: () => copy(true) },
    { label: t("gust-search-copy"), enabled: selecting(), run: () => copy(false) },
    { label: t("gust-search-paste"), enabled: !!copied(), run: () => insert(copied()) },
    { label: t("gust-search-select-all"), enabled: !!current(), run: () => select(true) },
  ];
}

export function editText(key: Key) {
  if (key.ctrl) {
    if (key.key === "a") select(true);
    if (key.key === "c" || key.key === "x") copy(key.key === "x");
    if (key.key === "v" && copied()) insert(copied());
  } else if ((key.key === "BackSpace" || key.key === "Delete") && selecting()) replace("");
  else if (key.key === "BackSpace") replace([...current()].slice(0, -1).join(""));
  else if (key.key === "End" || key.key === "Right") select(false);
  else if (key.text && key.text >= " " && !key.alt && !key.logo) insert(key.text);
}
