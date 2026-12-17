import { Slider } from "../panels/quick/slider.tsx";
import { ProgressBar } from "../panels/printing/bars.tsx";
import { accent } from "../../../../../app/accent.ts";
import { For, createMemo, createSignal, onCleanup, onKey, type Child, type Style } from "@lantharos/adler";
import { palette } from "../../../../../app/palette.ts";
import type { Slot } from "../taskbar/dock/dock.tsx";
import { Glyph } from "../glyph.tsx";
import { usePanelsOn } from "../taskbar/frame/anchors.ts";
import { panelRoom, type PanelPlace } from "../panels/frame/placement.ts";
import { Scroller } from "../../../../../app/scroller.tsx";
import { act, controls, type Node, type Control } from "./state.ts";

function ringImage(size: number, stroke: number, value: number) {
  const radius = (size - stroke) / 2;
  const length = Math.PI * 2 * radius;
  const filled = Math.round(value * length);
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}"><g transform="translate(${size/2} ${size/2}) rotate(-90)" fill="none" stroke="white" stroke-width="${stroke}"><circle r="${radius}" opacity=".2"/><circle r="${radius}" stroke-dasharray="${filled} ${length}"/></g></svg>`;
}

function picture(node: Node) {
  const width = node.width!;
  const height = node.height!;
  if (node.progress === undefined) {
    const size: Style = node.fill ? { grow: 1 } : { width, height };
    return <image src={node.path!} style={{ ...size, radius: node.radius, shrink: 0 }} fit="cover" />;
  }
  const size = Math.min(width, height);
  const inside = size - 8;
  return <view class="relative flex items-center justify-center" style={{ width, height }}>
    <image src={node.path!} style={{ width: inside, height: inside, radius: inside / 2 }} fit="cover" />
    <image src={ringImage(size, 2, node.progress)} tint={palette.ink} style={{ position: "absolute", width: size, height: size }} />
  </view>;
}

function tree(item: Control, node: Node, focus?: (field: Node) => void): Child {
  const send = (action?: string, value?: unknown) => action && act(item.control, action, value);
  const taskbar = item.kind === "element";
  const glyph = node.icon && <Glyph name={node.icon} size={node.small ? 14 : node.size} />;
  switch (node.type) {
    case "column":
    case "row":
      return <view style={{ direction: node.type, gap: node.spacing ?? 8, align: node.align === "fill" ? "stretch" : node.align ?? (node.type === "row" ? "center" : "stretch") }}>
        {node.children?.map(child => tree(item, child, focus))}
      </view>;
    case "icon": return glyph;
    case "image": return picture(node);
    case "slider": return <Slider value={() => node.value ?? 0} set={value => send(node.onChanged, value)} />;
    case "progress": return <ProgressBar progress={() => node.value ?? 0} />;
    case "ring": {
      const size = node.size ?? 48;
      const stroke = node.thickness ?? 5;
      const svg = ringImage(size, stroke, node.value ?? 0);
      return <view class="relative flex items-center justify-center" style={{ width: size, height: size }}>
        <image src={svg} tint={accent.primary} style={{ position: "absolute", width: size, height: size }} />
        {glyph ?? <view class="text-sm text-ink font-semibold">{node.text}</view>}
      </view>;
    }
    case "spacer": return <view class="grow" />;
    case "separator": return <view class="h-px bg-fill-12" />;
    case "entry":
      return <view class="px-3 py-2 rounded-xl bg-field text-sm text-ink truncate" onClick={() => focus?.(node)}>{node.text || node.placeholder || node.label}</view>;
    case "switch":
    case "button":
    case "item": {
      const compact = node.iconOnly && node.small;
      const [y, x] = taskbar ? compact ? [2, 4] : [3, 5] : compact ? [3, 3] : node.small ? [4, 8] : [7, 7];
      return <view class="flex items-center justify-center gap-1.5 rounded-xl hover:bg-fill-15 active:squeeze"
        style={{ padding: [y, x, y, x], radius: taskbar ? compact ? 6 : 8 : 12, opacity: node.disabled ? 0.5 : 1 }}
        onClick={() => { if (!node.disabled) send(node.onActivate ?? node.onToggled, !node.checked); }}>
        {glyph}
        {node.checked && <Glyph name="object-select" />}
        {!node.iconOnly && <view class="flex-col">
          <view class="text-sm font-semibold text-ink truncate">{node.label ?? node.title}</view>
          {node.subtitle && <view class="text-xs text-ink-62 truncate">{node.subtitle}</view>}
        </view>}
      </view>;
    }
    default: {
      const title = node.style === "title";
      const number = node.style === "number";
      const fontSize = node.style === "caption" ? 12 : taskbar ? 13 : title ? 15 : number ? 22 : 13;
      return <view class="text-ink truncate" style={{ maxWidth: node.maxWidth, fontSize, fontWeight: title || number ? 600 : 400, tabular: number }}>{node.text}</view>;
    }
  }
}

export function Elements({ slot, vertical }: { slot: Slot; vertical: boolean }) {
  const { button, buttonRadius, padding } = slot.metrics;
  const frame: Style = vertical ? { width: button, padding: [padding, 0, padding, 0] } : { height: button, padding: [0, padding, 0, padding] };
  const elements = () => (controls() ?? []).filter(item => (item.kind === "element" && item.shown) || item.kind === "item");
  return <For each={elements} by={item => item.control}>
    {current => {
      const control = current().control;
      let hovered = false;
      const hover = (inside: boolean) => {
        if (hovered === inside) return;
        hovered = inside;
        if (current().expandable) act(control, "hover", inside);
      };
      onCleanup(() => hover(false));
      return <view class="flex items-center justify-center hover:bg-hover active:bg-pressed"
        style={{ ...frame, radius: buttonRadius }} onHover={hover}
        onClick={() => { usePanelsOn(slot.output); act(control); }}>
        {() => {
          const item = current();
          return item.kind === "item" ? <Glyph name={item.icon} /> : tree(item, item.content);
        }}
      </view>;
    }}
  </For>;
}

function entries(node: Node): Node[] {
  return node.type === "entry" ? [node] : node.children?.flatMap(entries) ?? [];
}

export function ExtensionPanel(props: { place: () => PanelPlace }) {
  const current = createMemo(() => controls()?.find(c => c.kind === "popup"));
  const id = createMemo(() => current()?.control);
  return () => {
    const control = id();
    if (!control) return null;
    const place = props.place();
    const close = () => act(control, "close");
    const [focused, focus] = createSignal(0);
    const pending = new Map<string, string>();
    onKey(key => {
      if (key.key === "Escape") return close();
      const field = entries(current()!.content)[focused()];
      if (!field) return;
      const text = pending.get(field.onChanged ?? "") ?? field.text ?? "";
      if (key.key === "Return" && field.onSubmit) {
        pending.clear();
        act(control, field.onSubmit, text);
      } else if (field.onChanged) {
        const next = key.key === "BackSpace" ? [...text].slice(0, -1).join("") :
          key.text && key.text >= " " && !key.ctrl && !key.alt && !key.logo ? text + key.text : text;
        if (next === text) return;
        pending.set(field.onChanged, next);
        act(control, field.onChanged, next);
      }
    });
    return <popup {...place} onClose={close}>
      <view class="flex-col p-3.5 gap-3 rounded-3xl glass bg-glass border border-ink/10"
        style={() => ({ width: current()?.width ?? 320, maxHeight: panelRoom() })}>
        <view class="text-sm font-semibold text-ink">{() => current()?.title}</view>
        <Scroller>{() => {
          const item = current();
          if (item) for (const field of entries(item.content)) {
            if (field.onChanged && pending.get(field.onChanged) === field.text) pending.delete(field.onChanged);
          }
          return item && tree(item, item.content, field => focus(entries(item.content).indexOf(field)));
        }}</Scroller>
      </view>
    </popup>;
  };
}

export function DesktopWidgets() {
  const widgets = () => controls()?.filter(item => item.kind === "widget") ?? [];
  return <For each={widgets} by={item => item.control}>
    {current => {
      const { output, width, height, top, left } = current().box!;
      return <layer class="w-full h-full" place={() => ({
        output, level: "bottom", anchor: ["top", "left"], width, height, margin: [top, 0, 0, left], keyboard: "none",
      })}>
        <view class="w-full h-full flex items-center justify-center rounded-3xl text-ink" style={{ background: accent.solidTaskbar }}>
          {() => {
            const widget = current();
            return widget && tree(widget, widget.content);
          }}
        </view>
      </layer>;
    }}
  </For>;
}
