import { Builtin } from "../../home/widgets/widget.tsx";
import { title } from "../../home/widgets/model.ts";
import { Entry, editor } from "../../text/entry.tsx";
import { sizeName } from "./size.ts";
import { createEffect, createMemo, createSignal, displaysOn, For, onCleanup, outputs, tw, untrack } from "@lantharos/adler";
import { accent } from "../../../../../../app/look/accent.ts";
import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import { Scroller } from "../../../../../../app/controls/scroller.tsx";
import { locked } from "../../feeds.ts";
import { IconButton } from "../../button.tsx";
import { act, controls } from "../state.ts";
import { WidgetTree } from "../views/tree.tsx";
import { isEnter } from "../../../../../../app/input/keys.ts";

const closeButton = tw("size-7 items-center justify-center rounded-full hover:bg-fill-12");
const [target, setTarget] = createSignal<number | undefined>(undefined);
const close = () => setTarget(undefined);
const catalog = () => controls()?.filter(item => item.kind === "catalog") ?? [];
export const available = () => catalog().length > 0;
export const openWidgets = (output: number) => setTarget(output);

export function WidgetPicker() {
  const screen = createMemo(() => outputs().find(item => item.id === target()));
  createEffect(() => { if (!screen() || !available() || locked()) close(); });
  return () => {
    const output = screen();
    if (!output) return null;
    const fields = editor();
    const [query, find] = createSignal("");
    const filtered = () => catalog().filter(item => title(item).toLowerCase().includes(query().toLowerCase()));
    const first = untrack(catalog)[0]!;
    const [choice, choose] = createSignal({ id: first.control, size: first.sizes![0]! });
    const selected = () => catalog().find(item => item.control === choice().id);
    const [display, on] = createSignal(output.name);
    createEffect(() => {
      const items = filtered();
      if (items.length && !items.some(item => item.control === choice().id)) {
        choose({ id: items[0]!.control, size: items[0]!.sizes![0]! });
      }
    });
    createEffect(() => {
      if (!displaysOn()) return;
      const { id, size } = choice();
      act(id, "preview", { display: display(), size });
      onCleanup(() => act(id, "preview", null));
    });
    const add = () => {
      if (!filtered().length || !selected()?.fits) return;
      act(choice().id, "place");
      close();
    };
    return <layer class="relative w-full h-full items-center justify-center" place={() => ({
      output: output.id, anchor: ["top", "left", "bottom", "right"], exclusiveZone: -1, width: 0, height: 0,
      level: "overlay", keyboard: "exclusive",
    })} onKey={key => { if (key.key === "Escape") close(); else if (isEnter(key)) add(); else fields.key(key); }}>
      <view class="absolute inset-0" onClick={close} />
      <view class="flex-col gap-4 rounded-3xl glass bg-glass p-5 border border-ink/10"
        style={{ maxHeight: output.height - 48, maxWidth: output.width - 48 }}>
        <view class="flex items-center gap-4">
          <view class="grow font-semibold text-lg text-ink">{t("widgets-title")}</view>
          <IconButton icon="window-close" size={14} label={t("notifications-dismiss")} style={closeButton} run={close} />
        </view>
        <view class="flex gap-5 min-h-0">
          <view class="flex-col w-[180px] gap-2" style={{ height: Math.min(422, output.height - 170) }}>
            <Entry edit={fields} node={() => ({ type: "entry", placeholder: t("widget-search") })} change={find} />
            <Scroller>
              <For each={filtered} by={item => item.control}>
                {item => <view class="rounded-xl px-3 py-2.5 hover:bg-fill-10 text-sm text-ink truncate"
                  style={() => ({ background: choice().id === item().control ? palette.plate : undefined })}
                  onClick={() => choose({ id: item().control, size: item().sizes![0]! })}>{() => title(item())}</view>}
              </For>
            </Scroller>
          </view>
          <view class="flex-col gap-4 items-center min-w-[360px]">
            <view class="flex items-center gap-1">
              <For each={() => selected()?.sizes ?? []} by={size => size}>
                {size => <view class="rounded-full px-3 py-2 hover:bg-fill-10 text-[13px] text-ink"
                  style={() => ({ background: choice().size === size() ? palette.plate : undefined })}
                  onClick={() => choose({ ...choice(), size: size() })}>{sizeName(size())}</view>}
              </For>
            </view>
            <view class="grow items-center justify-center min-h-[182px]">
              <For each={() => filtered().filter(item => item.control === choice().id && item.box)} by={item => String(item.control) + item.size}>
                {item => <view class="rounded-3xl bg-fill-10 items-center justify-center overflow-hidden"
                  style={() => ({ width: item().box!.width, height: item().box!.height })}>
                  {item().builtin ? <Builtin current={item} /> : <WidgetTree current={item} />}
                </view>}
              </For>
            </view>
            {() => outputs().length > 1 && <view class="flex items-center gap-1">
              {outputs().map(screen => <view class="rounded-full px-3 py-2 hover:bg-fill-10 text-[13px] text-ink"
                style={() => ({ background: display() === screen.name ? palette.plate : undefined })}
                onClick={() => on(screen.name)}>{screen.name}</view>)}
            </view>}
            <view class="rounded-full px-5 py-2.5 text-sm font-semibold" onClick={add}
              style={() => ({ background: accent.button, color: accent.onButton, opacity: selected()?.fits ? 1 : 0.5 })}>
              {() => t(selected()?.fits === false ? "widgets-no-space" : "widgets-add")}
            </view>
          </view>
        </view>
      </view>
    </layer>;
  };
}
