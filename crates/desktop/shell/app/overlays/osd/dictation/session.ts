import { after, inputSources, post, shortcut } from "@lantharos/adler";

import { t } from "../../../../../../../app/i18n/index.ts";
import { dictationSettings, field, type Heard } from "../feeds.ts";
import { pill } from "./pill-state.ts";

type Phase = "idle" | "listening" | "finishing";
type Mode = "hold" | "toggle";

const STOP_LIMIT_MS = 60_000;

let phase: Phase = "idle";
let mode: Mode = "hold";
let session = 0;
let started = false;
let stopping = false;
let target: number | null = null;
let unplaced = "";
let offeredSetup = false;
const toldUnsupported = new Set<string>();
let releaseEscape = () => {};
let giveUp = () => {};

const ask = (asked: Record<string, unknown>) => post("dictation", asked);
const chime = (name: "recording-started" | "recording-stopped") => post("chime", { name });

function layout(): string {
  const known = inputSources();
  if (!known) return "";
  const current = known.sources[known.current];
  return current?.type === "xkb" ? current.id : (known.sources.find((source) => source.type === "xkb")?.id ?? "");
}

function inTarget(): boolean {
  const focused = field();
  return target !== null && !!focused?.active && focused.activations === target;
}

export function toggle() {
  if (phase === "idle") begin("toggle");
  else if (mode === "toggle") end();
}

export function begin(asked: Mode, modifiers = ""): boolean {
  if (phase !== "idle") return false;
  if (!dictationSettings()?.enabled) {
    if (!offeredSetup) offerSetup();
    return false;
  }
  session++;
  phase = "listening";
  mode = asked;
  started = false;
  stopping = false;
  const focused = field();
  target = focused?.active ? focused.activations : null;
  chime("recording-started");
  pill.listen();
  const escapes = modifiers ? ["Escape", modifiers + "Escape"] : ["Escape"];
  const releases = escapes.map((key) => shortcut(key, { pressed: cancel }));
  releaseEscape = () => releases.forEach((release) => release());
  ask({ do: "start", session, layout: layout() });
  return true;
}

export function end() {
  if (phase !== "listening") return;
  phase = "finishing";
  chime("recording-stopped");
  pill.processing();
  releaseEscape();
  const ending = session;
  giveUp = after(STOP_LIMIT_MS, () => {
    if (ending === session) finish();
  });
  if (started) stop();
}

export function stopListening() {
  if (phase === "listening") end();
  else if (phase === "idle") ask({ do: "cancel" });
}

export function cancel() {
  if (phase === "idle") return;
  session++;
  ask({ do: "cancel" });
  finish();
}

function stop() {
  if (stopping) return;
  stopping = true;
  ask({ do: "stop", session });
}

export function hear(heard: Heard) {
  if (phase === "idle") return;
  switch (heard.event) {
    case "level":
      if (phase === "listening") pill.level(heard.level);
      return;
    case "quiet":
      if (mode === "toggle") end();
      return;
    case "partial":
      if (inTarget() && !unplaced) ask({ do: "preedit", text: heard.text });
      else pill.heard(unplaced + heard.text);
      return;
    case "typed":
      if (inTarget() && !unplaced) ask({ do: "commit", text: heard.text });
      else pill.heard((unplaced += heard.text));
      return;
  }
  if (heard.session !== session) return;
  switch (heard.event) {
    case "started":
      started = true;
      if (phase === "finishing") stop();
      return;
    case "stopped":
      deliver(heard.text);
      finish();
      return;
    case "failed":
      finish();
      if (heard.reason === "not-installed") offerSetup();
      else if (heard.reason === "unsupported") tellUnsupported(heard.language);
  }
}

function deliver(rest: string) {
  const text = unplaced + rest;
  if (inTarget()) ask({ do: "clear-preedit" });
  if (!text) return;
  ask(field()?.active ? { do: "commit", text } : { do: "paste", text });
}

function finish() {
  if (phase === "listening") chime("recording-stopped");
  if (inTarget()) ask({ do: "clear-preedit" });
  releaseEscape();
  giveUp();
  releaseEscape = () => {};
  giveUp = () => {};
  phase = "idle";
  target = null;
  unplaced = "";
  pill.hide();
}

function offerSetup() {
  offeredSetup = true;
  ask({
    do: "notify",
    title: t("dictation-setup-title"),
    body: t("dictation-setup-body"),
    action: t("dictation-setup-action"),
  });
}

function tellUnsupported(language: string) {
  if (toldUnsupported.has(language)) return;
  toldUnsupported.add(language);
  ask({
    do: "notify",
    title: t("dictation-unsupported-title", { language }),
    body: t("dictation-unsupported-body", { language }),
    action: t("dictation-settings-action"),
  });
}
