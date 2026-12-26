import { activateInputSource, tw } from "@lantharos/adler";

import { listed } from "../../../../app/input/layouts.ts";
import { desktop } from "./feeds.ts";
import { group } from "./layout.ts";

const row = tw("h-10 px-4 items-center rounded-xl hover:bg-menu-hover active:bg-menu-pressed text-[15px] text-menu-ink");
const current = tw("h-10 px-4 items-center rounded-xl bg-checked active:bg-menu-pressed text-[15px] font-semibold text-ink");

export function Languages(props: { close: () => void }) {
  return (
    <popup side="top" grab={false} gap={8} onClose={props.close}>
      <view class="flex-col p-1.5 gap-0.5 rounded-2xl glass bg-glass-deep starting:opacity-0 starting:translate-y-2">
        {listed(desktop()?.layoutNames, true).map((layout) => (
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
      </view>
    </popup>
  );
}
