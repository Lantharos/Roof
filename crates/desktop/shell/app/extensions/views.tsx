import { For, after, createSignal, onCleanup, type Style } from "@lantharos/adler";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { Menu } from "../../../../../app/menu/menu.tsx";
import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import type { Slot } from "../taskbar/dock/dock.tsx";
import { Glyph } from "../glyph.tsx";
import { panelSide } from "../panels/frame/placement.ts";
import { KeyStop } from "../taskbar/keyboard/stop.tsx";
import { usePanelsOn } from "../taskbar/frame/anchors.ts";
import { act, controls, type Control } from "./state.ts";
import { Tree } from "./views/tree.tsx";

export function actions(item: Control): MenuEntry[] {
  return (item.menu ?? []).map(entry => entry.separator ? "separator" : {
    label: entry.settings ? t("quick-settings-tile-settings") : entry.label,
    checked: entry.checked, run: () => act(item.control, entry.action),
  });
}

export function Elements({ slot, vertical, id }: { slot: Slot; vertical: boolean; id?: string }) {
  const { button, buttonRadius, padding } = slot.metrics;
  const frame: Style = vertical ? { width: button, padding: [padding, 0, padding, 0] } : { height: button, padding: [0, padding, 0, padding] };
  const elements = () => (controls() ?? []).filter(item => id ? item.kind === "element" && item.id === id && item.shown : item.kind === "item");
  return <For each={elements} by={item => item.control}>
    {current => {
      const control = current().control;
      const [menu, showMenu] = createSignal(false);
      const [over, setOver] = createSignal(false);
      const [tip, setTip] = createSignal(false);
      let cancel = () => {};
      let hovered = false;
      const hover = (inside: boolean) => {
        if (hovered === inside) return;
        hovered = inside;
        if (current().expandable) act(control, "hover", inside);
        if (!id) {
          cancel();
          if (inside) cancel = after(550, () => setTip(true));
          else setTip(false);
        }
      };
      onCleanup(() => hover(false));
      const open = () => {
        usePanelsOn(slot.output);
        if (current().menu?.length) showMenu(true);
      };
      const click = () => {
        usePanelsOn(slot.output);
        if (!id && !current().clickable) open();
        else act(control);
      };
      const drop = (uris: string[]) => {
        setOver(false);
        const files = uris.filter(uri => uri.startsWith("file:///")).map(uri => decodeURIComponent(uri.slice(7)));
        if (files.length) act(control, "drop", files);
      };
      return <view class="flex items-center justify-center hover:bg-hover active:bg-pressed"
        style={() => ({ ...frame, radius: buttonRadius, background: over() ? palette.plate : undefined })}
        onHover={hover} onClick={click} onMenu={open} onFiles={current().drops ? { hover: setOver, drop } : undefined}>
        <KeyStop slot={slot} name={`extension:${control}`} order={() => [0, elements().findIndex(item => item.control === control)]} activate={click} />
        {id ? <Tree current={current} /> : () => <Glyph name={current().icon} />}
        {() => menu() ? <Menu side={panelSide(slot.edge)} entries={() => actions(current())} onClose={() => showMenu(false)} /> :
          tip() && <popup side="top" grab={false} gap={8} class="rounded-xl px-3 py-2 glass bg-glass text-ink text-sm">{() => current().label}</popup>}
      </view>;
    }}
  </For>;
}
