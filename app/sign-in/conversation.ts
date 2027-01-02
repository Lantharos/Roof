import { createEffect, createSignal, untrack } from "@lantharos/adler";
import { feed, post } from "@lantharos/adler/shell";

import { t } from "../i18n/index.ts";
import { fieldFor, fieldHint, isKnownMessage, isRecoveryQuestion, isStep, isWrongAnswer, messageText, needsStartupRecovery, questionField, waitingIcon } from "./words.ts";

const PATIENT = 10_000;

export interface Told {
  text: string;
  warning: boolean;
}

export interface Waiting {
  icon: string;
  text: string;
}

export type Reply =
  | { kind: "question"; text: string; secret: boolean }
  | { kind: "message"; text: string; error: boolean }
  | { kind: "listening" }
  | { kind: "failed"; refused: boolean; why: string }
  | { kind: "success" }
  | { kind: "started" };

export interface Begin {
  user?: string;
  way?: string;
}

export function conversation(topic: string, confirmed: () => void, starting: () => Begin = () => ({})) {
  const reply = feed<Reply & { round: number }>(topic);
  const failures = new Set<() => void>();
  const listeners = new Set<(said: Reply) => void>();
  const [busy, setBusy] = createSignal(false);
  const [field, setField] = createSignal(fieldFor("password"));
  const [recovery, setRecovery] = createSignal(false);
  const [secret, setSecret] = createSignal(true);
  const [told, setTold] = createSignal<Told | null>(null);
  const [waiting, setWaiting] = createSignal<Waiting | null>(null);
  const [done, setDone] = createSignal(false);
  let question: string | null = null;
  let early: { text: string; field: string } | null = null;
  let explained: string | null = null;
  let answered = false;
  let round = 0;
  let running = false;
  let retrying = false;
  let begun = 0;

  const clearField = () => {
    setField(fieldFor(starting().way ?? "password"));
    setSecret(true);
  };

  const begin = () => {
    question = null;
    clearField();
    answered = false;
    explained = null;
    round++;
    running = true;
    begun = Date.now();
    setWaiting(null);
    post(topic, { do: "begin", round, ...starting() });
  };

  const answer = (text: string) => {
    question = null;
    post(topic, { do: "answer", answer: text });
  };

  createEffect(() => {
    const said = reply();
    if (said?.round !== round) return;
    untrack(() => {
      react(said);
      listeners.forEach((heard) => heard(said));
    });
  });

  function react(said: Reply) {
    switch (said.kind) {
      case "question":
        question = said.text;
        retrying = false;
        explained = null;
        setWaiting(null);
        setRecovery(isRecoveryQuestion(said.text));
        if (!isStep(said.text)) {
          setField(questionField(said.text));
          setSecret(said.secret);
        }
        const pending = early;
        early = null;
        if (pending && said.secret && !recovery() && pending.field === field()) {
          answer(pending.text);
          return;
        }
        setBusy(false);
        return;
      case "message": {
        const icon = waitingIcon(said.text);
        if (!said.error && icon) return setWaiting({ icon, text: messageText(said.text) });
        if (said.error && isWrongAnswer(said.text)) return;
        if (said.error && isKnownMessage(said.text)) explained = messageText(said.text);
        if (!retrying || said.error || (needsStartupRecovery(said.text) && !told())) setTold({ text: messageText(said.text), warning: said.error });
        return;
      }
      case "failed": {
        if (!said.refused) {
          console.log(`Authentication did not complete: ${said.why}`);
          if (answered) explained ??= t("auth-prompt-failed");
        }
        if (done()) explained = t("auth-prompt-session-failed");
        const again = done() || answered || (!!waiting() && explained === null && Date.now() - begun > PATIENT);
        setTold(explained === null ? null : { text: explained, warning: true });
        setWaiting(null);
        setDone(false);
        question = null;
        early = null;
        running = false;
        clearField();
        setBusy(false);
        failures.forEach((failed) => failed());
        if (again) {
          retrying = true;
          begin();
        }
        return;
      }
      case "success":
        question = null;
        setBusy(true);
        setDone(true);
        confirmed();
    }
  }

  return {
    busy,
    recovery,
    hint: () => fieldHint(field()),
    secret,
    told,
    waiting,
    /** Whether someone confirmed and what follows is under way. */
    done,
    /** Whether a question waits for an answer. */
    asking: () => question !== null,
    start() {
      if (!running) begin();
    },
    restart() {
      if (done()) return;
      setRecovery(false);
      if (running) post(topic, { do: "cancel" });
      early = null;
      setBusy(false);
      setTold(null);
      begin();
    },
    stop() {
      if (done()) return;
      setRecovery(false);
      clearField();
      if (!running) return;
      round++;
      running = false;
      early = null;
      setBusy(false);
      setWaiting(null);
      post(topic, { do: "cancel" });
    },
    submit(text: string) {
      if (busy() || (!text && secret())) return;
      setBusy(true);
      answered = true;
      setTold(null);
      if (question !== null) answer(text);
      else {
        early = { text, field: field() };
        if (!running) begin();
      }
    },
    quiet() {
      setTold(null);
    },
    failures(listener: () => void) {
      failures.add(listener);
      return () => failures.delete(listener);
    },
    heard(listener: (said: Reply) => void) {
      listeners.add(listener);
    },
  };
}

export type Conversation = ReturnType<typeof conversation>;
