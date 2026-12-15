import { createSignal, symbol, tw, type Accessor } from "@lantharos/adler";

import type { MenuEntry } from "../../../../app/menu/entries.ts";
import { palette } from "../../../../app/palette.ts";
import { accessibilityEntries } from "./accessibility.ts";
import { LockMenu } from "./menu.tsx";
import { powerEntries } from "./power.ts";

const button = tw("size-8 items-center justify-center rounded-[10px] hover:bg-fill-10 active:bg-fill-14");
const opened = tw("size-8 items-center justify-center rounded-[10px] bg-fill-10 active:bg-fill-14");

type Opened = "accessibility" | "power" | null;

function Control(props: { name: Exclude<Opened, null>; icon: string; open: Accessor<Opened>; toggle: () => void; entries: () => MenuEntry[]; close: () => void }) {
  return (
    <view class="relative">
      <view style={() => (props.open() === props.name ? opened : button)} onClick={props.toggle}>
        <image class="size-4" src={symbol(props.icon)} fit="contain" tint={palette["menu-ink"]} />
      </view>
      {() => props.open() === props.name && <LockMenu entries={props.entries} onClose={props.close} />}
    </view>
  );
}

export function Controls() {
  const [open, setOpen] = createSignal<Opened>(null);
  const toggle = (name: Exclude<Opened, null>) => () => setOpen(open() === name ? null : name);
  const close = () => setOpen(null);
  return (
    <view class="absolute right-7 bottom-7 flex gap-0.5">
      <Control name="accessibility" icon="preferences-desktop-accessibility" open={open} toggle={toggle("accessibility")} entries={accessibilityEntries} close={close} />
      <Control name="power" icon="system-shutdown" open={open} toggle={toggle("power")} entries={powerEntries} close={close} />
    </view>
  );
}
