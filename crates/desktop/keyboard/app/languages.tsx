import { tw, type Accessor } from "@lantharos/adler";
import { activateInputSource } from "@lantharos/adler/shell";

import { listed } from "../../../../app/input/layouts.ts";
import { FadingPopup } from "../../../../app/look/fading.tsx";
import { desktop } from "./feeds.ts";
import { group } from "./layout.ts";

const list = tw("flex-col p-1.5 gap-0.5 rounded-2xl glass bg-glass-deep");
const row = tw("h-10 px-4 items-center rounded-xl hover:bg-menu-hover active:bg-menu-pressed text-[15px] text-menu-ink");
const current = tw("h-10 px-4 items-center rounded-xl bg-checked active:bg-menu-pressed text-[15px] font-semibold text-ink");

export function Languages(props: { open: Accessor<boolean>; close: () => void }) {
  return (
    <FadingPopup open={props.open} side="top" gap={8} look={list} onClose={props.close}>
      {() => listed(desktop()?.layoutNames, true).map((layout) => (
        <view
          style={() => (group() === layout.id ? current : row)}
          onClick={() => {
            activateInputSource(layout.index);
            props.close();
          }}
        >
          <view>{layout.name}</view>
        </view>
      ))}
    </FadingPopup>
  );
}
