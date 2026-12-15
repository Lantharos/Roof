import { createSignal, symbol, tw, type Accessor } from "@lantharos/adler";

import { batterySvg, BATTERY_WIDTH } from "../../../../app/battery.ts";
import type { MenuEntry } from "../../../../app/menu/entries.ts";
import { palette } from "../../../../app/palette.ts";
import { battery } from "../feeds.ts";
import { accessibilityEntries } from "./accessibility.ts";
import { LockMenu } from "./menu.tsx";
import { powerEntries } from "./power.ts";

const button = tw("size-10 items-center justify-center rounded-[10px] hover:bg-fill-10 active:bg-fill-14");
const opened = tw("size-10 items-center justify-center rounded-[10px] bg-fill-10 active:bg-fill-14");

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

function Battery() {
  return () => {
    const state = battery();
    return (
      state?.present && (
        <view class="h-10 px-2 items-center justify-center">
          <image style={{ width: BATTERY_WIDTH, height: 16 }} src={() => batterySvg(state)} fit="contain" />
        </view>
      )
    );
  };
}

export function Controls() {
  const [open, setOpen] = createSignal<Opened>(null);
  const toggle = (name: Exclude<Opened, null>) => () => setOpen(open() === name ? null : name);
  const close = () => setOpen(null);
  return (
    <view class="absolute right-[34px] bottom-6 flex gap-2.5">
      <Battery />
      <Control name="accessibility" icon="preferences-desktop-accessibility" open={open} toggle={toggle("accessibility")} entries={accessibilityEntries} close={close} />
      <Control name="power" icon="system-shutdown" open={open} toggle={toggle("power")} entries={powerEntries} close={close} />
    </view>
  );
}
