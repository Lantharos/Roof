import { For, createEffect, createMemo, createSignal, every, forgetImage, onCleanup, type Child, type Style } from "@lantharos/adler";
import { Slider } from "../../panels/quick/slider.tsx";
import { ProgressBar } from "../../panels/printing/bars.tsx";
import { accent } from "../../../../../../app/accent.ts";
import { palette } from "../../../../../../app/palette.ts";
import { Glyph } from "../../glyph.tsx";
import { act, type Node, type Control } from "../state.ts";
import { editor, Entry } from "../../text/entry.tsx";
import { Text } from "./text.tsx";

function ringImage(size: number, stroke: number, value: number) {
  const radius = (size - stroke) / 2;
  const length = Math.PI * 2 * radius;
  const filled = Math.round(value * length);
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}"><g transform="translate(${size/2} ${size/2}) rotate(-90)" fill="none" stroke="white" stroke-width="${stroke}"><circle r="${radius}" opacity=".2"/><circle r="${radius}" stroke-dasharray="${filled} ${length}"/></g></svg>`;
}

function RingImage(props: { size: () => number; stroke: () => number; value: () => number; tint: typeof palette.ink }) {
  const src = createMemo(() => ringImage(props.size(), props.stroke(), props.value()));
  let previous: string | undefined;
  createEffect(() => {
    const next = src();
    if (previous && previous !== next) forgetImage(previous);
    previous = next;
  });
  onCleanup(() => {
    if (previous) forgetImage(previous);
  });
  return <image src={src} tint={props.tint} style={() => ({ position: "absolute", width: props.size(), height: props.size() })} />;
}

function Picture({ node }: { node: () => Node }) {
  const size = () => Math.min(node().width!, node().height!);
  const dimensions = (): Style => {
    const { fill, width, height } = node();
    return fill ? { grow: 1 } : { width, height, shrink: 0 };
  };
  const image = (): Style => {
    if (node().progress === undefined) return { ...dimensions(), radius: node().radius };
    const inside = size() - 8;
    return { width: inside, height: inside, radius: inside / 2 };
  };
  const ring = createMemo(() => node().progress !== undefined);
  const path = createMemo(() => node().path!);
  return <view class="relative flex items-center justify-center" style={dimensions}>
    <image src={path} style={image} fit="cover" />
    {() => ring() && <RingImage size={size} stroke={() => 2} value={() => node().progress ?? 0} tint={palette.ink} />}
  </view>;
}

function Spinner({ size }: { size: number }) {
  const [frame, turn] = createSignal(0);
  onCleanup(every(90, () => turn(step => (step + 1) % 8)));
  const dots = Array.from({ length: 8 }, (_, index) => {
    const angle = index * Math.PI / 4;
    const radius = size / 12;
    const offset = (x: number) => size / 2 + x * size * 0.38 - radius;
    return <view style={() => ({
      position: "absolute", inset: [offset(Math.sin(angle)), null, null, offset(Math.cos(angle))],
      width: radius * 2, height: radius * 2, radius, background: palette.ink, opacity: 1 - (frame() - index + 8) % 8 / 9,
    })} />;
  });
  return <view class="relative" style={{ width: size, height: size }}>{dots}</view>;
}

type Context = { control: number; edit: ReturnType<typeof editor>; taskbar: boolean };

function part(context: Context, node: () => Node): Child {
  const { control, edit, taskbar } = context;
  const send = (action?: string, value?: unknown) => action && act(control, action, value);
  const glyph = () => {
    const { icon, small, size, style } = node();
    return icon && <Glyph name={icon} size={small ? 14 : size} tint={style === "primary" ? accent.onButton : palette.ink} />;
  };
  const type = node().type;
  switch (type) {
    case "column":
    case "row":
      return <view style={() => {
        const { spacing, align } = node();
        return { direction: type, gap: spacing ?? 8, align: align === "fill" ? "stretch" : align ?? (type === "row" ? "center" : "stretch") };
      }}>
        <For each={() => node().children!.map((child, index) => ({ child, index }))} by={entry => entry.index + entry.child.type}>
          {entry => part(context, () => entry().child)}
        </For>
      </view>;
    case "icon": return <view class="shrink-0">{glyph}</view>;
    case "image": return <Picture node={node} />;
    case "spinner": return <Spinner size={node().size ?? 16} />;
    case "slider": return <Slider value={() => node().value ?? 0} set={value => send(node().onChanged, value)} />;
    case "progress": return <ProgressBar progress={() => node().value ?? 0} />;
    case "ring": {
      const size = () => node().size ?? 48;
      return <view class="relative flex items-center justify-center" style={() => ({ width: size(), height: size() })}>
        <RingImage size={size} stroke={() => node().thickness ?? 5} value={() => node().value ?? 0} tint={accent.primary} />
        {() => node().icon ? <Glyph name={node().icon!} /> : <view class="text-xs text-ink font-semibold">{() => node().text}</view>}
      </view>;
    }
    case "spacer": return <view class="grow" />;
    case "separator": return <view class="h-px bg-fill-12" />;
    case "entry": return <Entry node={node} control={control} edit={edit} />;
    case "switch":
      return <view class="flex items-center gap-3 py-[7px] px-1 rounded-[10px] hover:bg-fill-10"
        onClick={() => send(node().onToggled, !node().checked)}>
        <view class="grow text-[13px] text-ink truncate">{() => node().label}</view>
        <view class="flex items-center rounded-full p-0.5" style={() => ({
          width: 34, height: 20, background: node().checked ? accent.button : palette.plate,
        })}>
          <view class="size-4 rounded-full" style={() => ({
            x: node().checked ? 14 : 0, background: node().checked ? accent.onButton : palette.ink, settle: "smooth",
          })} />
        </view>
      </view>;
    case "item":
      return <view class="flex items-center gap-2 p-2 rounded-[10px] hover:bg-fill-10 active:squeeze"
        onClick={node().onActivate ? () => send(node().onActivate) : undefined}>
        {glyph}
        <view class="grow flex-col">
          <view class="text-[13px] font-semibold text-ink truncate">{() => node().title}</view>
          {() => node().subtitle && <view class="text-xs text-ink-62 truncate">{() => node().subtitle}</view>}
        </view>
        {() => node().checked && <Glyph name="object-select" />}
      </view>;
    case "button": {
      const style = (): Style => {
        const { iconOnly, small, style, disabled } = node();
        const compact = iconOnly && small;
        const [y, x] = taskbar ? compact ? [2, 4] : [3, 5] : compact ? [3, 3] : small ? [4, 8] : [7, iconOnly ? 7 : 14];
        const primary = style === "primary";
        return {
          padding: [y, x, y, x], radius: taskbar ? compact ? 6 : 8 : 12, opacity: disabled ? 0.5 : 1,
          background: primary ? accent.button : style === "flat" ? undefined : palette.row,
          hover: disabled ? undefined : { background: primary ? accent.buttonHover : palette.plate },
        };
      };
      return <view class="flex items-center justify-center gap-1.5 active:squeeze" style={style}
        onClick={() => { if (!node().disabled) send(node().onActivate); }}>
        {glyph}
        {() => !node().iconOnly && node().label && <view class="font-semibold truncate" style={() => ({
          fontSize: node().small ? 12 : 13, color: node().style === "primary" ? accent.onButton : palette.ink,
        })}>{() => node().label}</view>}
      </view>;
    }
    default: return <Text node={node} taskbar={taskbar} />;
  }
}

export function Tree({ current, edit = editor() }: { current: () => Control; edit?: ReturnType<typeof editor> }) {
  const context = { control: current().control, taskbar: current().kind === "element", edit };
  return <For each={() => [current().content]} by={item => item.type}>
    {node => part(context, node)}
  </For>;
}
