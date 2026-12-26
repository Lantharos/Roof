import { measureText, type Measured } from "@lantharos/adler";

import { anchored, clearOf, largestFitting, type Rect } from "./arrangement.ts";
import { faceStyle, type Face } from "./faces.ts";
import type { Part, Places } from "../../../../../app/session/lock.ts";
import { shares } from "./look.ts";

export const AWAKE_SCALE = 0.5;
const DATE_GAP = 22;
const PART_GAP = 32;
const SIDE_WIDTH = 340;
const SIDE_LIFT = 28;
const SIGN_IN_WIDTH = 300;
const SIGN_IN_HEIGHT = 250;
const SMALLEST_CLOCK = 40;
const LARGE_DISPLAY = 1300;
const MARGIN = 56;
const LARGE_MARGIN = 88;

export interface Size {
  width: number;
  height: number;
}

export interface MonumentInput {
  screen: Size;
  face: Face;
  size: number;
  below: boolean;
  places: Places;
  time: string;
  widest: string[];
  date: Size;
  signIn: Size;
  side: Size;
  widgets: Size;
}

export interface Point {
  x: number;
  y: number;
}

export interface Arrangement {
  area: Rect;
  spots: Record<Part, Rect>;
  clockSize: number;
  time: Point & { origin: [number, number] };
  date: Point;
  dateLift: number;
  signIn: Point;
  side: Rect;
  widgets: Point;
}

const NO_INK: Rect = { x: 0, y: 0, width: 0, height: 0 };

const inkOf = ({ inkX, inkY, inkWidth, inkHeight }: Measured): Rect => ({ x: inkX, y: inkY, width: inkWidth, height: inkHeight });

const widestInk = (texts: string[], face: Face, size: number): Rect =>
  texts.map((text) => inkOf(measureText(text, faceStyle(face, size)))).reduce((wide, next) => (next.width > wide.width ? next : wide), NO_INK);

const grown = (rect: Rect, by: number): Rect => ({ x: rect.x - by, y: rect.y - by, width: rect.width + 2 * by, height: rect.height + 2 * by });

const rounded = (x: number, y: number): Point => ({ x: Math.round(x), y: Math.round(y) });

function placeClock(input: MonumentInput, area: Rect, taken: readonly Rect[]) {
  const { face, places, date, below } = input;
  const [across, down] = shares(places.clock);
  const groupOf = (inkWidth: number, inkHeight: number) =>
    anchored(places.clock, Math.max(inkWidth, date.width), inkHeight + DATE_GAP + date.height, area);

  const most = Math.max(SMALLEST_CLOCK, Math.round(area.height * face.height * input.size));
  const reference = widestInk(input.widest, face, most);
  const groupAt = (size: number) => groupOf((reference.width / most) * size, (reference.height / most) * size);
  const size = largestFitting(groupAt, area, taken, SMALLEST_CLOCK, most);

  const ink = widestInk(input.widest, face, size);
  const measured = measureText(input.time, faceStyle(face, size));
  const shown = inkOf(measured);
  const group = clearOf(groupOf(ink.width, ink.height), taken, area, 0);
  const inkTop = below ? group.y : group.y + date.height + DATE_GAP;
  const time = rounded(group.x + (group.width - shown.width) * across - shown.x, inkTop - ink.y);
  const origin: [number, number] = [
    measured.width ? (shown.x + shown.width * across) / measured.width : 0,
    measured.height ? (inkTop + ink.height * down - time.y) / measured.height : 0,
  ];
  const shrink = ink.height * (1 - AWAKE_SCALE);
  return {
    group,
    size,
    time: { ...time, origin },
    date: rounded(group.x + (group.width - date.width) * across, below ? inkTop + ink.height + DATE_GAP : group.y),
    dateLift: below ? -(1 - down) * shrink : down * shrink,
  };
}

export function arrange(input: MonumentInput): Arrangement {
  const { screen, places, signIn: prompt, side, widgets } = input;
  const margin = screen.height >= LARGE_DISPLAY ? LARGE_MARGIN : MARGIN;
  const area = { x: margin, y: margin, width: screen.width - 2 * margin, height: screen.height - 2 * margin };
  const reservedTop = area.y + area.height / 3;
  const sideBottom = screen.height - margin - SIDE_LIFT;
  const shownSide = Math.min(side.height, sideBottom - reservedTop);
  const beside = area.width - 2 * (SIDE_WIDTH + PART_GAP) >= SIGN_IN_WIDTH;
  const reservedFrom = beside ? reservedTop : sideBottom - shownSide;
  const reserved = beside || shownSide ? [{ x: screen.width - margin - SIDE_WIDTH, y: reservedFrom, width: SIDE_WIDTH + margin, height: screen.height - reservedFrom }] : [];

  const signIn = clearOf(anchored(places.signIn, Math.max(prompt.width, SIGN_IN_WIDTH), Math.max(prompt.height, SIGN_IN_HEIGHT), area), reserved, area, PART_GAP);
  const widgetsSpot = clearOf(anchored(places.widgets, widgets.width, widgets.height, area), [...reserved, signIn], area, PART_GAP);
  const taken = [...reserved, signIn, ...(widgets.height ? [widgetsSpot] : [])].map((rect) => grown(rect, PART_GAP));
  const clock = placeClock(input, area, taken);
  const [across, down] = shares(places.signIn);

  return {
    area,
    spots: { clock: clock.group, widgets: widgetsSpot, signIn },
    clockSize: clock.size,
    time: clock.time,
    date: clock.date,
    dateLift: clock.dateLift,
    signIn: rounded(signIn.x + (signIn.width - prompt.width) * across, signIn.y + (signIn.height - prompt.height) * down),
    side: { ...rounded(screen.width - margin - side.width, sideBottom - shownSide), width: side.width, height: Math.round(shownSide) },
    widgets: rounded(widgetsSpot.x, widgetsSpot.y),
  };
}
