import { createMemo, createSignal, onCleanup, tw, untrack, type Child, type Key } from "@lantharos/adler";

import { afterFluid } from "../look/motion.ts";
import { choices, isGroup, type MenuAction, type MenuEntry, type MenuGroup } from "./entries.ts";
import { Page } from "./page.tsx";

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
}

interface LevelProps extends MenuProps {
  parent?: { visible: () => boolean; finish: () => void };
}

function Level(props: LevelProps): Child {
  const [lit, setLit] = createSignal(-1);
  const [leaving, setLeaving] = createSignal(false);
  const [branch, setBranch] = createSignal<Branch | null>(null);
  const nested = !!props.parent;
  const visible = () => !leaving() && (!props.parent || props.parent.visible());
  const opened = createMemo(() => {
    const next = branch();
    return next && next.group.children() !== undefined ? next : null;
  });
  let cancelClose = () => {};
  const collapse = () => {
    const current = branch();
    setBranch(null);
    current?.group.close?.();
  };
  onCleanup(() => {
    cancelClose();
    untrack(() => branch()?.group.close?.());
  });
  const close = () => {
    if (!visible()) return;
    setLeaving(true);
    cancelClose = afterFluid(props.onClose);
  };
  const finish = props.parent?.finish ?? close;
  const choose = (entry: MenuAction | MenuGroup, index: number) => {
    if (!visible() || entry.enabled === false) return;
    if (isGroup(entry)) {
      const previous = branch();
      if (previous) collapse();
      if (previous?.index === index) return;
      setLit(index);
      entry.open?.();
      setBranch({ index, group: entry });
    } else {
      entry.run();
      finish();
    }
  };

  const submenu = (index: number) => {
    const current = opened();
    if (current?.index !== index) return;
    return <Level side="right" entries={() => current.group.children() ?? []} parent={{ visible, finish }} onClose={collapse} />;
  };

  const keyDown = (key: Key) => {
    if (!visible()) return;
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
      fluid={visible}
      onKey={keyDown}
      onClose={close}
    >
      <view style={shown}>
        {() => <Page entries={props.entries()} nested={nested} lit={lit} onChoose={choose} onBack={close} submenu={submenu} />}
      </view>
    </popup>
  );
}

export function Menu(props: MenuProps) {
  return <Level {...props} />;
}
