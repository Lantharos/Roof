import { highContrast } from "@lantharos/adler";

import {
  BUILT_IN_ELEMENTS, completeArrangement, DEFAULT_BAR, edgeOf, edgesIn, elementsOn, endsOf, gatherOn, isVerticalEdge, mainEdge, marginOf, parseArrangement, presentIn, sizeOf,
  type Arrangement, type AutoHide, type BarFrame, type Edge, type Ends, type Look, type Shape,
} from "./model.ts";
import { taskbarSize, type TaskbarSize } from "./size.ts";
import type { TaskbarSettings } from "../../feeds.ts";

export interface Metrics extends TaskbarSize {
  margin: number;
  radius: number;
  inset: number;
  gap: number;
}

const TOUCH = { thickness: 64, button: 52, icon: 36 };
const BAR_INSET = 4;
const TOUCH_INSET = 12;
const SLOT_GAP = 2;
const TOUCH_SLOT_GAP = 10;
export const STRIP_HEIGHT = 24;

export interface Bar {
  edge: Edge;
  vertical: boolean;
  touch: boolean;
  shape: Shape;
  joined: boolean;
  look: Look;
  pureBlack: boolean;
  autoHide: AutoHide;
  islands: Arrangement;
  apps: boolean;
  ends: Ends;
  metrics: Metrics;
  clearance: number;
  reserved: number;
}

export interface TaskbarLayout {
  shown: boolean;
  startButton: boolean;
  arrangement: Arrangement;
  bars: Bar[];
  main: Bar;
}

export const fades = (bar: Bar) => !bar.touch && bar.look === "gradient" && !highContrast();

export function frameOf({ edge, shape, metrics, autoHide }: Bar): BarFrame {
  return { edge, shape, thickness: metrics.thickness, margin: metrics.margin, hides: autoHide !== "never" };
}

export const barWith = ({ bars, main }: TaskbarLayout, element: string) => bars.find(({ islands }) => islands.some(({ elements }) => elements.includes(element))) ?? main;

function metricsOf(thickness: number, shape: Shape, rounded: boolean): Metrics {
  const size = taskbarSize(thickness);
  const lifted = shape !== "bar";
  const around = (size.thickness - size.button) / 2;
  return {
    ...size,
    margin: marginOf(shape),
    radius: lifted && rounded ? size.buttonRadius + around : 0,
    inset: shape === "floating" ? around : shape === "separate" ? 0 : BAR_INSET,
    gap: SLOT_GAP,
  };
}

function barOn(settings: TaskbarSettings, arrangement: Arrangement, edge: Edge): Omit<Bar, "ends"> {
  const { shape, look, autoHide } = settings.bars[edge];
  const metrics = metricsOf(sizeOf(settings.bars, arrangement, edge), shape, settings.roundedCorners);
  const clearance = metrics.thickness + metrics.margin;
  return {
    edge,
    vertical: isVerticalEdge(edge),
    touch: false,
    shape,
    joined: shape !== "separate",
    look,
    pureBlack: settings.pureBlack,
    autoHide,
    islands: arrangement.filter(({ spot }) => edgeOf(spot) === edge),
    apps: elementsOn(arrangement, edge).includes("dock"),
    metrics,
    clearance,
    reserved: clearance + metrics.margin,
  };
}

function touchBar(settings: TaskbarSettings, arrangement: Arrangement): Bar {
  return {
    edge: "bottom",
    vertical: false,
    touch: true,
    shape: "bar",
    joined: true,
    look: settings.bars[mainEdge(arrangement)].look,
    pureBlack: settings.pureBlack,
    autoHide: "never",
    islands: gatherOn(arrangement, "bottom"),
    apps: true,
    ends: [0, 0],
    metrics: { ...taskbarSize(DEFAULT_BAR.size), ...TOUCH, margin: 0, radius: 0, inset: TOUCH_INSET, gap: TOUCH_SLOT_GAP },
    clearance: TOUCH.thickness,
    reserved: STRIP_HEIGHT,
  };
}

function regularBars(settings: TaskbarSettings, arrangement: Arrangement): Bar[] {
  const bars = edgesIn(arrangement).map((edge) => ({ ...barOn(settings, arrangement, edge), ends: [0, 0] as Ends }));
  const frames = bars.map(frameOf);
  return bars.map((bar, index) => ({ ...bar, ends: endsOf(frames[index]!, frames) }));
}

export function taskbarLayout(settings: TaskbarSettings, touch: boolean, extensions: string[], absent: string[]): TaskbarLayout {
  const elements = [...BUILT_IN_ELEMENTS, ...extensions];
  const startButton = touch || settings.startButton;
  const complete = completeArrangement(presentIn(parseArrangement(settings.arrangement), id => elements.includes(id)), elements);
  const stored = presentIn(complete, id => startButton || id !== "gust");
  const visible = stored.filter(({ spot }) => elementsOn(stored, edgeOf(spot)).some(id => !absent.includes(id)));
  const bars = touch ? [touchBar(settings, stored)] : regularBars(settings, visible);
  const main = bars.find(({ apps }) => apps)!;
  const shown = touch || settings.shown;
  return {
    shown,
    startButton,
    arrangement: bars.flatMap(({ islands }) => islands),
    bars: shown ? bars : [],
    main,
  };
}
