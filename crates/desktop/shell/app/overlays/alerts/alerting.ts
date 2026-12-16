import { createSignal, onCleanup, untrack } from "@lantharos/adler";

const [focusers, setFocusers] = createSignal(new Map<string, () => void>());

export const alertingApps = () => [...focusers().keys()];

export function markAlerting(appId: string, focus: () => void) {
  setFocusers(new Map(untrack(focusers)).set(appId, focus));
  onCleanup(() => {
    const next = new Map(untrack(focusers));
    if (next.get(appId) === focus) next.delete(appId);
    setFocusers(next);
  });
}

export function focusAlerting(appId: string): boolean {
  const focus = untrack(focusers).get(appId);
  focus?.();
  return !!focus;
}
