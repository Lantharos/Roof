import { t } from "../../../../../../app/i18n/index.ts";
import { folderLine, searchLine, setRenaming } from "../state.ts";

export function editName(name: string | null) {
  if (name !== null) folderLine.set(name, true);
  setRenaming(name !== null);
}

export function editEntries() {
  return [
    { label: t("gust-search-cut"), enabled: searchLine.selecting(), run: searchLine.cut },
    { label: t("gust-search-copy"), enabled: searchLine.selecting(), run: searchLine.copy },
    { label: t("gust-search-paste"), enabled: !!searchLine.pasted(), run: searchLine.paste },
    { label: t("gust-search-select-all"), enabled: !!searchLine.text(), run: searchLine.selectAll },
  ];
}
