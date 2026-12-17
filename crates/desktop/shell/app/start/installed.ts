import { apps, createMemo, createSignal } from "@lantharos/adler";
const [listed, setListed] = createSignal(0);
export const installed = createMemo(() => (listed(), apps().filter((entry) => entry.launchable)));
export function refreshApps() {
  setListed(listed() + 1);
}
