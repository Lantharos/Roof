import { t } from "../../../../../app/i18n/index.ts";
import { MenuItem, MenuSeparator, ToggleMenu } from "../panels/quick/menu.tsx";
import { Slider } from "../panels/quick/slider.tsx";
import { act, controls, type Control } from "./state.ts";

function ExtensionMenu({ item }: { item: Control }) {
  const tile = () => controls()?.find(entry => entry.control === item.control);
  return <ToggleMenu icon={item.icon} title={item.title} on={() => !!tile()?.checked}>
    {() => tile()?.menu?.map(entry => {
      if (entry.separator) return <MenuSeparator />;
      const run = (value?: number) => act(item.control, entry.action, value);
      if (entry.fraction !== undefined) return <view class="flex-col px-2.5">
        <view class="text-sm text-ink">{entry.label}</view>
        <Slider value={() => entry.fraction!} set={run} />
      </view>;
      return <MenuItem label={() => entry.settings ? t("quick-settings-tile-settings") : entry.label}
        checked={() => !!entry.checked} run={() => run()} />;
    })}
  </ToggleMenu>;
}

export const extensionTiles = () => (controls() ?? []).filter(item => item.kind === "toggle").map(item => ({
  id: item.extension,
  title: () => item.title,
  name: () => item.title,
  subtitle: () => item.subtitle ?? "",
  icon: () => item.icon,
  checked: () => item.checked,
  shown: () => true,
  press: () => act(item.control),
  menu: item.menu?.length ? () => <ExtensionMenu item={item} /> : undefined,
  settings: "extensions/" + item.extension,
}));
