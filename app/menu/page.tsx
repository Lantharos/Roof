import type { Style } from "@lantharos/adler";

import { t } from "../i18n/index.ts";
import { choices, isGroup, type MenuAction, type MenuEntry, type MenuGroup } from "./entries.ts";
import { glyph, Row, Separator } from "./row.tsx";

export interface PageProps {
  style: Style;
  entries: MenuEntry[];
  nested: boolean;
  lit: () => number;
  onChoose: (entry: MenuAction | MenuGroup) => void;
  onBack: () => void;
}

export function Page(props: PageProps) {
  const items = choices(props.entries);
  const checks = items.some((entry) => !isGroup(entry) && entry.checked != null);
  const icons = items.some((entry) => entry.icon);
  let index = props.nested ? 1 : 0;
  const body = props.entries.map((entry) => {
    if (entry === "separator") return <Separator />;
    const at = index++;
    const leading = [
      ...(checks ? [!isGroup(entry) && entry.checked ? glyph("object-select") : null] : []),
      ...(icons ? [entry.icon ?? null] : []),
    ];
    return (
      <Row
        label={entry.label}
        detail={isGroup(entry) ? undefined : entry.detail}
        enabled={entry.enabled !== false}
        lit={() => props.lit() === at}
        leading={leading}
        trailing={isGroup(entry) ? "go-next" : undefined}
        onClick={() => props.onChoose(entry)}
      />
    );
  });
  return (
    <view style={props.style}>
      {props.nested && [<Row label={t("context-menu-back")} enabled lit={() => props.lit() === 0} leading={[glyph("go-previous")]} onClick={props.onBack} />, <Separator />]}
      {body}
    </view>
  );
}
