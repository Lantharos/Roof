import { createEffect, untrack } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { confirming } from "../../../../../app/sign-in/confirming.ts";
import { conversation } from "../../../../../app/sign-in/conversation.ts";
import { fingerprintTold, reading } from "../../../../../app/sign-in/fingerprint.ts";
import { knownWays } from "../../../../../app/sign-in/ways.ts";
import { isWay, type Way } from "../../../../../app/sign-in/words.ts";
import { ways as told } from "../feeds.ts";

/**
 * Unlocks the session in the ways its owner signs in, opening on the one
 * they used last or the best one they have. Typing goes to the password
 * whenever nothing else asks for text.
 */
export function unlocking(unlocked: () => void) {
  const known = (): Way[] => knownWays(told()?.ways ?? ["password"]);
  const last = () => {
    const way = told()?.last;
    return way && isWay(way) ? way : null;
  };
  const finish = (way: Way) => {
    post("ways", way);
    unlocked();
  };
  const talk = conversation("unlock", () => finish(sign.running() ?? "password"), () => ({ way: sign.running() ?? "password" }));
  const sign = confirming(talk, known, last);
  let typed = false;

  createEffect(() => {
    sign.usable();
    untrack(() => (!typed || !known().includes(sign.way())) && sign.reconsider());
  });
  createEffect(() => {
    if (reading()?.state !== "unavailable") return;
    untrack(() => sign.way() === "fingerprint" && known().includes("password") && sign.use("password"));
  });

  return {
    ...sign,
    talk: {
      ...talk,
      told: () => talk.told() ?? fingerprintTold(),
      submit: (text: string) => (text ? talk.submit(text) : sign.resume()),
    },
    stop() {
      typed = false;
      sign.stop();
    },
    /** Unlocks with a finger the reader recognized. */
    scanned: () => finish("fingerprint"),
    typing() {
      typed = true;
      const way = sign.way();
      if (way === "password" || (way !== "fingerprint" && talk.asking())) return true;
      if (!known().includes("password")) return way !== "fingerprint" && !talk.waiting();
      sign.use("password");
      return true;
    },
  };
}
