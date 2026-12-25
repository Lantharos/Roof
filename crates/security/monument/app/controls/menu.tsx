import { after, createSignal, tw } from "@lantharos/adler";

import type { MenuAction, MenuEntry } from "../../../../../app/menu/entries.ts";
import { Page } from "../../../../../app/menu/page.tsx";
import { takeKeys } from "../keys.ts";

const CLOSE_MS = 120;
const shown = tw("absolute min-w-[176px] flex-col p-1.5 rounded-[18px] bg-bubble border border-ink/10 starting:opacity-0 starting:translate-y-1.5");
const closing = tw("absolute min-w-[176px] flex-col p-1.5 rounded-[18px] bg-bubble border border-ink/10 opacity-0 translate-y-1.5");

export function LockMenu(props: { entries: () => MenuEntry[]; onClose: () => void; right: number; bottom: number }) {
  const [leaving, setLeaving] = createSignal(false);
  const [lit, setLit] = createSignal(-1);
  const close = () => {
    if (leaving()) return;
    setLeaving(true);
    release();
    after(CLOSE_MS, props.onClose);
  };
  const rows = () => props.entries().filter((entry): entry is MenuAction => entry !== "separator");
  const move = (step: number) => {
    const count = rows().length;
    if (count > 0) setLit(lit() < 0 ? (step > 0 ? 0 : count - 1) : (lit() + step + count) % count);
  };
  const choose = (entry: MenuAction) => {
    entry.run();
    close();
  };

  const release = takeKeys((key) => {
    if (key.key === "Escape") return close();
    if (key.key === "Up" || (key.key === "Tab" && key.shift) || key.key === "ISO_Left_Tab") return move(-1);
    if (key.key === "Down" || key.key === "Tab") return move(1);
    const entry = rows()[lit()];
    if ((key.key === "Return" || key.key === "space") && entry) choose(entry);
  });

  return (
    <view style={() => ({ ...(leaving() ? closing : shown), inset: [null, props.right, props.bottom, null] })}>
      {() => <Page entries={props.entries()} nested={false} lit={lit} onChoose={(entry) => choose(entry as MenuAction)} onBack={close} />}
    </view>
  );
}
