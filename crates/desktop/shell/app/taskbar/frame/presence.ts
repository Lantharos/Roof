import { after, createEffect, createMemo, createSignal, onCleanup, untrack, type Accessor } from "@lantharos/adler";

import { hiddenKeys } from "../../extensions/catalog.ts";
import { FADE_OUT_MS } from "../surfaces/fade.ts";

const hidden = createMemo(() => new Set(JSON.parse(hiddenKeys()) as string[]));

export const allHidden = (elements: string[]) => elements.every((element) => hidden().has(element));

export interface Presence {
  present: Accessor<boolean>;
  leaving: Accessor<boolean>;
}

export function presenceOf(element: string): Presence {
  const leaving = createMemo(() => hidden().has(element));
  const [present, setPresent] = createSignal(!untrack(leaving));
  createEffect(() => {
    if (leaving()) onCleanup(after(FADE_OUT_MS, () => setPresent(false)));
    else setPresent(true);
  });
  return { present, leaving };
}
