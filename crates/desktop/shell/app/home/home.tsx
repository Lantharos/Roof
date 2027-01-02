import { boardShown } from "../windows/board.ts";
import { openSettings } from "../panels/quick/state.ts";
import { createEffect, For, open, untrack } from "@lantharos/adler";
import { feed, post } from "@lantharos/adler/shell";
import { t } from "../../../../../app/i18n/index.ts";
import { unrestricted } from "../start/search/access.ts";
import { remember } from "./places.ts";
import { naming } from "./name.tsx";
import { desktopMenu } from "./menu.tsx";
import { openWidgets } from "../extensions/widgets/picker.tsx";
import { dropped, iconSelection, Icons } from "./icons.tsx";
import { apply, home, pref, screens } from "./state.ts";

function Desktop({ output }: { output: number }) {
  const name = naming(output);
  const chosen = iconSelection(output, name.show);
  const folder = () => home()?.files?.folder;
  let point: [number, number] = [0, 0];
  const entries = () => [
    { label: t("home-appearance"), run: () => openSettings("appearance") },
    { label: t("widgets-add-menu"), run: () => openWidgets(output) },
    { label: t("home-icons"), checked: !!pref("desktop/icons"), run: () => apply({ "desktop/icons": !pref("desktop/icons") }) },
    { label: t("gust-search-paste"), enabled: chosen.canPaste(), run: () => chosen.paste() },
    { label: t("home-new-folder"), enabled: !!folder(), run: () => name.show({ point }) },
    { label: t("home-open-folder"), enabled: !!folder(), run: () => open(folder()!) },
  ];
  const menu = desktopMenu(output, entries);
  return <layer class="relative w-full h-full" place={() => ({
    output, level: "bottom", anchor: ["top", "left", "bottom", "right"], width: 0, height: 0, exclusiveZone: -1,
    keyboard: "onDemand",
  })} onKey={key => chosen.key(key)}>
    <view class="absolute inset-0" onMenu={(x, y) => {
      point = [x, y];
      menu.open(x, y);
    }} onClick={chosen.clear} onDrag={chosen.drag} onFiles={{ drop(uris, x, y) {
      const path = folder();
      const incoming = dropped(output, uris, x, y);
      if (path && incoming.length) post("desktop-transfer", { folder: path, uris: incoming, cut: false, output, point: [x, y] });
    } }} />
    <Icons chosen={chosen} />
    {menu.layer}
    {name.dialog}
  </layer>;
}

export function Home() {
  const added = feed<{ output: number; uris: string[]; point: [number, number] | null }>("desktop-added");
  createEffect(() => {
    const result = added();
    if (result) untrack(() => {
      const [x, y] = result.point ?? [10, 10];
      remember(result.uris, { output: result.output, x, y });
    });
  });
  return <>
    <For each={() => unrestricted() && !boardShown() ? screens() : []} by={screen => screen.id}>
      {screen => <Desktop output={screen().id} />}
    </For>
  </>;
}
