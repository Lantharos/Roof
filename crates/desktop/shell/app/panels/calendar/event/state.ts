import { batch, createEffect, createSignal, untrack } from "@lantharos/adler";
import { feed, post } from "@lantharos/adler/shell";

import type { CalendarEvent } from "../events.ts";
import type { Planned } from "../phrase/phrase.ts";
import { createDraft, type Draft } from "./draft.ts";
import { dayAt } from "./when.ts";

export type Scope = "one" | "all";

interface Answer {
  request: number;
  problem: string | null;
}

const answer = feed<Answer>("calendar-answer");
const [shown, show] = createSignal<Draft | undefined>(undefined);
const [problem, setProblem] = createSignal<string | null>(null);
const [waiting, setWaiting] = createSignal<number | null>(null);
const [landing, setLanding] = createSignal<number | null>(null);
let requests = 0;

export { problem, shown };
export const busy = () => waiting() !== null;

function open(draft: Draft | undefined) {
  batch(() => {
    setWaiting(null);
    setProblem(null);
    show(draft);
  });
}

export const newEvent = (day: number) => open(createDraft(day));
export const openEvent = (day: number, event: CalendarEvent) => open(createDraft(day, event));

export function planEvent(planned: Planned) {
  const draft = createDraft(dayAt(Date.now()), undefined, planned);
  open(draft);
  setLanding(draft.day("start"));
  if (planned.when && draft.ready()) save(draft, "all");
}

/** The day of an event planned outside the calendar, for it to go to once. */
export function land(go: (day: number) => void) {
  const day = landing();
  if (day === null) return;
  setLanding(null);
  untrack(() => go(day));
}

export const closeEvent = () => open(undefined);

function ask(request: object) {
  if (busy()) return;
  requests++;
  batch(() => {
    setProblem(null);
    setWaiting(requests);
  });
  post("calendar", { ...request, request: requests });
}

export function save(draft: Draft, scope: Scope) {
  const { event } = draft;
  const written = draft.written();
  ask(event ? { action: "update", id: event.id, version: event.version, scope, event: written } : { action: "create", event: written });
}

export const remove = (event: CalendarEvent, scope: Scope) => ask({ action: "delete", id: event.id, version: event.version, scope });

createEffect(() => {
  const reply = answer();
  if (!reply || reply.request !== untrack(waiting)) return;
  if (!reply.problem) closeEvent();
  else batch(() => {
    setWaiting(null);
    setProblem(reply.problem);
  });
});
