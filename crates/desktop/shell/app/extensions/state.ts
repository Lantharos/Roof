import type { WidgetSize } from "./widgets/size.ts";
import { watchWallpaper } from "./coverage.ts";
import { surfaces, panels } from "./surfaces.ts";
import { installed } from "../start/installed.ts";
import { edgeOf, isVerticalEdge } from "../taskbar/frame/model.ts";
import { TRAY_ICON_SIZE } from "../taskbar/frame/size.ts";
import { controls } from "./catalog.ts";
import { layout, shownOutputs } from "../taskbar/frame/screens.ts";
import { notices } from "../panels/notifications/store.ts";
import { createEffect, toplevels, outputs, post, feed, createMemo, shortcut, onCleanup } from "@lantharos/adler";
import { appearance } from "../../../../../app/accent.ts";
import { battery, desktop, locked, privacy } from "../feeds.ts";
import { profiles, audio } from "../panels/quick/state.ts";

const players = feed<unknown[]>("players");

export function followExtensions() {
  const wallpaperVisible = watchWallpaper();
  const canType = createMemo(() => toplevels().some(window => window.activated && !window.minimized));
  let previous = "";
  createEffect(() => {
    const settings = desktop();
    const look = appearance();
    const screens = outputs();
    const bar = layout();
    if (!settings || !look || !screens.length || !bar) return;
    const tray = bar.arrangement.find(island => island.elements.includes("tray"))!;
    const { button } = bar.metrics;
    const state = {
      active: !locked(),
      wallpaperVisible: wallpaperVisible(),
      canType: canType(),
      apps: installed().map(({ id, name, icon }) => ({ id: id.replace(/\.desktop$/, ""), name, icon })),
      players: players() ?? [],
      audio: audio(),
      dark: settings.dark,
      colors: settings.dark ? look.dark : look.light,
      accent: look.accent,
      wallpaperAccent: look.wallpaperAccent,
      squareCorners: !settings.taskbar.roundedCorners,
      banners: settings.showBanners,
      notices: notices()?.filter(n => n.enabled && n.urgency !== 2).map(({ id, name }) => ({ id, name })) ?? [],
      privacy: privacy()?.map(item => item.uses).flat() ?? [],
      saving: profiles()?.active === "power-saver",
      onBattery: !!battery()?.present && !battery()?.charging,
      screens: screens.map(screen => {
        const reserve = bar.shown && bar.autoHide === "never" && shownOutputs().includes(screen) ? bar.reserved : 0;
        const work = {
          x: bar.edge === "left" ? reserve : 0, y: bar.edge === "top" ? reserve : 0,
          width: screen.width - (bar.vertical ? reserve : 0), height: screen.height - (bar.vertical ? 0 : reserve),
        };
        return { ...screen, work };
      }),
      taskbar: surfaces(),
      panels: panels(),
      barElements: bar.shown ? bar.arrangement.flatMap(island => island.elements) : [],
      vertical: bar.arrangement.filter(island => isVerticalEdge(edgeOf(island.spot))).flatMap(island => island.elements),
      element: { vertical: isVerticalEdge(edgeOf(tray.spot)), thickness: button, icon: TRAY_ICON_SIZE, button },
    };
    const key = JSON.stringify(state);
    if (key !== previous) post("extensions", { state });
    previous = key;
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
