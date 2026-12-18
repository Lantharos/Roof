import { after, createEffect, createSignal, onCleanup, onKey, tw, untrack } from "@lantharos/adler";

import { afterFluid } from "../motion.ts";
import { choices, isGroup, type MenuAction, type MenuEntry, type MenuGroup } from "./entries.ts";
import { Page } from "./page.tsx";

const CLOSE_MS = 120;
const PAGE_MS = 260;
const shown = tw("min-w-[176px] max-w-[420px] flex-col p-1.5 rounded-[18px] glass bg-glass border border-ink/10");
const fadingIn = tw("min-w-[176px] max-w-[420px] flex-col p-1.5 rounded-[18px] glass bg-glass border border-ink/10 starting:opacity-0");
const fadingOut = tw("min-w-[176px] max-w-[420px] flex-col p-1.5 rounded-[18px] glass bg-glass border border-ink/10 opacity-0");
const still = tw("flex-col gap-0.5");
const arriving = tw("flex-col gap-0.5 starting:opacity-0 starting:translate-x-10");
const returning = tw("flex-col gap-0.5 starting:opacity-0 starting:-translate-x-10");
const leavingBack = tw("absolute top-1.5 left-1.5 flex-col gap-0.5 opacity-0 -translate-x-10 starting:opacity-100 starting:translate-x-0");
const leavingForward = tw("absolute top-1.5 left-1.5 flex-col gap-0.5 opacity-0 translate-x-10 starting:opacity-100 starting:translate-x-0");

interface Outgoing {
  entries: MenuEntry[];
  nested: boolean;
  back: boolean;
}

export interface MenuProps {
  entries: () => MenuEntry[];
  onClose: () => void;
  atPointer?: boolean;
  inline?: boolean;
}

export function Menu(props: MenuProps) {
  const anchored = !props.atPointer && !props.inline;
  const [pages, setPages] = createSignal<MenuGroup[]>([]);
  const [outgoing, setOutgoing] = createSignal<Outgoing | null>(null);
  const [lit, setLit] = createSignal(-1);
  const [leaving, setLeaving] = createSignal(false);
  const [waiting, setWaiting] = createSignal<MenuGroup | null>(null);
  let clearOutgoing = () => {};
  let clearClose = () => {};
  let arrival = still;
  onCleanup(() => {
    clearOutgoing();
    clearClose();
  });

  const entriesOf = (stack: MenuGroup[]) => (stack.length > 0 ? (stack[stack.length - 1]!.children() ?? []) : props.entries());
  const current = () => entriesOf(pages());
  const nested = () => pages().length > 0;
  const rows = () => (nested() ? 1 : 0) + choices(current()).length;

  const turn = (stack: MenuGroup[], backwards: boolean) => {
    clearOutgoing();
    setOutgoing({ entries: current(), nested: nested(), back: backwards });
    clearOutgoing = after(PAGE_MS, () => setOutgoing(null));
    arrival = backwards ? returning : arriving;
    setLit(-1);
    setPages(stack);
  };
  const close = () => {
    if (leaving()) return;
    setLeaving(true);
    pages().toReversed().forEach((group) => group.close?.());
    if (anchored) clearClose = afterFluid(props.onClose);
    else clearClose = after(CLOSE_MS, props.onClose);
  };
  const open = (group: MenuGroup) => {
    group.open?.();
    setWaiting(group);
  };
  createEffect(() => {
    const group = waiting();
    if (!group || group.children() === undefined) return;
    setWaiting(null);
    untrack(() => turn([...pages(), group], false));
  });
  const goBack = () => {
    pages().at(-1)?.close?.();
    turn(pages().slice(0, -1), true);
  };
  const choose = (entry: MenuAction | MenuGroup) => {
    if (isGroup(entry)) return open(entry);
    entry.run();
    close();
  };
  const activate = (index: number) => {
    if (nested() && index === 0) return goBack();
    const entry = choices(current())[nested() ? index - 1 : index];
    if (entry && entry.enabled !== false) choose(entry);
  };
  const move = (step: number) => {
    const count = rows();
    if (count > 0) setLit(lit() < 0 ? (step > 0 ? 0 : count - 1) : (lit() + step + count) % count);
  };

  onKey((key) => {
    if (key.key === "Escape") return nested() ? goBack() : close();
    if (key.key === "Up" || key.key === "ISO_Left_Tab" || (key.key === "Tab" && key.shift)) return move(-1);
    if (key.key === "Down" || key.key === "Tab") return move(1);
    if (key.key === "Left" && nested()) return goBack();
    if ((key.key === "Return" || key.key === "KP_Enter" || key.key === "space") && lit() >= 0) activate(lit());
  });

  const idle = () => {};
  const children = <>
      {() => {
        const style = arrival;
        arrival = still;
        return <Page style={style} entries={current()} nested={nested()} lit={lit} onChoose={choose} onBack={goBack} />;
      }}
      {() => {
        const old = outgoing();
        return (
          old && (
            <Page
              style={old.back ? leavingForward : leavingBack}
              entries={old.entries}
              nested={old.nested}
              lit={() => -1}
              onChoose={idle}
              onBack={idle}
            />
          )
        );
      }}
  </>;
  if (anchored) return (
    <popup side="top" align="start" gap={10} fromCenter fluid={() => !leaving()} onClose={close}>
      <view style={shown}>{children}</view>
    </popup>
  );
  const style = () => leaving() ? fadingOut : fadingIn;
  if (props.inline) return <view style={style}>{children}</view>;
  return <popup side="bottom" align="start" onClose={close} style={style}>{children}</popup>;
}
