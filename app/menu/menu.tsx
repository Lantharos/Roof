import { createEffect, createMemo, createSignal, For, onCleanup, tw, untrack, type Child, type Key } from "@lantharos/adler";

import { afterFluid } from "../look/motion.ts";
import { choices, isGroup, type MenuAction, type MenuEntry, type MenuGroup } from "./entries.ts";
import { Page } from "./page.tsx";

const FOLD_MS = 100;

const shown = tw("min-w-[176px] max-w-[420px] flex-col p-1.5 rounded-[18px] glass bg-glass border border-ink/10");

export interface MenuProps {
  entries: () => MenuEntry[];
  onClose: () => void;
  atPointer?: boolean;
  side?: "top" | "right" | "bottom" | "left";
  align?: "start" | "center" | "end";
}

interface Branch {
  index: number;
  group: MenuGroup;
  open: () => boolean;
  fold: () => void;
}

interface LevelProps extends Omit<MenuProps, "onClose"> {
  nested?: boolean;
  open: () => boolean;
  close: () => void;
  closed: () => void;
  finish: () => void;
}

function Level(props: LevelProps): Child {
  const { nested = false, open, close, finish } = props;
  const [lit, setLit] = createSignal(-1);
  const [branches, setBranches] = createSignal<Branch[]>([]);
  const [standing, setStanding] = createSignal(true);
  let cancel = () => {};
  const fold = () => untrack(branches).forEach((branch) => branch.fold());
  const leave = () => {
    setStanding(false);
    cancel = afterFluid(props.closed);
  };
  createEffect(() => {
    if (open()) return;
    fold();
    if (untrack(branches).length > 0) cancel = afterFluid(leave, FOLD_MS);
    else leave();
  });
  onCleanup(() => {
    cancel();
    fold();
  });

  const unfold = (index: number, group: MenuGroup) => {
    const [unfolded, setUnfolded] = createSignal(true);
    const branch: Branch = {
      index,
      group,
      open: () => open() && unfolded(),
      fold() {
        if (!untrack(unfolded)) return;
        setUnfolded(false);
        group.close?.();
      },
    };
    group.open?.();
    setBranches([...branches(), branch]);
  };
  const choose = (entry: MenuAction | MenuGroup, index: number) => {
    if (!open() || entry.enabled === false) return;
    if (isGroup(entry)) {
      const current = branches().find((branch) => branch.open());
      current?.fold();
      if (current?.index === index) return;
      setLit(index);
      unfold(index, entry);
    } else {
      entry.run();
      finish();
    }
  };
  const submenu = (index: number) => (
    <For each={() => branches().filter((branch) => branch.index === index)} by={(branch) => branch}>
      {(branch) => <Submenu branch={branch()} finish={finish} closed={() => setBranches(branches().filter((other) => other !== branch()))} />}
    </For>
  );

  const keyDown = (key: Key) => {
    if (!open()) return;
    if (key.key === "Escape" || (nested && key.key === "Left")) return close();
    const items = choices(props.entries());
    const count = items.length + Number(nested);
    if (!count) return;
    const at = lit();
    if (key.key === "Up" || key.key === "ISO_Left_Tab" || (key.key === "Tab" && key.shift)) {
      return setLit(at < 0 ? count - 1 : (at + count - 1) % count);
    }
    if (key.key === "Down" || key.key === "Tab") return setLit((at + 1) % count);
    const entry = items[at - Number(nested)];
    if (key.key === "Right" && entry && isGroup(entry)) return choose(entry, at);
    if (key.key === "Return" || key.key === "KP_Enter" || key.key === "space") {
      if (nested && at === 0) return close();
      if (entry) choose(entry, at);
    }
  };

  return (
    <popup
      side={props.side ?? (props.atPointer ? "bottom" : "top")}
      align={props.align ?? (props.side ? "center" : "start")}
      gap={nested ? 12 : props.atPointer ? 8 : 10}
      fromCenter={!props.atPointer && !props.align}
      fluid={standing}
      onKey={keyDown}
      onClose={close}
    >
      <view style={shown}>
        {() => <Page entries={props.entries()} nested={nested} lit={lit} onChoose={choose} onBack={close} submenu={submenu} />}
      </view>
    </popup>
  );
}

/** A group's own menu, which keeps its last entries while it closes. */
function Submenu({ branch, finish, closed }: { branch: Branch; finish: () => void; closed: () => void }): Child {
  let last: MenuEntry[] | undefined;
  const entries = createMemo(() => (last = branch.group.children() ?? last));
  const ready = createMemo(() => entries() !== undefined);
  createEffect(() => {
    if (!branch.open() && !untrack(ready)) closed();
  });
  return (
    <view class="absolute inset-0">
      {() => ready() && <Level nested side="right" entries={() => entries()!} open={branch.open} close={branch.fold} closed={closed} finish={finish} />}
    </view>
  );
}

export function Menu({ onClose, ...menu }: MenuProps) {
  const [open, setOpen] = createSignal(true);
  const close = () => setOpen(false);
  return <Level {...menu} open={open} close={close} closed={onClose} finish={close} />;
}
