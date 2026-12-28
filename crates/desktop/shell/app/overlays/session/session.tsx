import { after, createEffect, createSignal, onCleanup, untrack } from "@lantharos/adler";

import { Dialog } from "./dialog.tsx";
import { session, type Session } from "./feeds.ts";

const LEAVE_MS = 220;

export function SessionDialog() {
  const [shown, setShown] = createSignal<Session | null>(null);
  const leaving = () => !session();
  createEffect(() => {
    const asked = session();
    if (asked) setShown(asked);
    else if (untrack(shown)) onCleanup(after(LEAVE_MS, () => setShown(null)));
  });
  return () => {
    const found = shown();
    return (
      found && (
        <layer
          class="w-full h-full items-center justify-center"
          place={() => ({ level: "overlay", anchor: ["top", "right", "bottom", "left"], width: 0, height: 0, exclusiveZone: -1, keyboard: leaving() ? "none" : "exclusive", input: !leaving() })}
        >
          <view class="absolute inset-0 bg-lightbox starting:opacity-0 ease-smooth" style={() => ({ opacity: leaving() ? 0 : 1, settleDuration: LEAVE_MS })} />
          <Dialog session={found} leaving={leaving} leaveMs={LEAVE_MS} />
        </layer>
      )
    );
  };
}
