import { For, createMemo, createSignal, onCleanup, type Style } from "@lantharos/adler";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/look/palette.ts";
import type { Slot } from "../taskbar/dock/dock.tsx";
import { tooltip } from "../../../../../app/focus/tooltip.tsx";
import { Glyph } from "../glyph.tsx";
import { panelSide } from "../panels/frame/placement.ts";
import { KeyStop } from "../taskbar/keyboard/stop.tsx";
import { usePanelsOn } from "../taskbar/frame/anchors.ts";
import { BarMenu } from "../taskbar/frame/edge.tsx";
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
  const elements = () => (controls() ?? []).filter(item => id ? item.kind === "element" && item.id === id : item.kind === "item");
  return <For each={elements} by={item => item.control}>
    {current => {
      const control = current().control;
      let last = current();
      const showing = createMemo(() => (last = current().shown ? current() : last));
      const [menu, showMenu] = createSignal(false);
      const [over, setOver] = createSignal(false);
      const label = () => current().label;
      const tip = tooltip(label, panelSide(slot.edge));
      let hovered = false;
      const hover = (inside: boolean) => {
        if (hovered === inside) return;
        hovered = inside;
        if (current().expandable || (id && !inside)) act(control, "hover", inside);
        if (!id) tip.hover(inside && !menu());
      };
      onCleanup(() => hover(false));
      const open = () => {
        tip.hide();
        usePanelsOn(slot.output);
        if (current().menu?.length) showMenu(true);
      };
      const click = () => {
        tip.hide();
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
        accessibility={() => ({ role: "button", label: label() })} onHover={hover} onClick={click} onMenu={open} onFiles={current().drops ? { hover: setOver, drop } : undefined}>
        <KeyStop slot={slot} name={`extension:${control}`} order={() => [0, elements().findIndex(item => item.control === control)]} activate={click} />
        {id ? <Tree current={showing} /> : () => <Glyph name={current().icon} />}
        {() => menu() && <BarMenu slot={slot} side={panelSide(slot.edge)} entries={() => actions(current())} onClose={() => showMenu(false)} />}
        {tip.view()}
      </view>;
    }}
  </For>;
}
