import { sizeName } from "./size.ts";
import { createEffect, createMemo, createSignal, displaysOn, For, onCleanup, outputs, untrack } from "@lantharos/adler";
import { accent } from "../../../../../../app/accent.ts";
import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/palette.ts";
import { Scroller } from "../../../../../../app/scroller.tsx";
import { locked } from "../../feeds.ts";
import { Glyph } from "../../glyph.tsx";
import { act, controls } from "../state.ts";
import { Tree } from "../views/tree.tsx";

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
    const first = untrack(catalog)[0]!;
    const [choice, choose] = createSignal({ id: first.control, size: first.sizes![0]! });
    const selected = () => catalog().find(item => item.control === choice().id);
    const [display, on] = createSignal(output.name);
    createEffect(() => { if (!selected()) close(); });
    createEffect(() => {
      if (!displaysOn()) return;
      const { id, size } = choice();
      act(id, "preview", { display: display(), size });
      onCleanup(() => act(id, "preview", null));
    });
    const add = () => {
      if (!selected()?.fits) return;
      act(choice().id, "place");
      close();
    };
    return <layer class="relative w-full h-full items-center justify-center" place={() => ({
      output: output.id, anchor: ["top", "left", "bottom", "right"], exclusiveZone: -1, width: 0, height: 0,
      level: "overlay", keyboard: "exclusive",
    })} onKey={key => { if (key.key === "Escape") close(); else if (key.key === "Return") add(); }}>
      <view class="absolute inset-0" onClick={close} />
      <view class="flex-col gap-4 rounded-3xl glass bg-glass p-5 border border-ink/10"
        style={{ maxHeight: output.height - 48, maxWidth: output.width - 48 }}>
        <view class="flex items-center gap-4">
          <view class="grow font-semibold text-lg text-ink">{t("widgets-title")}</view>
          <view class="size-7 items-center justify-center rounded-full hover:bg-fill-12" onClick={close}>
            <Glyph name="window-close" size={14} />
          </view>
        </view>
        <view class="flex gap-5 min-h-0">
          <view class="flex-col w-[180px]">
            <Scroller>
              <For each={catalog} by={item => item.control}>
                {item => <view class="rounded-xl px-3 py-2.5 hover:bg-fill-10 text-sm text-ink truncate"
                  style={() => ({ background: choice().id === item().control ? palette.plate : undefined })}
                  onClick={() => choose({ id: item().control, size: item().sizes![0]! })}>{() => item().name}</view>}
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
              <For each={() => catalog().filter(item => item.control === choice().id && item.box)} by={item => item.control}>
                {item => <view class="rounded-3xl bg-fill-10 items-center justify-center overflow-hidden"
                  style={() => ({ width: item().box!.width, height: item().box!.height })}>
                  <Tree current={item} />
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
