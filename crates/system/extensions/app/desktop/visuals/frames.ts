import { after, cancel } from '../../platform/native.ts';
import { finishTrial, startTrial } from '../graphics/trial.ts';
import { send } from './renderer.ts';

export interface Graphic {
  id: number;
  sheet: number;
  display: number;
  rect: number[];
  uv: number[];
  opacity: number;
  lifted: boolean;
  target?: string;
  spin: number[];
  pressable: boolean;
  smooth: boolean;
}

export type Step = (time: number) => number | void;
const WAKE_AHEAD_MS = 5;
const PROVEN_AFTER = 2;

export const frames = new Map<Step, number>();
export const placed = new Map<number, Graphic>();
const dirty = new Set<number>();
const tried = new Map<number, string>();
const proven = new Set<string>();
let unproven = 0;
let scheduled = 0;
let pending = false;
let wanted = false;
let alarm = 0;

function paint() {
  scheduled = 0;
  const frame = wanted && !pending;
  wanted = false;
  const sprites: Graphic[] = [];
  const remove: number[] = [];
  for (const id of dirty) {
    const current = placed.get(id);
    if (current) sprites.push(current);
    else remove.push(id);
  }
  dirty.clear();
  if (frame || sprites.length || remove.length) send({ frame, sprites, remove });
  pending ||= frame;
}

export function schedule(id?: number) {
  if (id !== undefined) dirty.add(id);
  scheduled ||= after(0, paint);
}

function requestFrame() {
  cancel(alarm);
  wanted = true;
  schedule();
}

export function animate(step: Step) {
  frames.set(step, 0);
  requestFrame();
}

function waitForNext(time: number) {
  if (unproven) return requestFrame();
  if (!frames.size) return;
  const wait = (Math.min(...frames.values()) - time) * 1000 - WAKE_AHEAD_MS;
  if (wait > 0) alarm = after(wait, requestFrame);
  else requestFrame();
}

export function advance(time: number) {
  pending = false;
  cancel(alarm);
  if (unproven && !--unproven) {
    for (const source of tried.values()) proven.add(source);
    finishTrial();
  }
  for (const [step, due] of [...frames]) {
    if (due > time + 0.0005 || !frames.has(step)) continue;
    frames.set(step, Infinity);
    const next = step(time) ?? 0;
    if (frames.get(step) === Infinity) frames.set(step, next);
  }
  waitForNext(time);
}

export function tryProgram(id: number, source: string) {
  if (tried.has(id)) return;
  tried.set(id, source);
  if (proven.has(source)) return;
  if (!unproven) startTrial();
  unproven = PROVEN_AFTER;
  requestFrame();
}

export function forgetProgram(id: number) {
  tried.delete(id);
  if (tried.size || !unproven) return;
  unproven = 0;
  finishTrial();
}

/** Forgets what a renderer that is gone had drawn. */
export function forgetDrawn() {
  pending = false;
  tried.clear();
  proven.clear();
}

export function drawAgain() {
  for (const id of placed.keys()) schedule(id);
  if (frames.size || unproven) requestFrame();
}
