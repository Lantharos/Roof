import { extensionTiles } from "../../extensions/tiles.tsx";
import { createEffect, createMemo, createSignal, tw } from "@lantharos/adler";

import { t } from "../../../../../../app/i18n/index.ts";
import type { MenuEntry } from "../../../../../../app/menu/entries.ts";
import { Scroller } from "../../../../../../app/scroller.tsx";
import { desktop } from "../../feeds.ts";
import { PanelFrame } from "../frame/frame.tsx";
import { createPanel } from "../frame/panel.ts";
import type { PanelPlace } from "../frame/placement.ts";
import { MenuAnchor, type MenuAt } from "./anchor.tsx";
import { Grid } from "./grid.tsx";
import { ordered, removed, removeTile, resetTiles, restoreTile, saveOrder } from "./layout.ts";
import { open as openScreenshot } from "../../overlays/screenshot/state.ts";
import { BrightnessSlider, VolumeSlider } from "./sliders.tsx";
import { audio, openSettings } from "./state.ts";
import { tileSpecs, type TileSpec } from "./tiles.tsx";

const frame = tw("w-[420px] flex-col pl-3.5 pr-1 py-3.5 rounded-3xl glass bg-glass border border-ink/10 starting:opacity-0 starting:translate-y-14");
const leaving = tw("w-[420px] flex-col pl-3.5 pr-1 py-3.5 rounded-3xl glass bg-glass border border-ink/10 opacity-0 translate-y-14");
const content = tw("flex-col gap-3.5 pr-2.5 starting:opacity-0 starting:translate-y-3 delay-[24ms]");

export const quick = createPanel();

const [expanded, setExpanded] = createSignal<string | null>(null);
createEffect(() => quick.shown() || setExpanded(null));

const [capture, setCapture] = createSignal(false);
const builtIn = tileSpecs(() => {
  setCapture(true);
  quick.close();
});
createEffect(() => {
  if (!quick.shown() && capture()) {
    setCapture(false);
    openScreenshot();
  }
});
const specs = createMemo<TileSpec[]>(() => [...builtIn, ...extensionTiles()]);

function tileEntries(tile: TileSpec): MenuEntry[] {
  const entries: MenuEntry[] = [];
  if (tile.settings) entries.push({ label: t("quick-settings-tile-settings"), run: () => openSettings(tile.settings) });
  entries.push({ label: t("quick-settings-tile-remove"), run: () => removeTile(tile.id) });
  return entries;
}

function surfaceEntries(): MenuEntry[] {
  const entries: MenuEntry[] = [];
  const addable = specs().filter((tile) => removed().has(tile.id) && tile.shown());
  if (addable.length > 0) {
    entries.push({ label: t("quick-settings-add"), children: () => addable.map((tile) => ({ label: tile.name(), run: () => restoreTile(tile.id) })) });
  }
  if (desktop()?.tilesCustomized) entries.push({ label: t("quick-settings-reset"), run: resetTiles });
  return entries;
}

export function QuickSettings(props: { place: PanelPlace }) {
  const [menuAt, setMenuAt] = createSignal<MenuAt | null>(null);
  const visible = createMemo(() => {
    const hidden = removed();
    const byId = new Map(specs().map((tile) => [tile.id, tile]));
    return ordered(specs().map((tile) => tile.id))
      .filter((id) => !hidden.has(id))
      .map((id) => byId.get(id)!)
      .filter((tile) => tile.shown());
  });
  const reorder = (ids: string[]) => {
    const absent = ordered(specs().map((tile) => tile.id)).filter((id) => !ids.includes(id));
    saveOrder([...ids, ...absent]);
  };
  const toggleMenu = (id: string) => setExpanded(expanded() === id ? null : id);
  return (
    <PanelFrame surface="quick-settings" panel={quick} place={props.place} shown={frame} leaving={leaving}>
      <view
        class="relative flex-col min-h-0"
        onMenu={(x, y) => {
          if (surfaceEntries().length > 0) setMenuAt({ x, y, entries: surfaceEntries });
        }}
      >
        <Scroller>
          <view style={content}>
            <Grid
              tiles={visible}
              expanded={expanded}
              setExpanded={setExpanded}
              reorder={reorder}
              tileMenu={tileEntries}
            />
            <view class="flex-col gap-0.5">
              {() => audio()?.outputs.length !== 0 && <VolumeSlider input={false} open={() => expanded() === "output"} toggle={() => toggleMenu("output")} />}
              {() => (audio()?.inputs.length ?? 0) > 0 && <VolumeSlider input open={() => expanded() === "input"} toggle={() => toggleMenu("input")} />}
              <BrightnessSlider open={() => expanded() === "brightness"} toggle={() => toggleMenu("brightness")} />
            </view>
          </view>
        </Scroller>
        {() => {
          const at = menuAt();
          return at && <MenuAnchor at={at} close={() => setMenuAt(null)} />;
        }}
      </view>
    </PanelFrame>
  );
}
