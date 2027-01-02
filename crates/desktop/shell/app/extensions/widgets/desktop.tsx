import { boardShown } from "../../windows/board.ts";
import { openSettings } from "../../panels/quick/state.ts";
import { Builtin } from "../../home/widgets/widget.tsx";
import { editable, Options } from "../../home/widgets/options.tsx";
import { createEffect, createMemo, createSignal, For } from "@lantharos/adler";
import { displaysOn, windowsOver, type LayerPlace } from "@lantharos/adler/shell";
import { t } from "../../../../../../app/i18n/index.ts";
import type { MenuEntry } from "../../../../../../app/menu/entries.ts";
import { desktopMenu } from "../../home/menu.tsx";
import { suppliedPanel } from "../../panels/frame/panel.ts";
import { locked } from "../../feeds.ts";
import { uncovered } from "../coverage.ts";
import { act, controls, type Control } from "../state.ts";
import { actions } from "../views.tsx";
import { movingSurface } from "../views/drag.tsx";
import { editor } from "../../text/entry.tsx";
import { WidgetTree } from "../views/tree.tsx";
import { sizeName } from "./size.ts";
import { openWidgets, WidgetPicker } from "./picker.tsx";

function Widget({ current }: { current: () => Control }) {
  const { control, plain, builtin } = current();
  const { output, width, height, top, left } = current().box!;
  const area = { x: left, y: top, width, height };
  const windows = windowsOver(() => output, () => area);
  const visible = createMemo(() => displaysOn() && !locked() && !boardShown() && uncovered(area, windows()));
  createEffect(() => act(control, "visible", visible()));

  const [options, showOptions] = createSignal(false);
  const configure = () => showOptions(true);
  const modal = suppliedPanel(() => options() && !locked() || null);
  const canEdit = !!builtin && editable(builtin);
  const entries = (): MenuEntry[] => [
    { label: t("home-appearance"), run: () => openSettings("appearance") },
    ...(canEdit ? [{ label: t("widget-options"), run: configure }] : []),
    { label: t("widgets-add-menu"), run: () => openWidgets(output) },
    { label: t("widgets-size"), children: () => current().sizes!.map(size => ({
      label: sizeName(size), checked: size === current().size, run: () => act(control, "resize", size),
    })) },
    { label: t("widgets-glass"), checked: !plain, run: () => act(control, "material") },
    { label: t("widgets-remove"), run: () => act(control, "remove") },
    ...(current().menu?.length ? ["separator" as const, ...actions(current())] : []),
  ];
  const menu = desktopMenu(output, entries);
  const edit = editor();
  const place = (): LayerPlace => ({
    output, level: "bottom", anchor: ["top", "left"], width, height, exclusiveZone: -1,
    margin: [top, 0, 0, left], keyboard: "onDemand",
  });
  const moving = movingSurface(place, offset => act(control, "move", offset));
  const body = (copy: boolean) => (
    <view class="w-full h-full relative items-center justify-center rounded-3xl overflow-hidden text-ink"
      onMenu={(x, y) => menu.open(x + left, y + top)} onDrag={moving.drag}>
      {!plain && <view class="absolute inset-0 rounded-3xl glass bg-glass" />}
      {() => visible() && (builtin ? <Builtin current={current} edit={configure} /> : <WidgetTree current={current} edit={copy ? editor() : edit} />)}
    </view>
  );
  return <view>
    {() => !boardShown() && <layer class="w-full h-full" place={place} style={moving.opacity} onKey={key => edit.key(key)}>
      {body(false)}
    </layer>}
    <For each={modal.items} by={shown => shown}>{() => <Options current={current} open={modal.open} close={() => showOptions(false)} />}</For>
    {menu.layer}
    {moving.copy(() => body(true))}
  </view>;
}

export function DesktopWidgets() {
  const widgets = () => controls()?.filter(item => item.kind === "widget") ?? [];
  return <>
    <For each={widgets} by={item => item.control}>
      {current => <Widget current={current} />}
    </For>
    <WidgetPicker />
  </>;
}
