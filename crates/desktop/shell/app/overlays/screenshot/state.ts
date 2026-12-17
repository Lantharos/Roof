import { batch, copyFile, createEffect, createMemo, createSignal, forgetImage, inputMode, measureToplevels, outputs, post, toplevels, untrack, type Output, type Toplevel } from "@lantharos/adler";

import { locked } from "../../feeds.ts";
import { outputPictures, recordingNow, refused, taken, windowPictures, type Picture } from "./feeds.ts";
import { markUp, stopMarkup, type Shot } from "./markup/state.ts";
import { onActiveWorkspace } from "../switchers/switchable.ts";

export type Mode = "area" | "screen" | "window";

export interface Area {
  output: number;
  x: number;
  y: number;
  width: number;
  height: number;
}

const DEFAULT_START = 3 / 8;
const DEFAULT_SIZE = 1 / 4;

const [serial, setSerial] = createSignal(0);
const [opening, setOpening] = createSignal(false);
const [mode, setModeSignal] = createSignal<Mode>("area");
const [cast, setCastSignal] = createSignal(false);
const [pointer, setPointer] = createSignal(false);
const [area, setArea] = createSignal<Area | null>(null);
const [screenOutput, setScreenOutput] = createSignal<number | null>(null);
const [chosenWindow, setChosenWindow] = createSignal<number | null>(null);
const [dragging, setDragging] = createSignal(false);
const [draw, setDraw] = createSignal(false);
let castOnly = false;

export { area, cast, chosenWindow, draw, dragging, mode, pointer, screenOutput, serial, setArea, setChosenWindow, setDragging, setDraw, setPointer, setScreenOutput };

const matching = (pictures: { serial: number; pictures: Record<string, Picture> } | undefined) => (pictures?.serial === serial() ? pictures.pictures : null);
export const shotsOfOutputs = createMemo(() => matching(outputPictures()));
export const shotsOfWindows = createMemo(() => matching(windowPictures()));
export const shown = createMemo(() => opening() && shotsOfOutputs() !== null);

export const mainOutput = () => outputs().find((output) => output.main) ?? outputs()[0];

export const shownWindows = createMemo<Toplevel[]>(() => toplevels().filter((window) => !window.minimized && onActiveWorkspace(window)));

export function picture(shots: Record<string, Picture> | null, key: string | undefined) {
  const found = key === undefined ? undefined : shots?.[key];
  if (!found) return undefined;
  return pointer() && found.pointer ? found.pointer : found.plain;
}

export function setMode(next: Mode) {
  if (next === "window" && (cast() || locked())) return;
  setModeSignal(next);
}

export function setCast(recording: boolean) {
  if (recording && locked()) return;
  if (castOnly && !recording) return;
  batch(() => {
    setCastSignal(recording);
    if ((recording || locked()) && mode() === "window") setModeSignal("area");
    if (inputMode().pen) setDraw(true);
  });
}

export function defaultArea(output: Output): Area {
  return {
    output: output.id,
    x: Math.round(output.width * DEFAULT_START),
    y: Math.round(output.height * DEFAULT_START),
    width: Math.round(output.width * DEFAULT_SIZE),
    height: Math.round(output.height * DEFAULT_SIZE),
  };
}

export function resetArea() {
  const output = mainOutput();
  if (output) setArea(defaultArea(output));
}

export function open(recording = false) {
  if (opening()) return;
  if (recording && locked()) return;
  if (!locked()) measureToplevels();
  const listed = locked() ? [] : shownWindows();
  const focused = listed.find((window) => window.activated);
  const next = serial() + 1;
  batch(() => {
    setSerial(next);
    castOnly = recording;
    setCastSignal(recording);
    if ((recording || locked()) && mode() === "window") setModeSignal("area");
    setChosenWindow(focused?.id ?? listed[0]?.id ?? null);
    setScreenOutput(outputs().find((output) => output.id === focused?.output)?.id ?? mainOutput()?.id ?? null);
    const kept = area();
    if (!kept || !outputs().some((output) => output.id === kept.output)) resetArea();
    setOpening(true);
  });
  post("screenshot", {
    do: "open",
    serial: next,
    outputs: outputs().map((output) => output.name),
    windows: listed.map((window) => window.identifier),
  });
}

function forgetPictures() {
  for (const shots of [shotsOfOutputs(), shotsOfWindows()]) {
    for (const shot of Object.values(shots ?? {})) {
      forgetImage(shot.plain);
      if (shot.pointer) forgetImage(shot.pointer);
    }
  }
}

export function close() {
  if (!opening()) return;
  forgetPictures();
  post("screenshot", { do: "close", serial: serial() });
  batch(() => {
    setOpening(false);
    setDragging(false);
    stopMarkup();
  });
}

function outputNamed(id: number | null) {
  return outputs().find((output) => output.id === id);
}

export function toggle() {
  if (opening()) close();
  else open();
}

export interface Recorded {
  output: number;
  rect: [number, number, number, number] | null;
}

const [recorded, setRecorded] = createSignal<Recorded | null>(null);
export const recording = () => recordingNow() === true;
export { recorded };

export function capture() {
  if (cast()) return record();
  const chosen = capturedShot();
  if (!chosen) return;
  if (draw()) return markUp(chosen);
  const { x, y, width, height } = chosen.placement;
  const area = mode() === "area" ? { rect: [x, y, width, height], width: chosen.width } : undefined;
  post("screenshot", { do: "take", quiet: locked() === true, serial: serial(), picture: chosen.picture, area });
  close();
}

function record() {
  const output = mode() === "screen" ? outputNamed(screenOutput()) : outputNamed(area()?.output ?? null);
  const selected = area();
  if (!output) return;
  const rect: [number, number, number, number] =
    mode() === "area" && selected ? [selected.x, selected.y, selected.width, selected.height] : [0, 0, output.width, output.height];
  setRecorded({ output: output.id, rect: mode() === "area" ? rect : null });
  post("screenshot", { do: "record", output: output.name, rect, pointer: pointer() });
  close();
}

export function stopRecording() {
  post("screenshot", { do: "stop" });
}

export function toggleRecording() {
  if (recording()) stopRecording();
  else if (opening()) close();
  else open(true);
}

function windowShot(): Shot | undefined {
  const window = shownWindows().find((listed) => listed.id === chosenWindow());
  const path = picture(shotsOfWindows(), window?.identifier);
  const taken = window && shotsOfWindows()?.[window.identifier];
  const output = outputNamed(window?.place?.output ?? null);
  const screen = output && shotsOfOutputs()?.[output.name];
  if (!path || !taken || !window?.place || !output || !screen) return undefined;
  const scale = screen.width / output.width;
  const placement = { x: window.place.x, y: window.place.y, width: taken.width / scale, height: taken.height / scale };
  return { picture: path, output: output.id, placement, origin: [0, 0], width: placement.width, framed: true };
}

function capturedShot(): Shot | undefined {
  if (mode() === "window") return windowShot();
  const output = mode() === "screen" ? outputNamed(screenOutput()) : outputNamed(area()?.output ?? null);
  const path = picture(shotsOfOutputs(), output?.name);
  const selected = mode() === "screen" && output ? { x: 0, y: 0, width: output.width, height: output.height } : area();
  if (!output || !path || !selected) return undefined;
  const placement = { x: selected.x, y: selected.y, width: selected.width, height: selected.height };
  return { picture: path, output: output.id, placement, origin: [placement.x, placement.y], width: output.width, framed: false };
}

export function snapScreen() {
  post("screenshot", { do: "snap", quiet: locked() === true });
}

export function snapWindow() {
  if (locked()) return;
  const focused = toplevels().find((window) => window.activated);
  if (focused) post("screenshot", { do: "snap", window: focused.identifier });
}

export function followCapture() {
  createEffect(() => {
    locked();
    untrack(close);
  });
  createEffect(() => {
    const copied = taken();
    if (!copied) return;
    copyFile(copied.clip, "image/png");
    post("chime", { name: "screenshot" });
  });
  createEffect(() => {
    if (refused() === serial()) setOpening(false);
  });
  createEffect(() => {
    if (!recording()) setRecorded(null);
  });
}

