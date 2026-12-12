import { after, createSignal, onKey, tw, type Child } from "@lantharos/adler";

import { choices, isGroup, type MenuAction, type MenuEntry, type MenuGroup } from "./entries.ts";
import { glyph, Row, Separator } from "./row.tsx";

const CLOSE_MS = 120;
const shown = tw("min-w-[176px] max-w-[420px] flex-col gap-0.5 p-1.5 rounded-[18px] glass bg-glass border border-ink/10 starting:opacity-0 starting:translate-y-1.5");
const closing = tw("min-w-[176px] max-w-[420px] flex-col gap-0.5 p-1.5 rounded-[18px] glass bg-glass border border-ink/10 opacity-0 translate-y-1.5");
const still = tw("flex-col gap-0.5");
const forward = tw("flex-col gap-0.5 starting:opacity-0 starting:translate-x-10");
const backward = tw("flex-col gap-0.5 starting:opacity-0 starting:-translate-x-10");

export interface MenuProps {
  entries: () => MenuEntry[];
  onClose: () => void;
}

export function Menu(props: MenuProps) {
  const [pages, setPages] = createSignal<MenuGroup[]>([]);
  const [returning, setReturning] = createSignal(false);
  const [lit, setLit] = createSignal(-1);
  const [leaving, setLeaving] = createSignal(false);

  const current = () => {
    const stack = pages();
    return stack.length > 0 ? stack[stack.length - 1]!.children() : props.entries();
  };
  const rows = () => (pages().length > 0 ? 1 : 0) + choices(current()).length;

  const close = () => {
    if (leaving()) return;
    setLeaving(true);
    after(CLOSE_MS, props.onClose);
  };
  const open = (group: MenuGroup) => {
    group.open?.();
    setReturning(false);
    setLit(-1);
    setPages([...pages(), group]);
  };
  const back = () => {
    setReturning(true);
    setLit(-1);
    setPages(pages().slice(0, -1));
  };
  const choose = (entry: MenuAction | MenuGroup) => {
    if (isGroup(entry)) return open(entry);
    entry.run();
    close();
  };
  const activate = (index: number) => {
    const nested = pages().length > 0;
    if (nested && index === 0) return back();
    const entry = choices(current())[nested ? index - 1 : index];
    if (entry && entry.enabled !== false) choose(entry);
  };
  const move = (step: number) => {
    const count = rows();
    if (count > 0) setLit(lit() < 0 ? (step > 0 ? 0 : count - 1) : (lit() + step + count) % count);
  };

  onKey((key) => {
    if (key.key === "Escape") return pages().length > 0 ? back() : close();
    if (key.key === "Up" || key.key === "ISO_Left_Tab" || (key.key === "Tab" && key.shift)) return move(-1);
    if (key.key === "Down" || key.key === "Tab") return move(1);
    if (key.key === "Left" && pages().length > 0) return back();
    if ((key.key === "Return" || key.key === "KP_Enter" || key.key === "space") && lit() >= 0) activate(lit());
  });

  const page = (): Child => {
    const entries = current();
    const items = choices(entries);
    const checks = items.some((entry) => !isGroup(entry) && entry.checked != null);
    const icons = items.some((entry) => entry.icon);
    const nested = pages().length > 0;
    let index = nested ? 1 : 0;
    const body = entries.map((entry) => {
      if (entry === "separator") return <Separator />;
      const at = index++;
      const leading = [
        ...(checks ? [!isGroup(entry) && entry.checked ? glyph("object-select") : null] : []),
        ...(icons ? [entry.icon ?? null] : []),
      ];
      return (
        <Row
          label={entry.label}
          enabled={entry.enabled !== false}
          lit={() => lit() === at}
          leading={leading}
          trailing={isGroup(entry) ? "go-next" : undefined}
          onClick={() => choose(entry)}
        />
      );
    });
    return (
      <view style={returning() ? backward : nested ? forward : still}>
        {nested && [<Row label="Back" enabled lit={() => lit() === 0} leading={[glyph("go-previous")]} onClick={back} />, <Separator />]}
        {body}
      </view>
    );
  };

  return (
    <popup side="top" align="start" gap={10} fromCenter onClose={props.onClose}>
      <view style={() => (leaving() ? closing : shown)}>{page}</view>
    </popup>
  );
}
