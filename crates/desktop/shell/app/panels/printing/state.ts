import { t } from "../../../../../../app/i18n/index.ts";
import { after, createEffect, createSignal, untrack } from "@lantharos/adler";
import { feed, post } from "@lantharos/adler/shell";

import { connecting, problems, type Problem } from "./reasons.ts";

const PENDING = 3;
const STOPPED = 6;
const ABORTED = 8;
const COMPLETED = 9;
const DONE_FOR = 3000;
const UNREACHABLE_AFTER = 60_000;


export interface Job {
  id: number;
  printer: string;
  name: string;
  state: number;
  printed: number;
  pages: number;
}

export interface Marker {
  name: string;
  level: number;
  colors: string[];
}

interface Status {
  description: string;
  markers: Marker[];
  reasons: string[];
}

interface Finished {
  serial: number;
  id: number;
  printer: string;
  name: string;
  state: number;
}

interface Queue {
  jobs: Job[];
  statuses: Record<string, Status>;
  finished: Finished[];
}

export type Look = "printing" | "done" | "failed";

export interface View {
  look: Look;
  title: string;
  subtitle: string;
  progress: number | null;
  caption: string;
  current: Job | null;
  problems: Problem[];
  notes: string[];
  queue: Job[];
  markers: Marker[];
}

const queue = feed<Queue>("printing");
const [view, setView] = createSignal<View | null>(null);
const [busy, setBusy] = createSignal(false);
export { busy, view };

let jobs: Job[] = [];
const statuses = new Map<string, Status>();
const seen = new Set<number>();
let seenProblems = new Set<string>();
const connectingSince = new Map<string, number>();
let lastSerial = 0;
let completed: Finished | null = null;
let failed: Finished | null = null;
let done: Finished | null = null;
let dismissed = false;
let printed = false;
let clearDone = () => {};
let stopWaiting = () => {};

export const printerName = (printer: string) => statuses.get(printer)?.description || printer;
export const titleOf = (job: { name: string }) => job.name || t("printing-untitled");

export function reopen() {
  dismissed = false;
  render();
}

export function dismiss() {
  dismissed = true;
  printed = false;
  completed = null;
  failed = null;
  forgetDone();
  render();
}

export function cancel(job: Pick<Job, "id" | "printer">) {
  jobs = jobs.filter((queued) => queued.id !== job.id);
  render();
  post("printing", { printer: job.printer, job: job.id });
}

function receive(next: Queue) {
  for (const finished of next.finished.filter((event) => event.serial > lastSerial)) {
    if (finished.state === COMPLETED) completed = finished;
    if (finished.state === ABORTED) {
      failed = finished;
      dismissed = false;
    }
    lastSerial = finished.serial;
  }
  jobs = next.jobs;
  for (const [printer, status] of Object.entries(next.statuses)) statuses.set(printer, status);
  if (jobs.some((job) => !seen.has(job.id))) {
    dismissed = false;
    forgetDone();
  }
  for (const job of jobs) seen.add(job.id);
  followProblems();
  if (!jobs.length && completed && printed) showDone(completed);
  render();
}

function followProblems() {
  const now = Date.now();
  const shown = new Set<string>();
  for (const printer of new Set(jobs.map((job) => job.printer))) {
    const reasons = statuses.get(printer)?.reasons ?? [];
    for (const problem of problems(reasons)) shown.add(`${printer}\n${problem.reason}`);
    if (!connecting(reasons)) connectingSince.delete(printer);
    else if (!connectingSince.has(printer)) connectingSince.set(printer, now);
  }
  if ([...shown].some((problem) => !seenProblems.has(problem))) dismissed = false;
  seenProblems = shown;
  stopWaiting();
  const due = [...connectingSince.values()].map((since) => since + UNREACHABLE_AFTER - now).filter((left) => left > 0);
  stopWaiting = due.length ? after(Math.ceil(Math.min(...due)), render) : () => {};
}

function unreachable(printer: string) {
  const since = connectingSince.get(printer);
  return since !== undefined && Date.now() - since >= UNREACHABLE_AFTER;
}

function showDone(finished: Finished) {
  forgetDone();
  printed = false;
  completed = null;
  done = finished;
  clearDone = after(DONE_FOR, () => {
    done = null;
    render();
  });
}

function forgetDone() {
  clearDone();
  clearDone = () => {};
  done = null;
}

function pages(job: Job): Pick<View, "progress" | "caption"> {
  if (job.state === PENDING) return { progress: null, caption: t("printing-waiting") };
  if (job.state === STOPPED) return { progress: job.pages ? job.printed / job.pages : 0, caption: t("printing-stopped") };
  if (connecting(statuses.get(job.printer)?.reasons ?? [])) return { progress: null, caption: t("printing-connecting") };
  if (job.pages) return { progress: Math.min(1, job.printed / job.pages), caption: t("printing-pages", { printed: job.printed, pages: job.pages }) };
  if (!job.printed) return { progress: null, caption: t("printing-printing") };
  return { progress: null, caption: t("printing-pages-printed", { printed: job.printed }) };
}

function compose(): View | null {
  const [current, ...waiting] = jobs;
  const shown = current ?? failed ?? done;
  if (!shown) return null;
  const status = statuses.get(shown.printer);
  const printer = printerName(shown.printer);
  const base = { title: titleOf(shown), current: current ?? null, queue: waiting, markers: status?.markers ?? [], problems: problems(status?.reasons ?? []), notes: [] as string[] };
  if (!current) {
    const isFailed = failed !== null;
    return { ...base, look: isFailed ? "failed" : "done", progress: null, caption: "", subtitle: t(isFailed ? "printing-failed" : "printing-printed", { printer }) };
  }
  if (failed) base.notes.push(t("printing-failed-name", { name: titleOf(failed) }));
  if (unreachable(current.printer)) base.notes.push(t("printing-unreachable"));
  return { ...base, look: "printing", subtitle: printer, ...pages(current) };
}

function render() {
  const shown = dismissed ? null : compose();
  if (shown && jobs.length) printed = true;
  setView(shown);
  setBusy(jobs.length > 0 || !!failed);
}

createEffect(() => {
  const next = queue();
  if (next) untrack(() => receive(next));
});
