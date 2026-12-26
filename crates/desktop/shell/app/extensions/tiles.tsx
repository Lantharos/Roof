import { createMemo, For } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { MenuItem, MenuSeparator, ToggleMenu } from "../panels/quick/menu.tsx";
import { Slider } from "../panels/quick/slider.tsx";
import type { TileSpec } from "../panels/quick/tiles.tsx";
import { act, controls, type Control } from "./state.ts";

const toggles = createMemo(() => new Map((controls() ?? []).filter(item => item.kind === "toggle").map(item => [item.extension, item])));
const extensions = createMemo(() => JSON.stringify([...toggles().keys()]));

function kindOf(entry: NonNullable<Control["menu"]>[number]) {
  return entry.separator ? "separator" : entry.fraction !== undefined ? "slider" : "item";
}

function ExtensionMenu({ item }: { item: () => Control }) {
  const entries = () => (item().menu ?? []).map((entry, index) => ({ ...entry, kind: kindOf(entry), index }));
  return <ToggleMenu icon={item().icon} title={item().title} on={() => item().checked}>
    <For each={entries} by={entry => entry.kind + entry.index}>
      {entry => {
        const run = (value?: number) => act(item().control, entry().action, value);
        switch (entry().kind) {
          case "separator": return <MenuSeparator />;
          case "slider": return <view class="flex-col px-2.5">
            <view class="text-sm text-ink">{() => entry().label}</view>
            <Slider label={() => entry().label} value={() => entry().fraction ?? 0} set={run} />
          </view>;
          default: return <MenuItem label={() => entry().settings ? t("quick-settings-tile-settings") : entry().label}
            checked={() => !!entry().checked} run={() => run()} />;
        }
      }}
    </For>
  </ToggleMenu>;
}

function tileOf(extension: string): TileSpec {
  let last = toggles().get(extension)!;
  const item = () => (last = toggles().get(extension) ?? last);
  const menu = () => <ExtensionMenu item={item} />;
  return {
    id: extension,
    title: () => item().title,
    name: () => item().title,
    subtitle: () => item().subtitle ?? "",
    icon: () => item().icon,
    checked: () => item().checked,
    shown: () => true,
    press: () => act(item().control),
    get menu() {
      return item().menu?.length ? menu : undefined;
    },
    settings: "extensions/" + extension,
  };
}

let known = new Map<string, TileSpec>();
export const extensionTiles = createMemo(() => {
  known = new Map((JSON.parse(extensions()) as string[]).map(extension => [extension, known.get(extension) ?? tileOf(extension)]));
  return [...known.values()];
});
