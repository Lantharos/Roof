import { createMemo, For, toplevels, untrack, type Accessor, type Toplevel } from "@lantharos/adler";

import { alerts } from "./feeds.ts";
import { Frozen, frozenShown } from "./frozen.tsx";
import { AlertSheet } from "./sheet.tsx";
import { StandaloneAlert } from "./standalone.tsx";

function WindowSheet(props: { window: Accessor<Toplevel> }) {
  const id = props.window().id;
  const alert = createMemo(() => (alerts() ?? []).find((alert) => alert.sheet?.window === props.window().identifier) ?? null);
  const frozen = frozenShown(props.window);
  const alertId = createMemo(() => alert()?.id);
  const top = createMemo(() => alert()?.sheet?.top ?? 0);
  const up = createMemo(() => !!alert() || frozen());
  const activated = () => props.window().activated;
  const sheet = () => (
    <sheet class="w-full h-full" toplevel={id} top={top()}>
      {() => alertId() !== undefined && <AlertSheet alert={untrack(alert)!} listening={() => activated() && !frozen()} />}
      {() => frozen() && <Frozen window={props.window} listening={activated} />}
    </sheet>
  );
  return <view class="absolute">{() => up() && sheet()}</view>;
}

export function Alerts() {
  const standalone = createMemo(() => (alerts() ?? []).filter((alert) => !alert.sheet));
  return (
    <view>
      <For each={toplevels} by={(window) => window.id}>
        {(window) => <WindowSheet window={window} />}
      </For>
      <For each={standalone} by={(alert) => alert.id}>
        {(alert) => <StandaloneAlert alert={alert()} />}
      </For>
    </view>
  );
}
