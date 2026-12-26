import type { WidgetSize } from "./widgets/size.ts";
import { watchWallpaper } from "./coverage.ts";
import { surfaces, panels } from "./surfaces.ts";
import { installed } from "../start/installed.ts";
import { edgeOf, isVerticalEdge } from "../taskbar/frame/model.ts";
import { TRAY_ICON_SIZE } from "../taskbar/frame/size.ts";
import { controls } from "./catalog.ts";
import { layout, primaryOutput, workArea } from "../taskbar/frame/screens.ts";
import { notices } from "../panels/notifications/store.ts";
import { createEffect, createSignal, toplevels, outputs, post, feed, createMemo, shortcut, onCleanup } from "@lantharos/adler";
import { appearance } from "../../../../../app/accent.ts";
import { battery, desktop, locked, privacy } from "../feeds.ts";
import { profiles, audio } from "../panels/quick/state.ts";

const players = feed<unknown[]>("players");

export function followExtensions() {
  const wallpaperVisible = watchWallpaper();
  const parts: (() => object | undefined)[] = [
    () => ({ active: !locked() }),
    () => ({ wallpaperVisible: wallpaperVisible() }),
    () => ({ canType: toplevels().some(window => window.activated && !window.minimized) }),
    () => ({ apps: installed().map(({ id, name, icon }) => ({ id: id.replace(/\.desktop$/, ""), name, icon })) }),
    () => ({ players: players() ?? [] }),
    () => ({ audio: audio() ?? null }),
    () => {
      const look = appearance();
      const dark = desktop()?.dark;
      return look && dark !== undefined ? { dark, colors: dark ? look.dark : look.light, accent: look.accent, wallpaperAccent: look.wallpaperAccent } : undefined;
    },
    () => {
      const settings = desktop();
      return settings && { squareCorners: !settings.taskbar.roundedCorners, banners: settings.showBanners };
    },
    () => ({ notices: notices()?.filter(n => n.enabled && n.urgency !== 2).map(({ id, name }) => ({ id, name })) ?? [] }),
    () => ({ privacy: privacy()?.flatMap(item => item.uses) ?? [] }),
    () => ({ saving: profiles()?.active === "power-saver" }),
    () => ({ onBattery: !!battery()?.present && !battery()?.charging }),
    () => outputs().length ? { screens: outputs().map(screen => ({ ...screen, main: screen === primaryOutput(), work: workArea(screen) })) } : undefined,
    () => ({ taskbar: surfaces() }),
    () => ({ panels: panels() }),
    () => {
      const bar = layout();
      if (!bar) return;
      const tray = bar.arrangement.find(island => island.elements.includes("tray"))!;
      const { button } = bar.metrics;
      return {
        barElements: bar.shown ? bar.arrangement.flatMap(island => island.elements) : [],
        vertical: bar.arrangement.filter(island => isVerticalEdge(edgeOf(island.spot))).flatMap(island => island.elements),
        element: { vertical: isVerticalEdge(edgeOf(tray.spot)), thickness: button, icon: TRAY_ICON_SIZE, button },
      };
    },
  ];
  const sent = new Map<number, string>();
  const [changes, setChanges] = createSignal({});
  parts.forEach((read, index) => createEffect(() => {
    const part = read();
    const text = JSON.stringify(part);
    if (!text || sent.get(index) === text) return;
    sent.set(index, text);
    setChanges(waiting => ({ ...waiting, ...part }));
  }));
  createEffect(() => {
    const waiting = changes();
    if (sent.size < parts.length || !Object.keys(waiting).length) return;
    post("extensions", { changes: waiting });
    setChanges({});
  });
}

export interface Control {
  builtin?: string;
  options?: Record<string, string>;
  data?: unknown;
  id: string;
  label: string;
  anchor?: string;
  window?: boolean;
  position?: string;
  chime?: boolean;
  placement?: { display: string; x: number; y: number; work: { x: number; y: number; width: number; height: number } };
  drops?: boolean;
  clickable?: boolean;
  menu?: { separator?: boolean; settings?: boolean; label: string; fraction?: number; checked?: boolean; action: string }[];
  box?: { output: number; width: number; height: number; left: number; top: number };
  sizes?: WidgetSize[];
  size?: WidgetSize;
  plain?: boolean;
  fits?: boolean;
  kind: string;
  request?: object;
  control: number;
  extension: string;
  keys: string[];
  icon: string;
  title: string;
  name: string;
  subtitle?: string;
  checked: boolean;
  shown: boolean;
  expandable?: boolean;
  width?: number;
  content: Node;
  info: { id: string; title: string; color: string };
  events: import("../panels/calendar/events.ts").CalendarEvent[];
  query: string;
  results: { title: string; description?: string; icon?: string }[];
}

export interface Node {
  type: string;
  icon?: string;
  iconOnly?: boolean;
  radius?: number;
  progress?: number;
  fill?: boolean;
  align?: "start" | "center" | "end" | "fill";
  size?: number;
  value?: number;
  thickness?: number;
  maxWidth?: number;
  title?: string;
  label?: string;
  text?: string;
  marquee?: boolean;
  subtitle?: string;
  checked?: boolean;
  placeholder?: string;
  style?: string;
  small?: boolean;
  path?: string;
  width?: number;
  height?: number;
  onChanged?: string;
  onSubmit?: string;
  disabled?: boolean;
  onActivate?: string;
  onToggled?: string;
  spacing?: number;
  children?: Node[];
}

export { controls };
export const act = (control: number, action = "click", value?: unknown) => post("extensions", { control, action, value });
export const held = (name: string) => controls()?.some(item => item.kind === "hold" && item.name !== name);
const bindings = createMemo(() => JSON.stringify(controls()?.filter(item => item.kind === "shortcut") ?? []));
createEffect(() => {
  for (const binding of JSON.parse(bindings()) as Control[]) {
    for (const key of binding.keys) onCleanup(shortcut(key, { pressed: () => act(binding.control) }));
  }
});

createEffect(() => {
  for (const item of controls() ?? []) if (item.kind === "quickAction") post("quick", item.request);
});
