import { createEffect, createSignal, tw, type AdlerNode, type Key } from "@lantharos/adler";
import { app, focusLayer, type LayerPlace } from "@lantharos/adler/shell";

import { markAlerting } from "./alerting.ts";
import type { Alert } from "./feeds.ts";
import { CLOSE_MS } from "./linger.ts";
import { AlertView, answer } from "./view.tsx";

const WIDTH = 420;
const card = tw("w-[420px] flex-col gap-6 p-6 rounded-[28px] glass bg-glass-deep border border-ink/10 starting:translate-y-4 starting:opacity-0 ease-arrive");
const closingCard = { ...tw("w-[420px] flex-col gap-6 p-6 rounded-[28px] glass bg-glass-deep border border-ink/10 translate-y-4 opacity-0 ease-smooth"), settleDuration: CLOSE_MS };

function AppIcon(props: { appId: string | null }) {
  const icon = props.appId && app(props.appId).icon;
  return icon ? <image class="size-11 mb-2" src={icon} fit="contain" /> : null;
}

export function StandaloneAlert(props: { alert: Alert; closing: () => boolean }) {
  const [height, setHeight] = createSignal(320);
  let handle: ((key: Key) => void) | null = null;
  const place = (): LayerPlace => {
    const open = !props.closing();
    return { level: "top", width: WIDTH, height: height(), keyboard: open ? "onDemand" : "none", input: open };
  };
  const layer = (
    <layer class="w-full h-full items-start" place={place} onKey={(key) => handle?.(key)}>
      <view class="shrink-0" onLayout={(_, measured) => measured && setHeight(Math.ceil(measured))}>
        <AlertView
          alert={props.alert} answer={(index, field) => answer(props.alert, index, field)}
          header={<AppIcon appId={props.alert.appId} />}
          take={(handler) => (handle = handler)}
          style={() => (props.closing() ? closingCard : card)}
        />
      </view>
    </layer>
  ) as AdlerNode;
  const { appId } = props.alert;
  createEffect(() => {
    if (appId && !props.closing()) markAlerting(appId, () => focusLayer(layer));
  });
  return layer;
}
