import type { Child } from "@lantharos/adler";

import { t } from "../i18n/index.ts";
import { choices, isGroup, type MenuAction, type MenuEntry, type MenuGroup } from "./entries.ts";
import { glyph, Row, Separator } from "./row.tsx";

export interface PageProps {
  submenu?: (index: number) => Child;
  entries: MenuEntry[];
  nested: boolean;
  lit: () => number;
  onChoose: (entry: MenuAction | MenuGroup, index: number) => void;
  onBack: () => void;
}

export function Page(props: PageProps) {
  const submenu = props.submenu;
  const items = choices(props.entries);
  const icons = items.some((entry) => entry.icon);
  let index = props.nested ? 1 : 0;
  const body = props.entries.map((entry) => {
    if (entry === "separator") return <Separator />;
    const at = index++;
    return (
      <Row
        label={entry.label}
        detail={isGroup(entry) ? undefined : entry.detail}
        enabled={entry.enabled !== false}
        lit={() => props.lit() === at}
        leading={icons ? entry.icon ?? null : undefined}
        trailing={isGroup(entry) ? "go-next" : entry.checked ? "object-select" : undefined}
        onClick={() => props.onChoose(entry, at)}
        submenu={isGroup(entry) && submenu ? () => submenu(at) : undefined}
      />
    );
  });
  return (
    <view class="flex-col gap-0.5">
      {props.nested && [<Row label={t("context-menu-back")} enabled lit={() => props.lit() === 0} leading={glyph("go-previous")} onClick={props.onBack} />, <Separator />]}
      {body}
    </view>
  );
}
