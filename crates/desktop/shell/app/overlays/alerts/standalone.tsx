import { app, createSignal, tw, type LayerPlace } from "@lantharos/adler";

import type { Alert } from "./feeds.ts";
import { AlertView } from "./view.tsx";

const WIDTH = 420;
const card = tw("w-[420px] flex-col gap-6 p-6 rounded-[28px] glass bg-glass-deep starting:translate-y-4 starting:opacity-0 ease-arrive");

function AppIcon(props: { appId: string | null }) {
  const icon = props.appId && app(props.appId).icon;
  return icon ? <image class="size-11 mb-2" src={icon} fit="contain" /> : null;
}

export function StandaloneAlert(props: { alert: Alert }) {
  const [height, setHeight] = createSignal(320);
  const place = (): LayerPlace => ({ level: "top", width: WIDTH, height: height(), keyboard: "onDemand" });
  return (
    <layer class="w-full h-full items-start" place={place}>
      <view class="shrink-0" onLayout={(_, measured) => measured && setHeight(Math.ceil(measured))}>
        <AlertView alert={props.alert} header={<AppIcon appId={props.alert.appId} />} listening={() => true} style={card} />
      </view>
    </layer>
  );
}
