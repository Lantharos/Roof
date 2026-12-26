import { createSignal, symbol } from "@lantharos/adler";

import { t } from "../../../../../../app/i18n/index.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import { Scroller } from "../../../../../../app/controls/scroller.tsx";

export function Details(props: { text: string }) {
  const [open, setOpen] = createSignal(false);
  return (
    <view class="flex-col gap-2">
      <view class="group flex items-center gap-1 py-1 pl-0.5 pr-2 rounded-full" onClick={() => setOpen(!open())}>
        <image
          style={() => ({ width: 14, height: 14, rotate: open() ? 90 : 0, settle: "snappy" })}
          src={symbol("pan-end")}
          fit="contain"
          tint={palette.muted}
        />
        <view style={() => ({ fontSize: 13, fontWeight: 500, color: open() ? palette.ink : palette.muted })}>{t("alert-details")}</view>
      </view>
      {() =>
        open() && (
          <view class="max-h-[160px] flex-col px-3 py-2.5 rounded-xl bg-fill-6">
            <Scroller>
              <view class="font-mono text-xs text-ink-80">{props.text}</view>
            </Scroller>
          </view>
        )
      }
    </view>
  );
}
