import { createSignal, createEffect, createMemo, For, onCleanup, open, peek, spawn } from "@lantharos/adler";
import { t } from "../../../../../app/i18n/index.ts";
import { naming } from "./name.tsx";
import { desktopMenu } from "./menu.tsx";
import { openWidgets } from "../extensions/widgets/picker.tsx";
import { Arrange } from "./arrange.tsx";
import { Customise } from "./customise.tsx";
import { iconSelection, Icons } from "./icons.tsx";
import { apply, change, customise, editing, home, pref, primary, screens } from "./state.ts";

function Desktop({ output }: { output: number }) {
  const name = naming(output);
  const chosen = iconSelection(name.show);
  const main = createMemo(() => primary()?.id === output);
  const folder = () => home()?.files?.folder;
  const entries = () => [
    { label: t("home-customise"), run: () => customise("", output) },
    { label: t("widgets-add"), run: () => openWidgets(output) },
    { label: t("home-icons"), checked: !!pref("desktop/icons"), run: () => apply({ "desktop/icons": !pref("desktop/icons") }) },
    { label: t("gust-search-paste"), enabled: chosen.canPaste(), run: () => chosen.paste() },
    { label: t("home-new-folder"), enabled: !!folder(), run: () => name.show("new") },
    { label: t("home-open-folder"), enabled: !!folder(), run: () => open(folder()!) },
  ];
  const menu = desktopMenu(output, entries);
  return <layer class="relative w-full h-full" place={() => ({
    output, level: "bottom", anchor: ["top", "left", "bottom", "right"], width: 0, height: 0, exclusiveZone: -1,
    keyboard: "onDemand",
  })} onKey={key => { if (key.key === "Escape" && editing()) change("cancel"); else if (main()) chosen.key(key); }}>
    <view class="absolute inset-0" onMenu={menu.open} onClick={chosen.clear} onDrag={chosen.drag} onFiles={{ drop(uris) {
      const path = folder();
      if (path && uris.length) spawn("gio", "copy", "--interactive", "--", ...uris, path);
    } }} />
    {() => main() && <Icons chosen={chosen} />}
    {menu.layer}
    {name.dialog}
  </layer>;
}

export function Home() {
  const [arranging, arrange] = createSignal(false);
  createEffect(() => {
    if (editing()) {
      peek(true);
      onCleanup(() => { arrange(false); peek(false); });
    }
  });
  return <>
    <For each={screens} by={screen => screen.id}>
      {screen => <Desktop output={screen().id} />}
    </For>
    {() => editing() && !arranging() && <Customise arrange={() => arrange(true)} />}
    {() => editing() && arranging() && <Arrange close={() => arrange(false)} />}
  </>;
}
