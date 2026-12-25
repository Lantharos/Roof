import { highContrast } from "@lantharos/adler";

import { BUILT_IN_ELEMENTS, completeArrangement, presentIn, isVerticalEdge, mainEdge, moveBar, parseArrangement, type Arrangement, type Edge } from "./model.ts";
import { taskbarSize, type TaskbarSize } from "./size.ts";
import type { TaskbarSettings } from "../../feeds.ts";

export interface Metrics extends TaskbarSize {
  margin: number;
  radius: number;
  inset: number;
  gap: number;
}

const TOUCH = { thickness: 64, button: 52, icon: 36, artwork: 32, plate: 36 };
const FLOATING_MARGIN = 8;
const BAR_INSET = 4;
const TOUCH_INSET = 12;
const SLOT_GAP = 2;
const TOUCH_SLOT_GAP = 10;
export const STRIP_HEIGHT = 24;

export interface TaskbarLayout {
  settings: TaskbarSettings;
  touch: boolean;
  arrangement: Arrangement;
  edge: Edge;
  vertical: boolean;
  style: TaskbarSettings["style"];
  joined: boolean;
  autoHide: TaskbarSettings["autoHide"];
  shown: boolean;
  startButton: boolean;
  metrics: Metrics;
  clearance: number;
  gap: number;
  reserved: number;
}

export function extendsOverWallpaper(current: TaskbarLayout) {
  return !current.touch && current.style === "bar" && current.settings.look === "gradient-blur" && !highContrast();
}

function metricsOf(settings: TaskbarSettings, touch: boolean, style: TaskbarSettings["style"]): Metrics {
  const size = taskbarSize(settings.size);
  if (touch) return { ...size, ...TOUCH, margin: 0, radius: 0, inset: TOUCH_INSET, gap: TOUCH_SLOT_GAP };
  const lifted = style !== "bar";
  const around = (size.thickness - size.button) / 2;
  return {
    ...size,
    margin: lifted ? FLOATING_MARGIN : 0,
    radius: lifted && settings.roundedCorners ? size.buttonRadius + around : 0,
    inset: style === "floating" ? around : style === "separate" ? 0 : BAR_INSET,
    gap: SLOT_GAP,
  };
}

export function taskbarLayout(settings: TaskbarSettings, touch: boolean, extensions: string[]): TaskbarLayout {
  const elements = [...BUILT_IN_ELEMENTS, ...extensions];
  const stored = completeArrangement(presentIn(parseArrangement(settings.arrangement), id => elements.includes(id)), elements);
  const edge: Edge = touch ? "bottom" : mainEdge(stored);
  const style = touch ? "bar" : settings.style;
  const joined = style !== "separate";
  const shown = touch || settings.shown;
  const metrics = metricsOf(settings, touch, style);
  const clearance = shown ? metrics.thickness + metrics.margin : 0;
  const gap = shown && !touch ? metrics.margin : 0;
  return {
    settings,
    touch,
    arrangement: joined ? moveBar(stored, edge) : stored,
    edge,
    vertical: isVerticalEdge(edge),
    style,
    joined,
    autoHide: touch ? "never" : settings.autoHide,
    shown,
    startButton: touch || settings.startButton,
    metrics,
    clearance,
    gap,
    reserved: touch ? STRIP_HEIGHT : clearance + gap,
  };
}
