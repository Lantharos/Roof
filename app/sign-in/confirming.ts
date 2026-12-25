import { createMemo, createSignal, post, type Accessor } from "@lantharos/adler";

import type { Conversation } from "./conversation.ts";
import { reading } from "./fingerprint.ts";
import { pickWay, usableWays } from "./ways.ts";
import { fieldHint, type Way } from "./words.ts";

/**
 * Confirms it's someone who's signed in, in the way they pick. The
 * fingerprint reader listens in a conversation of its own, so while it is
 * picked the password's stays open beside it, if the password is allowed.
 */
export function confirming(talk: Conversation, ways: Accessor<Way[]>, last: Accessor<Way | null> = () => null) {
  const [way, setWay] = createSignal<Way>("password");
  const lidClosed = createMemo(() => reading()?.lidClosed ?? false);
  let open = false;
  let running: Way | null = null;

  const listen = () => post("fingerprint", { do: "listen" });
  const converse = () => {
    if (!open) return;
    const next = way() !== "fingerprint" ? way() : ways().includes("password") ? "password" : null;
    if (next === running) return;
    running = next;
    if (!next) return talk.stop();
    talk.restart();
    talk.showHint(fieldHint(next));
  };
  const use = (picked: Way) => {
    setWay(picked);
    if (picked === "fingerprint") listen();
    converse();
  };
  const pick = () => use(pickWay(ways(), lidClosed(), last()));
  const stop = () => {
    open = false;
    running = null;
    talk.stop();
  };
  const begin = () => {
    stop();
    open = true;
    listen();
    pick();
  };

  return {
    way,
    usable: () => usableWays(ways(), lidClosed()),
    running: () => running,
    use,
    begin,
    stop,
    /** Picks again once the ways that work have changed. */
    reconsider() {
      if (open) pick();
    },
    /** Asks again after the reader or a conversation gave up. */
    resume() {
      if (!open) return begin();
      listen();
      if (running) talk.start();
    },
  };
}
