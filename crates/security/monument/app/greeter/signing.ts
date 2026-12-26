import { createEffect, createMemo, createSignal, post, untrack, type Accessor } from "@lantharos/adler";

import type { Conversation, Reply } from "../../../../../app/sign-in/conversation.ts";
import type { Reading } from "../../../../../app/sign-in/fingerprint.ts";
import { knownWays, pickWay, usableWays } from "../../../../../app/sign-in/ways.ts";
import { bringsPasswordBack, isPasswordQuestion, isWay, needsStartupRecovery, type Way } from "../../../../../app/sign-in/words.ts";
import { scans, ways as freshWays, type Person } from "./feeds.ts";

const REMEMBERED: Way[] = ["security-key", "smart-card", "fingerprint", "password"];
const WAITING = ["idle", "preparing"];

/**
 * Signs someone in through greetd in one conversation: in the way they used
 * last or the best one they have, giving way to the password as soon as they
 * type, and taking the password over when the reader gives up.
 */
export function signing(talk: Conversation, person: Accessor<Person | null>, wanted: Accessor<boolean>) {
  const [way, setWay] = createSignal<Way>("password");
  const [finger, setFinger] = createSignal("idle");
  const [recovering, setRecovering] = createSignal(false);
  const [restored, setRestored] = createSignal(false);
  const [fresh, setFresh] = createSignal(new Map<number, string[]>());
  let running: Way | null = null;
  let read = 0;

  const lidClosed = createMemo(() => scans()?.lidClosed ?? false);
  const known = (): Way[] => {
    const shown = person();
    if (!shown) return ["password"];
    const listed = knownWays(fresh().get(shown.uid) ?? shown.ways);
    return restored() && !listed.includes("password") ? [...listed, "password"] : listed;
  };
  const ways = (): Way[] => {
    const listed = known();
    return listed.includes("password") ? listed : [...listed, "recovery-key"];
  };
  const usable = (): Way[] => (recovering() ? [way()] : usableWays(ways(), lidClosed()));
  const allowsPassword = () => known().includes("password");

  const converse = (chosen: Way) => {
    running = chosen;
    talk.restart();
  };
  const use = (chosen: Way) => {
    if (chosen === "fingerprint" && lidClosed()) return;
    if (chosen === "password" && running === "fingerprint") {
      setWay("password");
      setFinger("idle");
      post("greeter", { do: "way", way: "password" });
      return;
    }
    setWay(chosen);
    setFinger(chosen === "fingerprint" ? "preparing" : "idle");
    converse(chosen);
  };
  /** Asks anew, for the password when something is typed already and it's allowed. */
  const begin = (typed = false) => {
    running = null;
    setRecovering(false);
    setRestored(false);
    if (typed && allowsPassword()) return use("password");
    const last = person()?.method;
    use(pickWay(usable(), lidClosed(), last && isWay(last) ? last : null));
  };
  const stop = () => {
    running = null;
    setFinger("idle");
    talk.stop();
  };

  const readerGaveUp = () => {
    const tried = !WAITING.includes(finger());
    if (allowsPassword()) setWay("password");
    setFinger(tried ? "unavailable" : "idle");
  };

  talk.heard((said: Reply) => {
    switch (said.kind) {
      case "listening":
        if (way() === "fingerprint" && finger() === "preparing") setFinger("scanning");
        return;
      case "question":
        if (recovering() && running === "recovery-key" && isPasswordQuestion(said.text)) {
          running = "password";
          setWay(running);
          return;
        }
        if (running !== "fingerprint") return;
        running = "password";
        if (way() === "fingerprint") readerGaveUp();
        return;
      case "message":
        if (needsStartupRecovery(said.text)) {
          running = "recovery-key";
          setFinger("idle");
          setWay(running);
          setRecovering(true);
          return;
        }
        if (!bringsPasswordBack(said.text)) return;
        setRestored(true);
        setWay("password");
        running = "password";
        return;
      case "failed":
        if (running !== "fingerprint" || way() !== "fingerprint") return;
        running = null;
        readerGaveUp();
        if (allowsPassword()) converse("password");
    }
  });

  createEffect(() => {
    const scan = scans();
    if (!scan || scan.read === read) return;
    read = scan.read;
    untrack(() => {
      if (way() === "fingerprint" && scan.result && !WAITING.includes(finger())) setFinger(scan.result);
    });
  });
  createEffect(() => {
    const told = freshWays();
    if (!told) return;
    untrack(() => {
      const before = usable().join();
      setFresh(new Map(fresh()).set(told.uid, told.ways));
      if (wanted() && running && person()?.uid === told.uid && usable().join() !== before) begin();
    });
  });
  createEffect(() => {
    lidClosed();
    untrack(() => wanted() && running && !recovering() && begin());
  });

  const reading = (): Reading => ({
    state: finger(),
    password: allowsPassword(),
    confirmed: false,
    lidClosed: lidClosed(),
  });

  return {
    way,
    usable,
    reading,
    use,
    begin,
    stop,
    /** Asks again after a conversation gave up. */
    resume: () => (running ? talk.start() : begin()),
    running: () => running,
    method: (): Way => (running && REMEMBERED.includes(running) ? running : "password"),
    /** Whether typing goes to the field, moving to the password unless something else asks for text. */
    typing() {
      if (recovering() || way() === "password" || (way() !== "fingerprint" && talk.asking())) return true;
      if (!allowsPassword()) return way() !== "fingerprint" && !talk.waiting();
      use("password");
      return true;
    },
  };
}
