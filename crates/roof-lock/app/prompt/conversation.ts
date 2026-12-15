import { after, createEffect, createSignal, post, untrack } from "@lantharos/adler";

import { reply } from "../feeds.ts";

const SUCCESS_HOLD = 320;
const PASSWORD_QUESTIONS = ["Password:", "Password: "];
const MESSAGES: Record<string, string> = {
  "Password sign-in is back on": "Password sign-in is back on. Enter your password.",
  "Password sign-in is turned off": "Password sign-in is turned off",
};

export interface Told {
  text: string;
  warning: boolean;
}

const hintFor = (question: string) => (PASSWORD_QUESTIONS.includes(question) ? "Password" : question.replace(/[:：] *$/, "").trim());

export function conversation(unlocked: () => void) {
  const failures = new Set<() => void>();
  const [busy, setBusy] = createSignal(false);
  const [hint, setHint] = createSignal("Password");
  const [secret, setSecret] = createSignal(true);
  const [told, setTold] = createSignal<Told | null>(null);
  let question: string | null = null;
  let early: string | null = null;
  let answered = false;
  let running = false;

  const begin = () => {
    question = null;
    answered = false;
    running = true;
    post("unlock", { do: "begin" });
  };

  createEffect(() => {
    const said = reply();
    if (!said) return;
    untrack(() => {
      switch (said.kind) {
        case "question":
          question = said.text;
          setHint(hintFor(said.text));
          setSecret(said.secret);
          if (early !== null && said.secret) {
            post("unlock", { do: "answer", answer: early });
            early = null;
            return;
          }
          setBusy(false);
          return;
        case "message":
          setTold({ text: MESSAGES[said.text] ?? said.text, warning: said.error });
          return;
        case "failed": {
          if (!said.refused) console.warn(`Authentication did not complete: ${said.why}`);
          const password = question !== null && PASSWORD_QUESTIONS.includes(question);
          setTold({ text: password ? "That password didn’t work" : "That didn’t work. Try again.", warning: true });
          question = null;
          early = null;
          running = false;
          setBusy(false);
          failures.forEach((failed) => failed());
          if (answered) begin();
          return;
        }
        case "success":
          question = null;
          after(SUCCESS_HOLD, unlocked);
      }
    });
  });

  return {
    busy,
    hint,
    secret,
    told,
    start() {
      if (!running) begin();
    },
    stop() {
      if (!running) return;
      running = false;
      early = null;
      setBusy(false);
      post("unlock", { do: "cancel" });
    },
    submit(text: string) {
      if (busy() || (!text && secret())) return;
      setBusy(true);
      answered = true;
      setTold(null);
      if (question !== null) post("unlock", { do: "answer", answer: text });
      else {
        early = text;
        if (!running) begin();
      }
    },
    quiet() {
      setTold(null);
    },
    failures(listener: () => void) {
      failures.add(listener);
    },
  };
}

export type Conversation = ReturnType<typeof conversation>;
